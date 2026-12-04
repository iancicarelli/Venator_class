-- Esquema propio de Venator (PostgreSQL 16).
--
-- Clientes plantilla y copias (PROYECTO.md, A3): los clientes con `plantilla_id IS NULL` son las
-- plantillas de la semilla y nunca se modifican. Entrar a la demo clona una plantilla a un cliente
-- nuevo (con `plantilla_id` apuntando a ella) atado a una sesión; al expirar la sesión se borra la
-- copia y, por `ON DELETE CASCADE`, todo lo que cuelga de ella.
--
-- Montos en pesos chilenos enteros (CLP no tiene decimales). Los largos máximos se validan también
-- aquí, además de en el dominio, para que ningún camino pueda inflar la BD.

-- ── Suscripciones: catálogo de planes ───────────────────────────────────────────────────────
CREATE TABLE planes (
    id             text     PRIMARY KEY CHECK (id IN ('gratis', 'premium', 'ultra')),
    nombre         text     NOT NULL,
    precio_mensual integer  NOT NULL CHECK (precio_mensual >= 0),
    gancho         text     NOT NULL,
    orden          smallint NOT NULL UNIQUE
);

CREATE TABLE plan_beneficios (
    id      bigint   GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    plan_id text     NOT NULL REFERENCES planes (id) ON DELETE CASCADE,
    texto   text     NOT NULL,
    orden   smallint NOT NULL,
    UNIQUE (plan_id, orden)
);

