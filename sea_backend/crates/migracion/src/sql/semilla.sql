-- Semilla de Venator: catálogo de planes y clientes PLANTILLA. Todo es ficticio.
--
-- - Correos en `example.com` (dominio reservado, RFC 2606).
-- - Teléfonos `+56 9 0000 …`: prefijo móvil sin numeración asignada.
-- - Tarjetas: solo marca y 4 dígitos de prueba; nunca un número completo.
-- - Fechas RELATIVAS a hoy (hora de Chile): la demo no envejece y el reset diario la mantiene
--   al día. Un pedido siempre está "en camino" y el próximo cobro siempre está por venir.
--
-- Se ejecuta sobre tablas vacías (ver `semilla.rs`: `sembrar` y `reiniciar`).

CREATE FUNCTION pg_temp.dia(n integer) RETURNS date
    LANGUAGE sql STABLE AS $$ SELECT (now() AT TIME ZONE 'America/Santiago')::date + n $$;

CREATE FUNCTION pg_temp.momento(n integer, hora time) RETURNS timestamptz
    LANGUAGE sql STABLE AS $$ SELECT (pg_temp.dia(n) + hora) AT TIME ZONE 'America/Santiago' $$;

-- Mismo día del mes, `atras` meses antes (para los cobros mensuales de la suscripción).
CREATE FUNCTION pg_temp.meses_antes(d date, atras integer) RETURNS date
    LANGUAGE sql IMMUTABLE AS $$ SELECT (d - make_interval(months => atras))::date $$;

CREATE FUNCTION pg_temp.mes(d date) RETURNS text
    LANGUAGE sql IMMUTABLE AS $$
        SELECT (ARRAY['enero', 'febrero', 'marzo', 'abril', 'mayo', 'junio', 'julio', 'agosto',
                      'septiembre', 'octubre', 'noviembre', 'diciembre'])[extract(month FROM d)::int]
    $$;

-- ── Planes ───────────────────────────────────────────────────────────────────────────────────
INSERT INTO planes (id, nombre, precio_mensual, gancho, orden) VALUES
    ('gratis',  'Gratis',  0,    'Compra y sigue tus pedidos sin costo',      1),
    ('premium', 'Premium', 4990, 'Despacho gratis y descuentos en tecnología', 2),
    ('ultra',   'Ultra',   8990, '10 % en todo y despacho en 24 horas',        3);

INSERT INTO plan_beneficios (plan_id, texto, orden) VALUES
    ('gratis',  'Seguimiento de pedidos en línea',      1),
    ('gratis',  'Devoluciones dentro de 30 días',       2),
    ('premium', 'Despacho gratis sobre $19.990',        1),
    ('premium', '5 % de descuento en tecnología',       2),
    ('premium', 'Devoluciones extendidas a 60 días',    3),
    ('ultra',   '10 % de descuento en todo',            1),
    ('ultra',   'Despacho gratis en 24 horas',          2),
    ('ultra',   'Devoluciones extendidas a 90 días',    3),
    ('ultra',   'Acceso anticipado a eventos de venta', 4);

DO $semilla$
DECLARE
    c  bigint;   -- cliente plantilla en curso
    p  bigint;   -- pedido en curso
    cobro date;  -- próximo cobro de la suscripción
