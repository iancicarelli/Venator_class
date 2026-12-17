//! Tipos públicos (DTO) del dominio `suscripciones`.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PlanCatalogo {
    pub id: String,
    pub nombre: String,
    pub precio_mensual: i32,
    pub gancho: String,
    pub orden: i16,
    pub beneficios: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SuscripcionActual {
    pub plan_id: String,
    pub plan_nombre: String,
    pub precio_mensual: i32,
    pub estado: String,
    pub desde: NaiveDate,
    pub renueva_el: Option<NaiveDate>,
    pub beneficios: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ResumenSuscripcion {
    pub actual: SuscripcionActual,
    pub planes: Vec<PlanCatalogo>,
    pub plan_siguiente: Option<PlanCatalogo>,
}
