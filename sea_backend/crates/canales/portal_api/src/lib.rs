//! Canal HTTP del portal: rutas `/api/portal/*` en axum.
//!
//! Un canal depende de los crates de dominio, nunca al revés. Aquí no hay lógica de negocio:
//! se valida la entrada, se llama al dominio y se traduce el resultado a HTTP.

mod error;
mod estado;
mod openapi;
mod rutas;
mod sesion;
