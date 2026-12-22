//! Lecturas del dominio `pedidos`.

use std::collections::HashMap;

use chrono::{DateTime, NaiveDate, Utc};
use sea_orm::{DatabaseBackend, DatabaseConnection, FromQueryResult, Statement};

use crate::{
    error::ErrorPedido,
    tipos::{
        BoletaVinculada, EventoPedido, ItemPedido, MetricasPedidosAnuales, PedidoDetalle,
        PedidoResumen,
    },
};

#[derive(FromQueryResult)]
struct FilaPedido {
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
struct FilaItemResumen {
    pedido_id: i64,
    producto: String,
    cantidad: i16,
}

#[derive(FromQueryResult)]
struct FilaItem {
    id: i64,
    producto: String,
    cantidad: i16,
    precio_unitario: i32,
}

#[derive(FromQueryResult)]
struct FilaEvento {
    paso: String,
    ocurrido_en: DateTime<Utc>,
}

#[derive(FromQueryResult)]
struct FilaBoletaVinculada {
    id: i64,
    folio: Option<i32>,
    monto: i32,
    estado: String,
}

#[derive(FromQueryResult)]
struct FilaMetricas {
    total_comprado: i64,
    cantidad_pedidos: i64,
    ahorro_descuentos: i64,
    pedidos_despacho_gratis: i64,
}

/// Lista los pedidos del cliente, opcionalmente filtrados por estado exacto o grupo
/// (`en_curso`, `entregado`, `otros`, o un estado específico de la BD).
pub async fn listar_pedidos(
    bd: &DatabaseConnection,
    cliente_id: i64,
    estado: Option<&str>,
) -> Result<Vec<PedidoResumen>, ErrorPedido> {
    let filtro_sql = match estado.map(str::trim).filter(|s| !s.is_empty()) {
        None | Some("todos") => "",
        Some("en_curso") => " AND estado IN ('confirmado', 'preparado', 'en_camino')",
        Some("entregados") | Some("entregado") => " AND estado = 'entregado'",
        Some("otros") => " AND estado IN ('devuelto', 'cancelado')",
        Some("confirmado") => " AND estado = 'confirmado'",
        Some("preparado") => " AND estado = 'preparado'",
        Some("en_camino") => " AND estado = 'en_camino'",
        Some("devuelto") => " AND estado = 'devuelto'",
        Some("cancelado") => " AND estado = 'cancelado'",
        Some(_) => return Err(ErrorPedido::EstadoInvalido),
    };

    let sql = format!(
        "SELECT id, numero, creado_en, estado, subtotal, descuento, despacho, total,
                entrega_estimada, direccion_entrega
         FROM pedidos
         WHERE cliente_id = $1{filtro_sql}
         ORDER BY creado_en DESC, id DESC"
    );

    let pedidos = FilaPedido::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        sql,
        [cliente_id.into()],
    ))
    .all(bd)
    .await?;

    if pedidos.is_empty() {
        return Ok(Vec::new());
    }

    let items = FilaItemResumen::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT i.pedido_id, i.producto, i.cantidad
         FROM pedido_items i
         JOIN pedidos p ON p.id = i.pedido_id
         WHERE p.cliente_id = $1
         ORDER BY i.pedido_id ASC, i.id ASC",
        [cliente_id.into()],
    ))
    .all(bd)
    .await?;

    let mut por_pedido: HashMap<i64, Vec<FilaItemResumen>> = HashMap::new();
    for item in items {
        por_pedido.entry(item.pedido_id).or_default().push(item);
    }

    Ok(pedidos
        .into_iter()
        .map(|p| {
            let lista = por_pedido.remove(&p.id).unwrap_or_default();
            let cantidad_items: i64 = lista.iter().map(|i| i64::from(i.cantidad)).sum();
            let resumen_productos = match lista.as_slice() {
                [] => "Pedido sin productos".to_string(),
                [unico] => unico.producto.clone(),
                [primero, resto @ ..] => format!("{} y {} más", primero.producto, resto.len()),
            };
            PedidoResumen {
                id: p.id,
                numero: p.numero,
                creado_en: p.creado_en,
                estado: p.estado,
                resumen_productos,
                cantidad_items,
                total: p.total,
                entrega_estimada: p.entrega_estimada,
            }
        })
        .collect())
}

