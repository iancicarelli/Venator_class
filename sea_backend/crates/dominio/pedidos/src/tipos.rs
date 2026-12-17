//! Tipos públicos (DTO) del dominio `pedidos`.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PedidoResumen {
    pub id: i64,
    pub numero: String,
    pub creado_en: DateTime<Utc>,
    pub estado: String,
    pub resumen_productos: String,
    pub cantidad_items: i64,
    pub total: i32,
    pub entrega_estimada: Option<NaiveDate>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ItemPedido {
    pub id: i64,
    pub producto: String,
    pub cantidad: i16,
    pub precio_unitario: i32,
    pub subtotal: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct EventoPedido {
    pub paso: String,
    pub ocurrido_en: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BoletaVinculada {
    pub id: i64,
    pub folio: Option<i32>,
    pub monto: i32,
    pub estado: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PedidoDetalle {
    pub id: i64,
    pub numero: String,
    pub creado_en: DateTime<Utc>,
    pub estado: String,
    pub subtotal: i32,
    pub descuento: i32,
    pub despacho: i32,
    pub total: i32,
    pub entrega_estimada: Option<NaiveDate>,
    pub direccion_entrega: String,
    pub items: Vec<ItemPedido>,
    pub eventos: Vec<EventoPedido>,
    pub boleta: Option<BoletaVinculada>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MetricasPedidosAnuales {
    pub total_comprado: i64,
    pub cantidad_pedidos: i64,
    pub ahorro_descuentos: i64,
    pub pedidos_despacho_gratis: i64,
}
