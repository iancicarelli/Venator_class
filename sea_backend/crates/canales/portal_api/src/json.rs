//! Extractores JSON que traducen cualquier error de parseo a [`ErrorApi`] en formato JSON
//! (`{ "codigo": "solicitud_invalida", "mensaje": "…" }`) en lugar de texto plano.

use axum::{
    body::Bytes,
    extract::{FromRequest, Request},
    http::StatusCode,
    response::IntoResponse,
};
use serde::de::DeserializeOwned;

use crate::ErrorApi;

async fn leer_cuerpo<S: Send + Sync>(req: Request, state: &S) -> Result<Bytes, ErrorApi> {
    Bytes::from_request(req, state).await.map_err(|rechazo| {
        if rechazo.into_response().status() == StatusCode::PAYLOAD_TOO_LARGE {
            ErrorApi::CuerpoGrande
        } else {
            ErrorApi::SolicitudInvalida("no se pudo leer el cuerpo de la solicitud".into())
        }
    })
}

/// Extractor de cuerpo JSON obligatorio con rechazo uniforme en JSON (`400`).
pub struct JsonApi<T>(pub T);

impl<S, T> FromRequest<S> for JsonApi<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = ErrorApi;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let bytes = leer_cuerpo(req, state).await?;

        if bytes.iter().all(u8::is_ascii_whitespace) {
            return Err(ErrorApi::SolicitudInvalida(
                "falta el cuerpo JSON de la solicitud".into(),
            ));
        }

        let valor = serde_json::from_slice::<T>(&bytes).map_err(|_| {
            ErrorApi::SolicitudInvalida(
                "el cuerpo JSON no es válido o tiene campos incorrectos".into(),
            )
        })?;
        Ok(Self(valor))
    }
}

/// Extractor de cuerpo JSON opcional: si el cuerpo está vacío devuelve `T::default()`;
/// si trae contenido y el JSON está mal formado o no coincide con el esquema, devuelve `400` JSON.
pub struct JsonOpcional<T>(pub T);

impl<S, T> FromRequest<S> for JsonOpcional<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Default,
{
    type Rejection = ErrorApi;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let bytes = leer_cuerpo(req, state).await?;

        if bytes.iter().all(u8::is_ascii_whitespace) {
            return Ok(Self(T::default()));
        }

        let valor = serde_json::from_slice::<T>(&bytes).map_err(|_| {
            ErrorApi::SolicitudInvalida(
                "el cuerpo JSON no es válido o tiene campos incorrectos".into(),
            )
        })?;
        Ok(Self(valor))
    }
}
