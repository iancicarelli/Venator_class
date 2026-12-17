//! Mi cuenta: ficha personal, preferencias de avisos y libreta de direcciones del cliente.

use axum::{
    Json,
    extract::{Path, State},
};
use clientes::{
    error::ErrorCliente,
    tipos::{CuentaCliente, EntradaDireccion, EntradaPerfil, PreferenciasAvisos},
};

use crate::{ErrorApi, EstadoApp, json::JsonApi, sesion::SesionDemo};

fn mapear_error(err: ErrorCliente) -> ErrorApi {
    match err {
        ErrorCliente::NoEncontrado | ErrorCliente::DireccionNoEncontrada => ErrorApi::NoEncontrado,
        ErrorCliente::Validacion(msg) => ErrorApi::Validacion(msg),
        ErrorCliente::Bd(e) => ErrorApi::interno(e),
    }
}

/// Ficha del cliente, preferencias de avisos y libreta de direcciones.
#[utoipa::path(
    get,
    path = "/api/portal/cuenta",
    tag = "cuenta",
    responses(
        (status = 200, description = "Datos de la cuenta", body = CuentaCliente),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
    )
)]
pub async fn obtener(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
) -> Result<Json<CuentaCliente>, ErrorApi> {
    let cuenta = clientes::selectors::obtener_cuenta(&estado.bd, sesion.cliente_id)
        .await
        .map_err(mapear_error)?;
    Ok(Json(cuenta))
}

/// Actualiza los datos personales del cliente (nombre, nombre corto, correo y teléfono).
#[utoipa::path(
    patch,
    path = "/api/portal/cuenta/perfil",
    tag = "cuenta",
    request_body = EntradaPerfil,
    responses(
        (status = 200, description = "Perfil actualizado", body = CuentaCliente),
        (status = 400, description = "JSON inválido", body = crate::error::CuerpoError),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
        (status = 422, description = "Error de validación", body = crate::error::CuerpoError),
    )
)]
pub async fn actualizar_perfil(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
    JsonApi(entrada): JsonApi<EntradaPerfil>,
) -> Result<Json<CuentaCliente>, ErrorApi> {
    let cuenta = clientes::services::actualizar_perfil(&estado.bd, sesion.cliente_id, entrada)
        .await
        .map_err(mapear_error)?;
    Ok(Json(cuenta))
}

/// Actualiza las preferencias de avisos del cliente.
#[utoipa::path(
    patch,
    path = "/api/portal/cuenta/preferencias",
    tag = "cuenta",
    request_body = PreferenciasAvisos,
    responses(
        (status = 200, description = "Preferencias actualizadas", body = PreferenciasAvisos),
        (status = 400, description = "JSON inválido", body = crate::error::CuerpoError),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
    )
)]
pub async fn actualizar_preferencias(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
    JsonApi(entrada): JsonApi<PreferenciasAvisos>,
) -> Result<Json<PreferenciasAvisos>, ErrorApi> {
    let prefs = clientes::services::actualizar_preferencias(&estado.bd, sesion.cliente_id, entrada)
        .await
        .map_err(mapear_error)?;
    Ok(Json(prefs))
}

/// Crea una nueva dirección de despacho (máx. 5 por sesión).
#[utoipa::path(
    post,
    path = "/api/portal/cuenta/direcciones",
    tag = "cuenta",
    request_body = EntradaDireccion,
    responses(
        (status = 200, description = "Dirección agregada", body = CuentaCliente),
        (status = 400, description = "JSON inválido", body = crate::error::CuerpoError),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
        (status = 422, description = "Error de validación", body = crate::error::CuerpoError),
    )
)]
pub async fn crear_direccion(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
    JsonApi(entrada): JsonApi<EntradaDireccion>,
) -> Result<Json<CuentaCliente>, ErrorApi> {
    let cuenta = clientes::services::crear_direccion(&estado.bd, sesion.cliente_id, entrada)
        .await
        .map_err(mapear_error)?;
    Ok(Json(cuenta))
}

/// Marca una dirección existente como principal.
#[utoipa::path(
    patch,
    path = "/api/portal/cuenta/direcciones/{id}/principal",
    tag = "cuenta",
    params(
        ("id" = i64, Path, description = "ID de la dirección"),
    ),
    responses(
        (status = 200, description = "Dirección principal actualizada", body = CuentaCliente),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
        (status = 404, description = "Dirección no encontrada", body = crate::error::CuerpoError),
    )
)]
pub async fn marcar_direccion_principal(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
    Path(id): Path<i64>,
) -> Result<Json<CuentaCliente>, ErrorApi> {
    let cuenta = clientes::services::marcar_principal(&estado.bd, sesion.cliente_id, id)
        .await
        .map_err(mapear_error)?;
    Ok(Json(cuenta))
}

/// Elimina una dirección de despacho (siempre debe quedar al menos una).
#[utoipa::path(
    delete,
    path = "/api/portal/cuenta/direcciones/{id}",
    tag = "cuenta",
    params(
        ("id" = i64, Path, description = "ID de la dirección"),
    ),
    responses(
        (status = 200, description = "Dirección eliminada", body = CuentaCliente),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
        (status = 404, description = "Dirección no encontrada", body = crate::error::CuerpoError),
        (status = 422, description = "No se puede eliminar la única dirección", body = crate::error::CuerpoError),
    )
)]
pub async fn eliminar_direccion(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
    Path(id): Path<i64>,
) -> Result<Json<CuentaCliente>, ErrorApi> {
    let cuenta = clientes::services::eliminar_direccion(&estado.bd, sesion.cliente_id, id)
        .await
        .map_err(mapear_error)?;
    Ok(Json(cuenta))
}