/// Obtiene el detalle completo de un pedido por su número (acotado al cliente de la sesión).
pub async fn obtener_pedido_por_numero(
    bd: &DatabaseConnection,
    cliente_id: i64,
    numero: &str,
) -> Result<PedidoDetalle, ErrorPedido> {
    // Ningún número real lleva caracteres de control, y PostgreSQL rechaza `\0` con un error.
    if numero.contains(char::is_control) {
        return Err(ErrorPedido::NoEncontrado);
    }

    let pedido = FilaPedido::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT id, numero, creado_en, estado, subtotal, descuento, despacho, total,
                entrega_estimada, direccion_entrega
         FROM pedidos
         WHERE cliente_id = $1 AND numero = $2",
        [cliente_id.into(), numero.into()],
    ))
    .one(bd)
    .await?
    .ok_or(ErrorPedido::NoEncontrado)?;

    completar_detalle(bd, pedido).await
}

/// Obtiene el pedido más reciente en curso (`confirmado`, `preparado` o `en_camino`), si existe.
pub async fn obtener_pedido_activo(
    bd: &DatabaseConnection,
    cliente_id: i64,
) -> Result<Option<PedidoDetalle>, ErrorPedido> {
    let pedido = FilaPedido::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT id, numero, creado_en, estado, subtotal, descuento, despacho, total,
                entrega_estimada, direccion_entrega
         FROM pedidos
         WHERE cliente_id = $1
           AND estado IN ('confirmado', 'preparado', 'en_camino')
         ORDER BY creado_en DESC, id DESC
         LIMIT 1",
        [cliente_id.into()],
    ))
    .one(bd)
    .await?;

    match pedido {
        Some(p) => Ok(Some(completar_detalle(bd, p).await?)),
        None => Ok(None),
    }
}

/// Métricas de compras de los últimos 12 meses (excluye cancelados y devueltos).
pub async fn obtener_metricas_anuales(
    bd: &DatabaseConnection,
    cliente_id: i64,
) -> Result<MetricasPedidosAnuales, ErrorPedido> {
    let fila = FilaMetricas::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT COALESCE(SUM(total), 0)::bigint AS total_comprado,
                COUNT(*)::bigint AS cantidad_pedidos,
                COALESCE(SUM(descuento), 0)::bigint AS ahorro_descuentos,
                COUNT(*) FILTER (WHERE despacho = 0)::bigint AS pedidos_despacho_gratis
         FROM pedidos
         WHERE cliente_id = $1
           AND estado NOT IN ('cancelado', 'devuelto')
           AND creado_en >= now() - interval '365 days'",
        [cliente_id.into()],
    ))
    .one(bd)
    .await?;

    Ok(match fila {
        Some(f) => MetricasPedidosAnuales {
            total_comprado: f.total_comprado,
            cantidad_pedidos: f.cantidad_pedidos,
            ahorro_descuentos: f.ahorro_descuentos,
            pedidos_despacho_gratis: f.pedidos_despacho_gratis,
        },
        None => MetricasPedidosAnuales {
            total_comprado: 0,
            cantidad_pedidos: 0,
            ahorro_descuentos: 0,
            pedidos_despacho_gratis: 0,
        },
    })
}

async fn completar_detalle(
    bd: &DatabaseConnection,
    pedido: FilaPedido,
) -> Result<PedidoDetalle, ErrorPedido> {
    let items = FilaItem::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT id, producto, cantidad, precio_unitario
         FROM pedido_items
         WHERE pedido_id = $1
         ORDER BY id ASC",
        [pedido.id.into()],
    ))
    .all(bd)
    .await?
    .into_iter()
    .map(|i| ItemPedido {
        id: i.id,
        producto: i.producto,
        cantidad: i.cantidad,
        precio_unitario: i.precio_unitario,
        subtotal: i32::from(i.cantidad) * i.precio_unitario,
    })
    .collect();

    let eventos = FilaEvento::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT paso, ocurrido_en
         FROM pedido_eventos
         WHERE pedido_id = $1
         ORDER BY ocurrido_en ASC, id ASC",
        [pedido.id.into()],
    ))
    .all(bd)
    .await?
    .into_iter()
    .map(|e| EventoPedido {
        paso: e.paso,
        ocurrido_en: e.ocurrido_en,
    })
    .collect();

    let boleta = FilaBoletaVinculada::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT id, folio, monto, estado
         FROM boletas
         WHERE pedido_id = $1
         ORDER BY id DESC
         LIMIT 1",
        [pedido.id.into()],
    ))
    .one(bd)
    .await?
    .map(|b| BoletaVinculada {
        id: b.id,
        folio: b.folio,
        monto: b.monto,
        estado: b.estado,
    });

    Ok(PedidoDetalle {
        id: pedido.id,
        numero: pedido.numero,
        creado_en: pedido.creado_en,
        estado: pedido.estado,
        subtotal: pedido.subtotal,
        descuento: pedido.descuento,
        despacho: pedido.despacho,
        total: pedido.total,
        entrega_estimada: pedido.entrega_estimada,
        direccion_entrega: pedido.direccion_entrega,
        items,
        eventos,
        boleta,
    })
}
