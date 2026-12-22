//! Lecturas del dominio `pagos`.

use chrono::NaiveDate;
use sea_orm::{DatabaseBackend, DatabaseConnection, FromQueryResult, Statement};

use crate::{
    error::ErrorPago,
    tipos::{Boleta, BoletaPdfDatos, MetodoPago, ProximoCobro, ResumenFacturacion},
};

#[derive(FromQueryResult)]
struct FilaMetodo {
    id: i64,
    marca: String,
    ultimos4: String,
    vence_mes: i16,
    vence_anio: i16,
    principal: bool,
}

#[derive(FromQueryResult)]
struct FilaBoleta {
    id: i64,
    folio: Option<i32>,
    tipo: String,
    pedido_id: Option<i64>,
    pedido_numero: Option<String>,
    concepto: String,
    fecha: NaiveDate,
    monto: i32,
    estado: String,
}

#[derive(FromQueryResult)]
struct FilaTotales {
    por_pagar: i64,
    cantidad_rechazadas: i64,
    total_pagado_anio: i64,
    cantidad_boletas_pagadas_anio: i64,
    total_boletas: i64,
}

#[derive(FromQueryResult)]
struct FilaProximoCobro {
    monto: i32,
    fecha: NaiveDate,
    concepto: String,
}

/// Lista todos los métodos de pago enmascarados del cliente (principal primero).
pub async fn listar_metodos(
    bd: &DatabaseConnection,
    cliente_id: i64,
) -> Result<Vec<MetodoPago>, ErrorPago> {
    let filas = FilaMetodo::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT id, marca, ultimos4, vence_mes, vence_anio, principal
         FROM metodos_pago
         WHERE cliente_id = $1
         ORDER BY principal DESC, id ASC",
        [cliente_id.into()],
    ))
    .all(bd)
    .await?;

    Ok(filas
        .into_iter()
        .map(|f| MetodoPago {
            id: f.id,
            marca: f.marca,
            ultimos4: f.ultimos4.trim().to_string(),
            vence_mes: f.vence_mes,
            vence_anio: f.vence_anio,
            principal: f.principal,
        })
        .collect())
}

/// Obtiene el método de pago principal del cliente, si existe.
pub async fn obtener_metodo_principal(
    bd: &DatabaseConnection,
    cliente_id: i64,
) -> Result<Option<MetodoPago>, ErrorPago> {
    let fila = FilaMetodo::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT id, marca, ultimos4, vence_mes, vence_anio, principal
         FROM metodos_pago
         WHERE cliente_id = $1
         ORDER BY principal DESC, id ASC
         LIMIT 1",
        [cliente_id.into()],
    ))
    .one(bd)
    .await?;

    Ok(fila.map(|f| MetodoPago {
        id: f.id,
        marca: f.marca,
        ultimos4: f.ultimos4.trim().to_string(),
        vence_mes: f.vence_mes,
        vence_anio: f.vence_anio,
        principal: f.principal,
    }))
}

/// Obtiene el próximo cobro pendiente (normalmente la renovación de la suscripción), si existe.
pub async fn obtener_proximo_cobro(
    bd: &DatabaseConnection,
    cliente_id: i64,
) -> Result<Option<ProximoCobro>, ErrorPago> {
    let fila = FilaProximoCobro::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT monto, fecha, concepto
         FROM boletas
         WHERE cliente_id = $1 AND estado = 'pendiente'
         ORDER BY fecha ASC, id ASC
         LIMIT 1",
        [cliente_id.into()],
    ))
    .one(bd)
    .await?;

    Ok(fila.map(|f| ProximoCobro {
        monto: f.monto,
        fecha: f.fecha,
        concepto: f.concepto,
    }))
}