-- ── Clientes ─────────────────────────────────────────────────────────────────────────────────
CREATE TABLE clientes (
    id                bigint      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- NULL = plantilla de la semilla; si no, la plantilla de la que se clonó.
    plantilla_id      bigint      REFERENCES clientes (id) ON DELETE CASCADE,
    nombre            text        NOT NULL CHECK (char_length(nombre) BETWEEN 1 AND 80),
    nombre_corto      text        NOT NULL CHECK (char_length(nombre_corto) BETWEEN 1 AND 40),
    correo            text        NOT NULL CHECK (char_length(correo) BETWEEN 3 AND 120),
    telefono          text        CHECK (char_length(telefono) <= 20),
    aviso_pedidos     boolean     NOT NULL DEFAULT true,
    aviso_facturacion boolean     NOT NULL DEFAULT true,
    aviso_ofertas     boolean     NOT NULL DEFAULT false,
    creado_en         timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX clientes_plantilla_idx ON clientes (plantilla_id);

CREATE TABLE direcciones (
    id         bigint  GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    cliente_id bigint  NOT NULL REFERENCES clientes (id) ON DELETE CASCADE,
    etiqueta   text    NOT NULL CHECK (char_length(etiqueta) BETWEEN 1 AND 30),
    calle      text    NOT NULL CHECK (char_length(calle) BETWEEN 1 AND 80),
    numero     text    NOT NULL CHECK (char_length(numero) BETWEEN 1 AND 10),
    depto      text    CHECK (char_length(depto) <= 20),
    comuna     text    NOT NULL CHECK (char_length(comuna) BETWEEN 1 AND 40),
    region     text    NOT NULL CHECK (char_length(region) BETWEEN 1 AND 40),
    principal  boolean NOT NULL DEFAULT false
);
CREATE INDEX direcciones_cliente_idx ON direcciones (cliente_id);
CREATE UNIQUE INDEX direcciones_una_principal ON direcciones (cliente_id) WHERE principal;

-- ── Suscripción del cliente (1 a 1) ──────────────────────────────────────────────────────────
CREATE TABLE suscripciones (
    cliente_id bigint PRIMARY KEY REFERENCES clientes (id) ON DELETE CASCADE,
    plan_id    text   NOT NULL REFERENCES planes (id),
    -- 'cancelada' conserva el plan hasta `renueva_el` y después pasa a Gratis.
    estado     text   NOT NULL CHECK (estado IN ('activa', 'cancelada')),
    desde      date   NOT NULL,
    renueva_el date,
    CHECK (plan_id = 'gratis' OR renueva_el IS NOT NULL)
);

-- ── Pagos: métodos (siempre enmascarados) ────────────────────────────────────────────────────
CREATE TABLE metodos_pago (
    id         bigint   GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    cliente_id bigint   NOT NULL REFERENCES clientes (id) ON DELETE CASCADE,
    marca      text     NOT NULL CHECK (marca IN ('visa', 'mastercard', 'amex')),
    ultimos4   char(4)  NOT NULL CHECK (ultimos4 ~ '^[0-9]{4}$'),
    vence_mes  smallint NOT NULL CHECK (vence_mes BETWEEN 1 AND 12),
    vence_anio smallint NOT NULL CHECK (vence_anio BETWEEN 2000 AND 2100),
    principal  boolean  NOT NULL DEFAULT false
);
CREATE INDEX metodos_pago_cliente_idx ON metodos_pago (cliente_id);
CREATE UNIQUE INDEX metodos_pago_uno_principal ON metodos_pago (cliente_id) WHERE principal;

-- ── Pedidos ──────────────────────────────────────────────────────────────────────────────────
CREATE TABLE pedidos (
    id                bigint      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    cliente_id        bigint      NOT NULL REFERENCES clientes (id) ON DELETE CASCADE,
    numero            text        NOT NULL,
    creado_en         timestamptz NOT NULL,
    estado            text        NOT NULL CHECK (estado IN
                          ('confirmado', 'preparado', 'en_camino', 'entregado', 'devuelto', 'cancelado')),
    subtotal          integer     NOT NULL CHECK (subtotal >= 0),
    descuento         integer     NOT NULL DEFAULT 0 CHECK (descuento >= 0),
    despacho          integer     NOT NULL DEFAULT 0 CHECK (despacho >= 0),
    total             integer     NOT NULL,
    entrega_estimada  date,
    -- Copia en texto de la dirección al momento de comprar: editar la libreta no cambia el pasado.
    direccion_entrega text        NOT NULL,
    UNIQUE (cliente_id, numero),
    CHECK (total = subtotal - descuento + despacho)
);
CREATE INDEX pedidos_cliente_fecha_idx ON pedidos (cliente_id, creado_en DESC);

CREATE TABLE pedido_items (
    id              bigint   GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    pedido_id       bigint   NOT NULL REFERENCES pedidos (id) ON DELETE CASCADE,
    producto        text     NOT NULL,
    cantidad        smallint NOT NULL CHECK (cantidad > 0),
    precio_unitario integer  NOT NULL CHECK (precio_unitario >= 0)
);
CREATE INDEX pedido_items_pedido_idx ON pedido_items (pedido_id);

-- Pasos del seguimiento ya ocurridos. Los pendientes se deducen del estado y la entrega estimada.
CREATE TABLE pedido_eventos (
    id          bigint      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    pedido_id   bigint      NOT NULL REFERENCES pedidos (id) ON DELETE CASCADE,
    paso        text        NOT NULL CHECK (paso IN
                    ('confirmado', 'preparado', 'en_camino', 'entregado', 'devuelto', 'cancelado')),
    ocurrido_en timestamptz NOT NULL,
    UNIQUE (pedido_id, paso)
);

-- ── Boletas ──────────────────────────────────────────────────────────────────────────────────
CREATE TABLE boletas (
    id         bigint  GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    cliente_id bigint  NOT NULL REFERENCES clientes (id) ON DELETE CASCADE,
    folio      integer,                                   -- NULL = por emitir
    tipo       text    NOT NULL CHECK (tipo IN ('pedido', 'suscripcion')),
    pedido_id  bigint  REFERENCES pedidos (id) ON DELETE SET NULL,
    concepto   text    NOT NULL,
    fecha      date    NOT NULL,                          -- emisión, o cobro programado si está pendiente
    monto      integer NOT NULL CHECK (monto >= 0),
    estado     text    NOT NULL CHECK (estado IN ('pendiente', 'pagada', 'rechazada')),
    UNIQUE (cliente_id, folio),
    CHECK (estado <> 'pendiente' OR folio IS NULL),
    CHECK (tipo = 'pedido' OR pedido_id IS NULL)
);
CREATE INDEX boletas_cliente_fecha_idx ON boletas (cliente_id, fecha DESC);

-- ── Sesiones de la demo ──────────────────────────────────────────────────────────────────────
CREATE TABLE sesiones_demo (
    -- Hash del token de la cookie; el token en claro nunca se guarda.
    id         text        PRIMARY KEY,
    -- La copia del cliente que usa esta sesión (una copia por sesión).
    cliente_id bigint      NOT NULL UNIQUE REFERENCES clientes (id) ON DELETE CASCADE,
    creada_en  timestamptz NOT NULL DEFAULT now(),
    expira_en  timestamptz NOT NULL
);
CREATE INDEX sesiones_demo_expira_idx ON sesiones_demo (expira_en);
