//! Tipos públicos (DTO) del dominio `pagos`.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MetodoPago {
    pub id: i64,
    pub marca: String,
    pub ultimos4: String,
    pub vence_mes: i16,
    pub vence_anio: i16,
    pub principal: bool,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct EntradaMetodoPago {
    pub marca: String,
    pub ultimos4: String,
    pub vence_mes: i16,
    pub vence_anio: i16,
    #[serde(default)]
    pub principal: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Boleta {
    pub id: i64,
    pub folio: Option<i32>,
    pub tipo: String,
    pub pedido_id: Option<i64>,
    pub pedido_numero: Option<String>,
    pub concepto: String,
    pub fecha: NaiveDate,
    pub monto: i32,
    pub estado: String,
}

/// Datos consolidados de una boleta emitida para renderizar su comprobante PDF.
#[derive(Debug, Clone)]
pub struct BoletaPdfDatos {
    pub folio: i32,
    pub tipo: String,
    pub pedido_numero: Option<String>,
    pub concepto: String,
    pub fecha: NaiveDate,
    pub monto: i32,
    pub estado: String,
    pub cliente_nombre: String,
    pub cliente_correo: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ProximoCobro {
    pub monto: i32,
    pub fecha: NaiveDate,
    pub concepto: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ResumenFacturacion {
    /// Total de boletas pendientes y rechazadas (coincide con el filtro `pendientes`).
    pub por_pagar: i64,
    pub cantidad_rechazadas: i64,
    pub proximo_cobro: Option<ProximoCobro>,
    pub total_pagado_anio: i64,
    pub cantidad_boletas_pagadas_anio: i64,
    pub metodo_principal: Option<MetodoPago>,
    pub total_boletas: usize,
    pub boletas: Vec<Boleta>,
}
