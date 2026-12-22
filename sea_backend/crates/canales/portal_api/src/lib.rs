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
mod ip_cliente;
mod json;
mod limites;
mod openapi;
mod pdf;
mod rutas;
mod salud;
mod sesion;

use axum::{Router, extract::DefaultBodyLimit, middleware::from_fn_with_state, routing::get};

pub use error::ErrorApi;
pub use estado::{ConfigSesion, EstadoApp};
pub use ip_cliente::RedesProxy;
pub use limites::ConfigProteccion;

/// Rutas de la API, relativas a `/api`. Los límites por IP cubren solo `/portal`: `/salud` la consulta
/// el monitoreo. El servidor debe entregar `ConnectInfo<SocketAddr>` para conocer la IP.
pub fn router(estado: EstadoApp) -> Router {
    Router::new()
        .route("/salud", get(salud::salud))
        .route("/openapi.json", get(openapi::documento))
        .nest("/portal", rutas::router(&estado))
        .fallback(async || ErrorApi::NoEncontrado)
        .layer(DefaultBodyLimit::max(limites::MAX_CUERPO))
        .layer(from_fn_with_state(
            estado.clone(),
            limites::con_tiempo_maximo,
        ))
        .with_state(estado)
}
