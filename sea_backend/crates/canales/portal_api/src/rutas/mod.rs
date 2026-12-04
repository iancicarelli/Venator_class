//! Tabla de rutas del portal (`/api/portal/*`). El cliente es siempre el de la sesión: ninguna
//! ruta recibe un `{cliente_id}`. Las rutas se agregan desde F3 (ver PROYECTO.md §10).

mod cuenta;
mod demo;
mod facturacion;
mod pedidos;
mod suscripcion;

use axum::Router;

use crate::EstadoApp;

pub(crate) fn router() -> Router<EstadoApp> {
    Router::new()
}
