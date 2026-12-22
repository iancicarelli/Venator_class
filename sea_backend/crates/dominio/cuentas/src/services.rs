//! Escrituras del dominio `cuentas`: clonado de plantillas, sesiones y purga de vencidas.

use std::collections::HashMap;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, NaiveDate, Utc};
use sea_orm::{
    ConnectionTrait, DatabaseBackend, DatabaseConnection, DatabaseTransaction, FromQueryResult,
    Statement, TransactionTrait,
};
use sha2::{Digest, Sha256};

use crate::{error::ErrorCuenta, tipos::SesionCreada};

/// Llave de advisory lock transaccional para serializar la creación de sesiones y respetar
/// estrictamente `MAX_SESIONES_DEMO` bajo concurrencia.
const LOCK_SESIONES_DEMO: i64 = 7_631_901;

#[derive(FromQueryResult)]
struct SoloId {
    id: i64,
}

#[derive(FromQueryResult)]
struct Conteo {
    total: i64,
}

#[derive(FromQueryResult)]
struct DesfaseDias {
    dias: i32,
}

#[derive(FromQueryResult)]
struct FilaPedidoClonar {
    id: i64,
    numero: String,
    creado_en: DateTime<Utc>,
    estado: String,
    subtotal: i32,
    descuento: i32,
    despacho: i32,
    total: i32,
    entrega_estimada: Option<NaiveDate>,
    direccion_entrega: String,
}

#[derive(FromQueryResult)]
struct FilaBoletaClonar {
    folio: Option<i32>,
    tipo: String,
    pedido_id: Option<i64>,
    concepto: String,
    fecha: NaiveDate,
    monto: i32,
    estado: String,
}

#[derive(FromQueryResult)]
struct FilaExpira {
    expira_en: DateTime<Utc>,
}

/// Hash SHA-256 en hexadecimal minúscula. El token en claro nunca se guarda en la BD.
pub fn hashear_token(token: &str) -> String {
    let resumen = Sha256::digest(token.as_bytes());
    let mut salida = String::with_capacity(64);
    for byte in resumen {
        use std::fmt::Write;
        let _ = write!(&mut salida, "{byte:02x}");
    }
    salida
}

