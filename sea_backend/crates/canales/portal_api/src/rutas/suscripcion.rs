//! Suscripción: catálogo de planes, plan actual y gestión (cambiar, cancelar, reactivar).

use axum::{Json, extract::State};
use serde::Deserialize;
use suscripciones::{error::ErrorSuscripcion, tipos::ResumenSuscripcion};
use utoipa::ToSchema;

use crate::{ErrorApi, EstadoApp, json::JsonApi, sesion::SesionDemo};

#[derive(Debug, Deserialize, ToSchema)]
pub struct EntradaCambiarPlan {
    /// Identificador del plan destino: `gratis`, `premium` o `ultra`.
    pub plan_id: String,
}

fn mapear_error(err: ErrorSuscripcion) -> ErrorApi {
    match err {
        ErrorSuscripcion::NoEncontrada => ErrorApi::NoEncontrado,
        ErrorSuscripcion::Validacion(msg) => ErrorApi::Validacion(msg),
        ErrorSuscripcion::Bd(e) => ErrorApi::interno(e),
    }
}

/// Plan actual del cliente y catálogo completo de planes con beneficios.
#[utoipa::path(
    get,
    path = "/api/portal/suscripcion",
    tag = "suscripcion",
    responses(
        (status = 200, description = "Suscripción y planes", body = ResumenSuscripcion),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
    )
)]
pub async fn obtener(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
) -> Result<Json<ResumenSuscripcion>, ErrorApi> {
    let resumen = suscripciones::selectors::obtener_resumen(&estado.bd, sesion.cliente_id)
        .await
        .map_err(mapear_error)?;
    Ok(Json(resumen))
}

/// Cambia el plan del cliente (`gratis`, `premium` o `ultra`) y ajusta la boleta pendiente.
#[utoipa::path(
    post,
    path = "/api/portal/suscripcion/cambiar",
    tag = "suscripcion",
    request_body = EntradaCambiarPlan,
    responses(
        (status = 200, description = "Plan actualizado", body = ResumenSuscripcion),
        (status = 400, description = "JSON inválido", body = crate::error::CuerpoError),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
        (status = 422, description = "Cambio no permitido", body = crate::error::CuerpoError),
    )
)]
pub async fn cambiar(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
    JsonApi(entrada): JsonApi<EntradaCambiarPlan>,
) -> Result<Json<ResumenSuscripcion>, ErrorApi> {
    let resumen =
        suscripciones::services::cambiar_plan(&estado.bd, sesion.cliente_id, &entrada.plan_id)
            .await
            .map_err(mapear_error)?;
    Ok(Json(resumen))
}

/// Cancela la suscripción paga activa (conserva beneficios hasta `renueva_el`).
#[utoipa::path(
    post,
    path = "/api/portal/suscripcion/cancelar",
    tag = "suscripcion",
    responses(
        (status = 200, description = "Suscripción cancelada", body = ResumenSuscripcion),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
        (status = 422, description = "No se puede cancelar", body = crate::error::CuerpoError),
    )
)]
pub async fn cancelar(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
) -> Result<Json<ResumenSuscripcion>, ErrorApi> {
    let resumen = suscripciones::services::cancelar(&estado.bd, sesion.cliente_id)
        .await
        .map_err(mapear_error)?;
    Ok(Json(resumen))
}

/// Reactiva una suscripción paga previamente cancelada.
#[utoipa::path(
    post,
    path = "/api/portal/suscripcion/reactivar",
    tag = "suscripcion",
    responses(
        (status = 200, description = "Suscripción reactivada", body = ResumenSuscripcion),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
        (status = 422, description = "No se puede reactivar", body = crate::error::CuerpoError),
    )
)]
pub async fn reactivar(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
) -> Result<Json<ResumenSuscripcion>, ErrorApi> {
    let resumen = suscripciones::services::reactivar(&estado.bd, sesion.cliente_id)
        .await
        .map_err(mapear_error)?;
    Ok(Json(resumen))
}
