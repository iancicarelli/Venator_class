//! Tipos públicos (DTO) del dominio `cuentas`.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Perfil plantilla disponible en la pantalla de entrada a la demo.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PlantillaDemo {
    pub id: i64,
    pub nombre: String,
    pub nombre_corto: String,
    pub plan_id: String,
    pub plan_nombre: String,
    pub plan_precio: i32,
    pub plan_gancho: String,
}

/// Sesión válida resuelta a partir de la cookie.
#[derive(Debug, Clone)]
pub struct SesionActiva {
    pub cliente_id: i64,
    pub plantilla_id: i64,
    pub expira_en: DateTime<Utc>,
}

/// Resultado de abrir una sesión demo (incluye el token en claro solo para la cookie HTTP).
#[derive(Debug, Clone)]
pub struct SesionCreada {
    pub token: String,
    pub cliente_id: i64,
    pub expira_en: DateTime<Utc>,
}

/// Resumen del cliente autenticado en la sesión demo (usado por el marco del portal).
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UsuarioSesion {
    pub nombre: String,
    pub nombre_corto: String,
    pub correo: String,
    pub plan_id: String,
    pub plan_nombre: String,
    pub plan_estado: String,
    pub renueva_el: Option<NaiveDate>,
}