fn generar_token() -> String {
    let mut bytes = [0_u8; 32];
    rand::fill(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

/// Borra todas las copias de clientes cuyas sesiones demo expiraron (`ON DELETE CASCADE` limpia
/// sesión, direcciones, suscripción, métodos de pago, pedidos y boletas).
pub async fn purgar_expiradas(bd: &DatabaseConnection) -> Result<u64, ErrorCuenta> {
    let res = purgar_expiradas_en(bd).await?;
    Ok(res)
}

async fn purgar_expiradas_en<C: ConnectionTrait>(conn: &C) -> Result<u64, ErrorCuenta> {
    let stmt = Statement::from_string(
        DatabaseBackend::Postgres,
        "DELETE FROM clientes
         WHERE plantilla_id IS NOT NULL
           AND id IN (SELECT cliente_id FROM sesiones_demo WHERE expira_en <= now())",
    );
    let res = conn.execute_raw(stmt).await?;
    Ok(res.rows_affected())
}

/// Crea una sesión demo clonando la plantilla indicada (o la primera plantilla si es `None`).
///
/// En una sola transacción:
/// 1. Toma un advisory lock transaccional para que el tope `max_sesiones` sea exacto bajo concurrencia.
/// 2. Purga sesiones expiradas y cierra la que se reemplaza (`hash_previo`) antes de comprobar el
///    límite `max_sesiones`. Si algo falla después, la sesión previa sigue viva.
/// 3. Valida cupo y existencia de la plantilla.
/// 4. Clona cliente, direcciones, suscripción, métodos de pago, pedidos (remapeando IDs),
///    ítems, eventos y boletas, desplazando todas las fechas al día actual para que la demo no envejezca.
/// 5. Registra la sesión en `sesiones_demo` con el hash del token.
pub async fn crear_sesion(
    bd: &DatabaseConnection,
    plantilla_id: Option<i64>,
    ttl_horas: i64,
    max_sesiones: i64,
    hash_previo: Option<&str>,
) -> Result<SesionCreada, ErrorCuenta> {
    let txn = bd.begin().await?;

    // 1. Serializar altas de sesión para no sobrepasar `max_sesiones` en ráfagas concurrentes.
    txn.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT pg_advisory_xact_lock($1)",
        [LOCK_SESIONES_DEMO.into()],
    ))
    .await?;

    // 2. Purgar expiradas antes de contar activas para no devolver 503 por sesiones muertas.
    purgar_expiradas_en(&txn).await?;
    if let Some(hash) = hash_previo {
        cerrar_sesion_en(&txn, hash).await?;
    }

    let activas = Conteo::find_by_statement(Statement::from_string(
        DatabaseBackend::Postgres,
        "SELECT count(*) AS total FROM sesiones_demo",
    ))
    .one(&txn)
    .await?
    .map(|c| c.total)
    .unwrap_or(0);

    if activas >= max_sesiones {
        return Err(ErrorCuenta::Saturado);
    }

    // 3. Resolver la plantilla (por defecto la primera, Martina Fuentes).
    let id_plantilla = match plantilla_id {
        Some(id) => {
            let existe = SoloId::find_by_statement(Statement::from_sql_and_values(
                DatabaseBackend::Postgres,
                "SELECT id FROM clientes WHERE id = $1 AND plantilla_id IS NULL",
                [id.into()],
            ))
            .one(&txn)
            .await?;
            existe.ok_or(ErrorCuenta::PlantillaNoEncontrada)?.id
        }
        None => {
            let primera = SoloId::find_by_statement(Statement::from_string(
                DatabaseBackend::Postgres,
                "SELECT id FROM clientes WHERE plantilla_id IS NULL ORDER BY id ASC LIMIT 1",
            ))
            .one(&txn)
            .await?;
            primera.ok_or(ErrorCuenta::PlantillaNoEncontrada)?.id
        }
    };

    // 4. Clonar la plantilla completa desplazando sus fechas a hoy (hora de Chile).
    let nuevo_cliente_id = clonar_plantilla(&txn, id_plantilla).await?;

    // 5. Crear sesión con token aleatorio hasheado.
    let token = generar_token();
    let token_hash = hashear_token(&token);
    let fila_expira = FilaExpira::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "INSERT INTO sesiones_demo (id, cliente_id, expira_en)
         VALUES ($1, $2, now() + make_interval(hours => $3))
         RETURNING expira_en",
        [
            token_hash.into(),
            nuevo_cliente_id.into(),
            (ttl_horas as i32).into(),
        ],
    ))
    .one(&txn)
    .await?
    .ok_or(ErrorCuenta::SinSesion)?;

    txn.commit().await?;

    Ok(SesionCreada {
        token,
        cliente_id: nuevo_cliente_id,
        expira_en: fila_expira.expira_en,
    })
}

/// Cierra la sesión y elimina la copia del cliente asociada (`ON DELETE CASCADE`).
pub async fn cerrar_sesion(bd: &DatabaseConnection, token_hash: &str) -> Result<bool, ErrorCuenta> {
    cerrar_sesion_en(bd, token_hash).await
}

async fn cerrar_sesion_en<C: ConnectionTrait>(
    conn: &C,
    token_hash: &str,
) -> Result<bool, ErrorCuenta> {
    let stmt = Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "DELETE FROM clientes
         WHERE plantilla_id IS NOT NULL
           AND id IN (SELECT cliente_id FROM sesiones_demo WHERE id = $1)",
        [token_hash.into()],
    );
    let res = conn.execute_raw(stmt).await?;
    Ok(res.rows_affected() > 0)
}

#[derive(FromQueryResult)]
struct FilaSesionReiniciar {
    cliente_id: i64,
    plantilla_id: i64,
}