BEGIN
    -- ════════════════════════════════════════════════════════════════════════════════════════
    -- Martina Fuentes · Premium · la clienta principal de la demo
    -- ════════════════════════════════════════════════════════════════════════════════════════
    INSERT INTO clientes (nombre, nombre_corto, correo, telefono, aviso_pedidos, aviso_facturacion, aviso_ofertas)
    VALUES ('Martina Fuentes', 'Martina', 'martina.fuentes@example.com', '+56 9 0000 0001', true, true, false)
    RETURNING id INTO c;

    INSERT INTO direcciones (cliente_id, etiqueta, calle, numero, depto, comuna, region, principal) VALUES
        (c, 'Casa',    'Av. Las Acacias del Sur',  '1450', '52',          'Ñuñoa',       'Metropolitana', true),
        (c, 'Oficina', 'Calle Los Cerezos Altos', '880',  'Oficina 1204', 'Providencia', 'Metropolitana', false);

    cobro := pg_temp.dia(9);
    INSERT INTO suscripciones (cliente_id, plan_id, estado, desde, renueva_el)
    VALUES (c, 'premium', 'activa', pg_temp.dia(-300), cobro);

    INSERT INTO metodos_pago (cliente_id, marca, ultimos4, vence_mes, vence_anio, principal) VALUES
        (c, 'visa',       '4242', 12, 2028, true),
        (c, 'mastercard', '4444', 3,  2027, false);

    -- Pedido en camino (protagonista del Inicio)
    INSERT INTO pedidos (cliente_id, numero, creado_en, estado, subtotal, descuento, despacho, total, entrega_estimada, direccion_entrega)
    VALUES (c, 'VN-104821', pg_temp.momento(-4, '10:14'), 'en_camino', 612970, 29499, 0, 583471, pg_temp.dia(2),
            'Av. Las Acacias del Sur 1450, depto 52, Ñuñoa')
    RETURNING id INTO p;
    INSERT INTO pedido_items (pedido_id, producto, cantidad, precio_unitario) VALUES
        (p, 'Smart TV 55" 4K',     1, 499990),
        (p, 'Barra de sonido 2.1', 1, 89990),
        (p, 'Soporte de pared',    1, 22990);
    INSERT INTO pedido_eventos (pedido_id, paso, ocurrido_en) VALUES
        (p, 'confirmado', pg_temp.momento(-4, '10:14')),
        (p, 'preparado',  pg_temp.momento(-2, '08:40')),
        (p, 'en_camino',  pg_temp.momento(-1, '07:55'));
    INSERT INTO boletas (cliente_id, folio, tipo, pedido_id, concepto, fecha, monto, estado)
    VALUES (c, 184213, 'pedido', p, 'Pedido VN-104821 · Smart TV 55" 4K y 2 más', pg_temp.dia(-4), 583471, 'pagada');

    INSERT INTO pedidos (cliente_id, numero, creado_en, estado, subtotal, descuento, despacho, total, direccion_entrega)
    VALUES (c, 'VN-103377', pg_temp.momento(-46, '11:02'), 'entregado', 59990, 0, 0, 59990,
            'Av. Las Acacias del Sur 1450, depto 52, Ñuñoa')
    RETURNING id INTO p;
    INSERT INTO pedido_items (pedido_id, producto, cantidad, precio_unitario) VALUES
        (p, 'Zapatillas trail', 1, 59990);
    INSERT INTO pedido_eventos (pedido_id, paso, ocurrido_en) VALUES
        (p, 'confirmado', pg_temp.momento(-46, '11:02')),
        (p, 'preparado',  pg_temp.momento(-45, '09:30')),
        (p, 'en_camino',  pg_temp.momento(-44, '08:15')),
        (p, 'entregado',  pg_temp.momento(-42, '16:48'));
    INSERT INTO boletas (cliente_id, folio, tipo, pedido_id, concepto, fecha, monto, estado)
    VALUES (c, 181977, 'pedido', p, 'Pedido VN-103377 · Zapatillas trail', pg_temp.dia(-46), 59990, 'pagada');

    INSERT INTO pedidos (cliente_id, numero, creado_en, estado, subtotal, descuento, despacho, total, direccion_entrega)
    VALUES (c, 'VN-101190', pg_temp.momento(-92, '21:37'), 'entregado', 34990, 0, 0, 34990,
            'Av. Las Acacias del Sur 1450, depto 52, Ñuñoa')
    RETURNING id INTO p;
    INSERT INTO pedido_items (pedido_id, producto, cantidad, precio_unitario) VALUES
        (p, 'Juego de sábanas 2 plazas', 1, 34990);
    INSERT INTO pedido_eventos (pedido_id, paso, ocurrido_en) VALUES
        (p, 'confirmado', pg_temp.momento(-92, '21:37')),
        (p, 'preparado',  pg_temp.momento(-91, '10:05')),
        (p, 'en_camino',  pg_temp.momento(-90, '07:40')),
        (p, 'entregado',  pg_temp.momento(-89, '13:22'));
    INSERT INTO boletas (cliente_id, folio, tipo, pedido_id, concepto, fecha, monto, estado)
    VALUES (c, 180020, 'pedido', p, 'Pedido VN-101190 · Juego de sábanas 2 plazas', pg_temp.dia(-92), 34990, 'pagada');

    INSERT INTO pedidos (cliente_id, numero, creado_en, estado, subtotal, descuento, despacho, total, direccion_entrega)
    VALUES (c, 'VN-100912', pg_temp.momento(-114, '18:20'), 'devuelto', 79990, 0, 0, 79990,
            'Calle Los Cerezos Altos 880, Oficina 1204, Providencia')
    RETURNING id INTO p;
    INSERT INTO pedido_items (pedido_id, producto, cantidad, precio_unitario) VALUES
        (p, 'Freidora de aire 5 L', 1, 79990);
    INSERT INTO pedido_eventos (pedido_id, paso, ocurrido_en) VALUES
        (p, 'confirmado', pg_temp.momento(-114, '18:20')),
        (p, 'preparado',  pg_temp.momento(-113, '11:10')),
        (p, 'en_camino',  pg_temp.momento(-112, '08:00')),
        (p, 'entregado',  pg_temp.momento(-110, '12:35')),
        (p, 'devuelto',   pg_temp.momento(-104, '15:50'));
    INSERT INTO boletas (cliente_id, folio, tipo, pedido_id, concepto, fecha, monto, estado)
    VALUES (c, 178950, 'pedido', p, 'Pedido VN-100912 · Freidora de aire 5 L', pg_temp.dia(-114), 79990, 'pagada');

    INSERT INTO pedidos (cliente_id, numero, creado_en, estado, subtotal, descuento, despacho, total, direccion_entrega)
    VALUES (c, 'VN-099845', pg_temp.momento(-150, '12:48'), 'entregado', 79980, 3500, 0, 76480,
            'Av. Las Acacias del Sur 1450, depto 52, Ñuñoa')
    RETURNING id INTO p;
    INSERT INTO pedido_items (pedido_id, producto, cantidad, precio_unitario) VALUES
        (p, 'Audífonos inalámbricos', 1, 69990),
        (p, 'Estuche de carga',       1, 9990);
    INSERT INTO pedido_eventos (pedido_id, paso, ocurrido_en) VALUES
        (p, 'confirmado', pg_temp.momento(-150, '12:48')),
        (p, 'preparado',  pg_temp.momento(-149, '09:12')),
        (p, 'en_camino',  pg_temp.momento(-148, '07:30')),
        (p, 'entregado',  pg_temp.momento(-147, '17:05'));
    INSERT INTO boletas (cliente_id, folio, tipo, pedido_id, concepto, fecha, monto, estado)
    VALUES (c, 176300, 'pedido', p, 'Pedido VN-099845 · Audífonos inalámbricos y 1 más', pg_temp.dia(-150), 76480, 'pagada');

    INSERT INTO pedidos (cliente_id, numero, creado_en, estado, subtotal, descuento, despacho, total, direccion_entrega)
    VALUES (c, 'VN-098120', pg_temp.momento(-205, '09:55'), 'entregado', 115970, 0, 0, 115970,
            'Av. Las Acacias del Sur 1450, depto 52, Ñuñoa')
    RETURNING id INTO p;
    INSERT INTO pedido_items (pedido_id, producto, cantidad, precio_unitario) VALUES
        (p, 'Chaqueta impermeable', 1, 89990),
        (p, 'Gorro térmico',        2, 12990);
    INSERT INTO pedido_eventos (pedido_id, paso, ocurrido_en) VALUES
        (p, 'confirmado', pg_temp.momento(-205, '09:55')),
        (p, 'preparado',  pg_temp.momento(-204, '10:40')),
        (p, 'en_camino',  pg_temp.momento(-203, '08:20')),
        (p, 'entregado',  pg_temp.momento(-201, '14:10'));
    INSERT INTO boletas (cliente_id, folio, tipo, pedido_id, concepto, fecha, monto, estado)
    VALUES (c, 173210, 'pedido', p, 'Pedido VN-098120 · Chaqueta impermeable y 1 más', pg_temp.dia(-205), 115970, 'pagada');

    -- Cancelado antes de prepararse: sin boleta.
    INSERT INTO pedidos (cliente_id, numero, creado_en, estado, subtotal, descuento, despacho, total, direccion_entrega)
    VALUES (c, 'VN-097002', pg_temp.momento(-240, '23:05'), 'cancelado', 39990, 0, 3990, 43980,
            'Av. Las Acacias del Sur 1450, depto 52, Ñuñoa')
    RETURNING id INTO p;
    INSERT INTO pedido_items (pedido_id, producto, cantidad, precio_unitario) VALUES
        (p, 'Lámpara de pie', 1, 39990);
    INSERT INTO pedido_eventos (pedido_id, paso, ocurrido_en) VALUES
        (p, 'confirmado', pg_temp.momento(-240, '23:05')),
        (p, 'cancelado',  pg_temp.momento(-239, '08:12'));

    -- Cobros de la suscripción: el próximo pendiente y los anteriores (uno rechazado).
    INSERT INTO boletas (cliente_id, folio, tipo, concepto, fecha, monto, estado) VALUES
        (c, NULL,   'suscripcion', 'Suscripción Premium · ' || pg_temp.mes(cobro), cobro, 4990, 'pendiente'),
        (c, 183960, 'suscripcion', 'Suscripción Premium · ' || pg_temp.mes(pg_temp.meses_antes(cobro, 1)), pg_temp.meses_antes(cobro, 1), 4990, 'pagada'),
        (c, 182540, 'suscripcion', 'Suscripción Premium · ' || pg_temp.mes(pg_temp.meses_antes(cobro, 2)), pg_temp.meses_antes(cobro, 2), 4990, 'pagada'),
        (c, 181100, 'suscripcion', 'Suscripción Premium · ' || pg_temp.mes(pg_temp.meses_antes(cobro, 3)), pg_temp.meses_antes(cobro, 3), 4990, 'pagada'),
        (c, 179880, 'suscripcion', 'Suscripción Premium · ' || pg_temp.mes(pg_temp.meses_antes(cobro, 4)), pg_temp.meses_antes(cobro, 4), 4990, 'rechazada'),
        (c, 178400, 'suscripcion', 'Suscripción Premium · ' || pg_temp.mes(pg_temp.meses_antes(cobro, 5)), pg_temp.meses_antes(cobro, 5), 4990, 'pagada');

    -- ════════════════════════════════════════════════════════════════════════════════════════
    -- Tomás Herrera · Ultra · cliente reciente, pedido en preparación
    -- ════════════════════════════════════════════════════════════════════════════════════════
    INSERT INTO clientes (nombre, nombre_corto, correo, telefono, aviso_pedidos, aviso_facturacion, aviso_ofertas)
    VALUES ('Tomás Herrera', 'Tomás', 'tomas.herrera@example.com', '+56 9 0000 0002', true, true, true)
    RETURNING id INTO c;

    INSERT INTO direcciones (cliente_id, etiqueta, calle, numero, depto, comuna, region, principal) VALUES
        (c, 'Casa', 'Pasaje El Mirador Azul', '233', NULL, 'Maipú', 'Metropolitana', true);

    cobro := pg_temp.dia(21);
    INSERT INTO suscripciones (cliente_id, plan_id, estado, desde, renueva_el)
    VALUES (c, 'ultra', 'activa', pg_temp.dia(-70), cobro);

    INSERT INTO metodos_pago (cliente_id, marca, ultimos4, vence_mes, vence_anio, principal) VALUES
        (c, 'amex', '0005', 8, 2029, true);

    INSERT INTO pedidos (cliente_id, numero, creado_en, estado, subtotal, descuento, despacho, total, entrega_estimada, direccion_entrega)
    VALUES (c, 'VN-105530', pg_temp.momento(-1, '19:42'), 'preparado', 649990, 64999, 0, 584991, pg_temp.dia(1),
            'Pasaje El Mirador Azul 233, Maipú')
    RETURNING id INTO p;
    INSERT INTO pedido_items (pedido_id, producto, cantidad, precio_unitario) VALUES
        (p, 'Notebook 14" 16 GB', 1, 649990);
    INSERT INTO pedido_eventos (pedido_id, paso, ocurrido_en) VALUES
        (p, 'confirmado', pg_temp.momento(-1, '19:42')),
        (p, 'preparado',  pg_temp.momento(0, '08:05'));
    INSERT INTO boletas (cliente_id, folio, tipo, pedido_id, concepto, fecha, monto, estado)
    VALUES (c, 185002, 'pedido', p, 'Pedido VN-105530 · Notebook 14" 16 GB', pg_temp.dia(-1), 584991, 'pagada');

    INSERT INTO pedidos (cliente_id, numero, creado_en, estado, subtotal, descuento, despacho, total, direccion_entrega)
    VALUES (c, 'VN-102244', pg_temp.momento(-30, '13:15'), 'entregado', 289990, 28999, 0, 260991,
            'Pasaje El Mirador Azul 233, Maipú')
    RETURNING id INTO p;
    INSERT INTO pedido_items (pedido_id, producto, cantidad, precio_unitario) VALUES
        (p, 'Bicicleta urbana aro 28', 1, 289990);
    INSERT INTO pedido_eventos (pedido_id, paso, ocurrido_en) VALUES
        (p, 'confirmado', pg_temp.momento(-30, '13:15')),
        (p, 'preparado',  pg_temp.momento(-30, '17:50')),
        (p, 'en_camino',  pg_temp.momento(-29, '07:45')),
        (p, 'entregado',  pg_temp.momento(-29, '15:30'));
    INSERT INTO boletas (cliente_id, folio, tipo, pedido_id, concepto, fecha, monto, estado)
    VALUES (c, 182900, 'pedido', p, 'Pedido VN-102244 · Bicicleta urbana aro 28', pg_temp.dia(-30), 260991, 'pagada');

    INSERT INTO boletas (cliente_id, folio, tipo, concepto, fecha, monto, estado) VALUES
        (c, NULL,   'suscripcion', 'Suscripción Ultra · ' || pg_temp.mes(cobro), cobro, 8990, 'pendiente'),
        (c, 183700, 'suscripcion', 'Suscripción Ultra · ' || pg_temp.mes(pg_temp.meses_antes(cobro, 1)), pg_temp.meses_antes(cobro, 1), 8990, 'pagada'),
        (c, 181500, 'suscripcion', 'Suscripción Ultra · ' || pg_temp.mes(pg_temp.meses_antes(cobro, 2)), pg_temp.meses_antes(cobro, 2), 8990, 'pagada');

    -- ════════════════════════════════════════════════════════════════════════════════════════
    -- Javiera Soto · Gratis · pocas compras, paga despacho
    -- ════════════════════════════════════════════════════════════════════════════════════════
    INSERT INTO clientes (nombre, nombre_corto, correo, telefono, aviso_pedidos, aviso_facturacion, aviso_ofertas)
    VALUES ('Javiera Soto', 'Javiera', 'javiera.soto@example.com', NULL, true, false, false)
    RETURNING id INTO c;

    INSERT INTO direcciones (cliente_id, etiqueta, calle, numero, depto, comuna, region, principal) VALUES
        (c, 'Depto', 'Av. Los Pioneros del Valle', '3120', '1803', 'La Florida', 'Metropolitana', true);

    INSERT INTO suscripciones (cliente_id, plan_id, estado, desde, renueva_el)
    VALUES (c, 'gratis', 'activa', pg_temp.dia(-400), NULL);

    INSERT INTO metodos_pago (cliente_id, marca, ultimos4, vence_mes, vence_anio, principal) VALUES
        (c, 'mastercard', '5454', 11, 2027, true);

    INSERT INTO pedidos (cliente_id, numero, creado_en, estado, subtotal, descuento, despacho, total, direccion_entrega)
    VALUES (c, 'VN-103901', pg_temp.momento(-20, '10:30'), 'entregado', 24990, 0, 3990, 28980,
            'Av. Los Pioneros del Valle 3120, depto 1803, La Florida')
    RETURNING id INTO p;
    INSERT INTO pedido_items (pedido_id, producto, cantidad, precio_unitario) VALUES
        (p, 'Mochila escolar', 1, 24990);
    INSERT INTO pedido_eventos (pedido_id, paso, ocurrido_en) VALUES
        (p, 'confirmado', pg_temp.momento(-20, '10:30')),
        (p, 'preparado',  pg_temp.momento(-19, '09:00')),
        (p, 'en_camino',  pg_temp.momento(-17, '08:10')),
        (p, 'entregado',  pg_temp.momento(-15, '12:45'));
    INSERT INTO boletas (cliente_id, folio, tipo, pedido_id, concepto, fecha, monto, estado)
    VALUES (c, 182001, 'pedido', p, 'Pedido VN-103901 · Mochila escolar', pg_temp.dia(-20), 28980, 'pagada');

    INSERT INTO pedidos (cliente_id, numero, creado_en, estado, subtotal, descuento, despacho, total, direccion_entrega)
    VALUES (c, 'VN-100455', pg_temp.momento(-80, '16:05'), 'entregado', 59990, 0, 3990, 63980,
            'Av. Los Pioneros del Valle 3120, depto 1803, La Florida')
    RETURNING id INTO p;
    INSERT INTO pedido_items (pedido_id, producto, cantidad, precio_unitario) VALUES
        (p, 'Set de ollas 5 piezas', 1, 59990);
    INSERT INTO pedido_eventos (pedido_id, paso, ocurrido_en) VALUES
        (p, 'confirmado', pg_temp.momento(-80, '16:05')),
        (p, 'preparado',  pg_temp.momento(-79, '10:20')),
        (p, 'en_camino',  pg_temp.momento(-77, '07:50')),
        (p, 'entregado',  pg_temp.momento(-75, '11:15'));
    INSERT INTO boletas (cliente_id, folio, tipo, pedido_id, concepto, fecha, monto, estado)
    VALUES (c, 179500, 'pedido', p, 'Pedido VN-100455 · Set de ollas 5 piezas', pg_temp.dia(-80), 63980, 'pagada');
END
$semilla$;

DROP FUNCTION pg_temp.mes(date);
DROP FUNCTION pg_temp.meses_antes(date, integer);
DROP FUNCTION pg_temp.momento(integer, time);
DROP FUNCTION pg_temp.dia(integer);
