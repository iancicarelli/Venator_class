//! `GET /api/salud`: lo consulta el healthcheck del contenedor y el monitoreo externo.

use axum::{Json, extract::State, http::StatusCode};
use serde::Serialize;
use utoipa::ToSchema;

use crate::EstadoApp;

#[derive(Serialize, ToSchema)]
pub struct Salud {
    /// `ok` si todo responde; `degradado` si la BD no.
    pub estado: &'static str,
    /// `ok` o `sin_conexion`.
    pub bd: &'static str,
    /// Versión del binario.
    pub version: &'static str,
}

/// Estado del servicio y de la BD.
#[utoipa::path(
    get,
    path = "/api/salud",
    tag = "servicio",
    responses(
        (status = 200, description = "Servicio y BD operativos", body = Salud),
        (status = 503, description = "La BD no responde", body = Salud),
    )
)]
pub async fn salud(State(estado): State<EstadoApp>) -> (StatusCode, Json<Salud>) {
    let bd_ok = estado.bd.ping().await.is_ok();
    let codigo = if bd_ok {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (
        codigo,
        Json(Salud {
            estado: if bd_ok { "ok" } else { "degradado" },
            bd: if bd_ok { "ok" } else { "sin_conexion" },
            version: env!("CARGO_PKG_VERSION"),
        }),
    )
}