/// Re-clona la plantilla original para la sesión actual manteniendo la misma cookie (`token_hash`).
/// Devuelve el nuevo `cliente_id` clonado.
pub async fn reiniciar_sesion(
    bd: &DatabaseConnection,
    token_hash: &str,
) -> Result<i64, ErrorCuenta> {
    let txn = bd.begin().await?;

    let actual = FilaSesionReiniciar::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT s.cliente_id, c.plantilla_id
         FROM sesiones_demo s
         JOIN clientes c ON c.id = s.cliente_id
         WHERE s.id = $1
           AND s.expira_en > now()
           AND c.plantilla_id IS NOT NULL
         FOR UPDATE OF s",
        [token_hash.into()],
    ))
    .one(&txn)
    .await?
    .ok_or(ErrorCuenta::SinSesion)?;

    let nuevo_cliente_id = clonar_plantilla(&txn, actual.plantilla_id).await?;

    txn.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "UPDATE sesiones_demo SET cliente_id = $2 WHERE id = $1",
        [token_hash.into(), nuevo_cliente_id.into()],
    ))
    .await?;

    txn.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "DELETE FROM clientes WHERE id = $1 AND plantilla_id IS NOT NULL",
        [actual.cliente_id.into()],
    ))
    .await?;

    txn.commit().await?;
    Ok(nuevo_cliente_id)
}

