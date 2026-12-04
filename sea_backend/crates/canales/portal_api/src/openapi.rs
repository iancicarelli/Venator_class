//! Contrato OpenAPI de la API, servido en `GET /api/openapi.json`. Cada ruta nueva se agrega a
//! `paths(...)` y sus tipos a `components(...)`.

use axum::Json;
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Venator · API del portal de clientes (demo)",
        description = "Portal de clientes de una multitienda ficticia. Todos los datos son ficticios.",
    ),
    paths(crate::salud::salud),
    components(schemas(crate::salud::Salud, crate::error::CuerpoError)),
    tags((name = "servicio", description = "Estado del servicio")),
)]
pub struct DocApi;

pub async fn documento() -> Json<utoipa::openapi::OpenApi> {
    Json(DocApi::openapi())
}