/// Resumen completo de facturación y listado de boletas filtrable (`todas`, `pendientes`, `pagadas`).
pub async fn obtener_facturacion(
    bd: &DatabaseConnection,
    cliente_id: i64,
    filtro: Option<&str>,
) -> Result<ResumenFacturacion, ErrorPago> {
    let filtro_sql = match filtro.map(str::trim).filter(|s| !s.is_empty()) {
        None | Some("todas") => "",
        Some("pendientes") => " AND b.estado IN ('pendiente', 'rechazada')",
        Some("pagadas") => " AND b.estado = 'pagada'",
        Some(_) => return Err(ErrorPago::FiltroInvalido),
    };

    let totales = FilaTotales::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT COALESCE(SUM(monto) FILTER (WHERE estado IN ('pendiente', 'rechazada')), 0)::bigint AS por_pagar,
                COUNT(*) FILTER (WHERE estado = 'rechazada')::bigint AS cantidad_rechazadas,
                COALESCE(SUM(monto) FILTER (WHERE estado = 'pagada' AND fecha >= current_date - 365), 0)::bigint AS total_pagado_anio,
                COUNT(*) FILTER (WHERE estado = 'pagada' AND fecha >= current_date - 365)::bigint AS cantidad_boletas_pagadas_anio,
                COUNT(*)::bigint AS total_boletas
         FROM boletas
         WHERE cliente_id = $1",
        [cliente_id.into()],
    ))
    .one(bd)
    .await?;

    let (
        por_pagar,
        cantidad_rechazadas,
        total_pagado_anio,
        cantidad_boletas_pagadas_anio,
        total_boletas,
    ) = match totales {
        Some(t) => (
            t.por_pagar,
            t.cantidad_rechazadas,
            t.total_pagado_anio,
            t.cantidad_boletas_pagadas_anio,
            t.total_boletas.max(0) as usize,
        ),
        None => (0, 0, 0, 0, 0),
    };

    let proximo_cobro = obtener_proximo_cobro(bd, cliente_id).await?;
    let metodo_principal = obtener_metodo_principal(bd, cliente_id).await?;

    let sql = format!(
        "SELECT b.id, b.folio, b.tipo, b.pedido_id, p.numero AS pedido_numero,
                b.concepto, b.fecha, b.monto, b.estado
         FROM boletas b
         LEFT JOIN pedidos p ON p.id = b.pedido_id
         WHERE b.cliente_id = $1{filtro_sql}
         ORDER BY b.fecha DESC, b.id DESC"
    );

    let boletas = FilaBoleta::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        sql,
        [cliente_id.into()],
    ))
    .all(bd)
    .await?
    .into_iter()
    .map(|b| Boleta {
        id: b.id,
        folio: b.folio,
        tipo: b.tipo,
        pedido_id: b.pedido_id,
        pedido_numero: b.pedido_numero,
        concepto: b.concepto,
        fecha: b.fecha,
        monto: b.monto,
        estado: b.estado,
    })
    .collect();

    Ok(ResumenFacturacion {
        por_pagar,
        cantidad_rechazadas,
        proximo_cobro,
        total_pagado_anio,
        cantidad_boletas_pagadas_anio,
        metodo_principal,
        total_boletas,
        boletas,
    })
}

#[derive(FromQueryResult)]
struct FilaBoletaPdf {
    folio: Option<i32>,
    tipo: String,
    pedido_numero: Option<String>,
    concepto: String,
    fecha: NaiveDate,
    monto: i32,
    estado: String,
    cliente_nombre: String,
    cliente_correo: String,
}

/// Obtiene una boleta emitida (con folio) y los datos del cliente para generar su PDF.
/// Devuelve `ErrorPago::Validacion` si la boleta todavía está pendiente de emisión.
pub async fn obtener_boleta_para_pdf(
    bd: &DatabaseConnection,
    cliente_id: i64,
    boleta_id: i64,
) -> Result<BoletaPdfDatos, ErrorPago> {
    let fila = FilaBoletaPdf::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT b.folio, b.tipo, p.numero AS pedido_numero, b.concepto, b.fecha, b.monto,
                b.estado, c.nombre AS cliente_nombre, c.correo AS cliente_correo
         FROM boletas b
         JOIN clientes c ON c.id = b.cliente_id
         LEFT JOIN pedidos p ON p.id = b.pedido_id
         WHERE b.id = $1 AND b.cliente_id = $2",
        [boleta_id.into(), cliente_id.into()],
    ))
    .one(bd)
    .await?
    .ok_or(ErrorPago::BoletaNoEncontrada)?;

    let Some(folio) = fila.folio else {
        return Err(ErrorPago::Validacion(
            "la boleta aún está pendiente de emisión y no tiene PDF disponible".into(),
        ));
    };

    Ok(BoletaPdfDatos {
        folio,
        tipo: fila.tipo,
        pedido_numero: fila.pedido_numero,
        concepto: fila.concepto,
        fecha: fila.fecha,
        monto: fila.monto,
        estado: fila.estado,
        cliente_nombre: fila.cliente_nombre,
        cliente_correo: fila.cliente_correo,
    })
}