async fn clonar_plantilla(
    txn: &DatabaseTransaction,
    plantilla_id: i64,
) -> Result<i64, ErrorCuenta> {
    // Días transcurridos desde que se sembró la plantilla (hora de Chile) para mantener
    // las fechas siempre vigentes al entrar, incluso si la semilla se cargó días atrás.
    let desfase_dias = DesfaseDias::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT GREATEST(
                    ((now() AT TIME ZONE 'America/Santiago')::date
                     - (creado_en AT TIME ZONE 'America/Santiago')::date)::integer,
                    0
                ) AS dias
         FROM clientes
         WHERE id = $1 AND plantilla_id IS NULL",
        [plantilla_id.into()],
    ))
    .one(txn)
    .await?
    .ok_or(ErrorCuenta::PlantillaNoEncontrada)?
    .dias;

    // Cliente
    let nuevo_cliente_id = SoloId::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "INSERT INTO clientes (plantilla_id, nombre, nombre_corto, correo, telefono,
                               aviso_pedidos, aviso_facturacion, aviso_ofertas)
         SELECT id, nombre, nombre_corto, correo, telefono,
                aviso_pedidos, aviso_facturacion, aviso_ofertas
         FROM clientes
         WHERE id = $1 AND plantilla_id IS NULL
         RETURNING id",
        [plantilla_id.into()],
    ))
    .one(txn)
    .await?
    .ok_or(ErrorCuenta::PlantillaNoEncontrada)?
    .id;

    // Direcciones
    txn.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "INSERT INTO direcciones (cliente_id, etiqueta, calle, numero, depto, comuna, region, principal)
         SELECT $2, etiqueta, calle, numero, depto, comuna, region, principal
         FROM direcciones
         WHERE cliente_id = $1
         ORDER BY id ASC",
        [plantilla_id.into(), nuevo_cliente_id.into()],
    ))
    .await?;

    // Suscripción (desplazando fechas por `desfase_dias`)
    txn.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "INSERT INTO suscripciones (cliente_id, plan_id, estado, desde, renueva_el)
         SELECT $2, plan_id, estado, desde + $3, renueva_el + $3
         FROM suscripciones
         WHERE cliente_id = $1",
        [
            plantilla_id.into(),
            nuevo_cliente_id.into(),
            desfase_dias.into(),
        ],
    ))
    .await?;

    // Métodos de pago
    txn.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "INSERT INTO metodos_pago (cliente_id, marca, ultimos4, vence_mes, vence_anio, principal)
         SELECT $2, marca, ultimos4, vence_mes, vence_anio, principal
         FROM metodos_pago
         WHERE cliente_id = $1
         ORDER BY id ASC",
        [plantilla_id.into(), nuevo_cliente_id.into()],
    ))
    .await?;

    // Pedidos (clonados antes que boletas para construir el mapa id_original -> id_clonado,
    // desplazando fechas y timestamps por `desfase_dias`).
    let pedidos_orig = FilaPedidoClonar::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT id, numero,
                creado_en + make_interval(days => $2) AS creado_en,
                estado, subtotal, descuento, despacho, total,
                entrega_estimada + $2 AS entrega_estimada,
                direccion_entrega
         FROM pedidos
         WHERE cliente_id = $1
         ORDER BY id ASC",
        [plantilla_id.into(), desfase_dias.into()],
    ))
    .all(txn)
    .await?;

    let mut mapa_pedidos: HashMap<i64, i64> = HashMap::with_capacity(pedidos_orig.len());
    for p in pedidos_orig {
        let nuevo_pedido_id = SoloId::find_by_statement(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            "INSERT INTO pedidos (cliente_id, numero, creado_en, estado, subtotal, descuento,
                                  despacho, total, entrega_estimada, direccion_entrega)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
             RETURNING id",
            [
                nuevo_cliente_id.into(),
                p.numero.into(),
                p.creado_en.into(),
                p.estado.into(),
                p.subtotal.into(),
                p.descuento.into(),
                p.despacho.into(),
                p.total.into(),
                p.entrega_estimada.into(),
                p.direccion_entrega.into(),
            ],
        ))
        .one(txn)
        .await?
        .ok_or(ErrorCuenta::PlantillaNoEncontrada)?
        .id;

        mapa_pedidos.insert(p.id, nuevo_pedido_id);

        // Ítems del pedido
        txn.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            "INSERT INTO pedido_items (pedido_id, producto, cantidad, precio_unitario)
             SELECT $2, producto, cantidad, precio_unitario
             FROM pedido_items
             WHERE pedido_id = $1
             ORDER BY id ASC",
            [p.id.into(), nuevo_pedido_id.into()],
        ))
        .await?;

        // Eventos del pedido (desplazando `ocurrido_en` por `desfase_dias`)
        txn.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            "INSERT INTO pedido_eventos (pedido_id, paso, ocurrido_en)
             SELECT $2, paso, ocurrido_en + make_interval(days => $3)
             FROM pedido_eventos
             WHERE pedido_id = $1
             ORDER BY id ASC",
            [p.id.into(), nuevo_pedido_id.into(), desfase_dias.into()],
        ))
        .await?;
    }

    // Boletas (remapeando pedido_id a los IDs clonados, desplazando fecha y actualizando el mes
    // en el concepto cuando la boleta es de suscripción).
    let boletas_orig = FilaBoletaClonar::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT folio, tipo, pedido_id,
                CASE
                    WHEN tipo = 'suscripcion' AND strpos(concepto, ' · ') > 0 THEN
                        split_part(concepto, ' · ', 1) || ' · ' ||
                        (ARRAY['enero', 'febrero', 'marzo', 'abril', 'mayo', 'junio', 'julio',
                               'agosto', 'septiembre', 'octubre', 'noviembre', 'diciembre']
                        )[extract(month FROM (fecha + $2))::int]
                    ELSE concepto
                END AS concepto,
                fecha + $2 AS fecha,
                monto, estado
         FROM boletas
         WHERE cliente_id = $1
         ORDER BY id ASC",
        [plantilla_id.into(), desfase_dias.into()],
    ))
    .all(txn)
    .await?;

    for b in boletas_orig {
        let nuevo_pedido_id = b
            .pedido_id
            .and_then(|orig| mapa_pedidos.get(&orig).copied());
        txn.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            "INSERT INTO boletas (cliente_id, folio, tipo, pedido_id, concepto, fecha, monto, estado)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
            [
                nuevo_cliente_id.into(),
                b.folio.into(),
                b.tipo.into(),
                nuevo_pedido_id.into(),
                b.concepto.into(),
                b.fecha.into(),
                b.monto.into(),
                b.estado.into(),
            ],
        ))
        .await?;
    }

    Ok(nuevo_cliente_id)
}
