//! Canal HTTP del portal: rutas `/api/*` en axum.
//!
//! Un canal depende de los crates de dominio, nunca al revés. Aquí no hay lógica de negocio:
//! se valida la entrada, se llama al dominio y se traduce el resultado a HTTP.
//!
//! El binario monta [`router`] bajo `/api`:
//! - `GET /api/salud`        → estado del servicio y de la BD (healthcheck del contenedor).
//! - `GET /api/openapi.json` → contrato OpenAPI.
//! - `/api/portal/*`         → rutas del portal.
//! - cualquier otra `/api/*` → 404 en JSON (nunca el `index.html` del front).

mod error;
mod estado;
mod json;
mod openapi;
mod pdf;
mod rutas;
mod salud;
mod sesion;

use axum::{Router, routing::get};

pub use error::ErrorApi;
pub use estado::{ConfigSesion, EstadoApp};

/// Rutas de la API, relativas a `/api`.
pub fn router(estado: EstadoApp) -> Router {
    Router::new()
        .route("/salud", get(salud::salud))
        .route("/openapi.json", get(openapi::documento))
        .nest("/portal", rutas::router())
        .fallback(async || ErrorApi::NoEncontrado)
        .with_state(estado)
}
