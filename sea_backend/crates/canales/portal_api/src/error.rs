//! Error de la API y su traducción a HTTP. Toda respuesta de error tiene la misma forma JSON:
//! `{ "codigo": "no_encontrado", "mensaje": "…" }`.

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, thiserror::Error)]
pub enum ErrorApi {
    #[error("el recurso no existe")]
    NoEncontrado,
    #[error("no hay una sesión de demo activa")]
    SinSesion,
    /// Cuerpo o parámetros sintácticamente inválidos (ej. JSON mal formado).
    #[error("{0}")]
    SolicitudInvalida(String),
    /// Entrada inválida por regla de negocio; el texto se muestra al usuario tal cual.
    #[error("{0}")]
    Validacion(String),
    #[error("hay demasiadas solicitudes, intenta en un momento")]
    Saturado,
    /// Error inesperado. El detalle va al log, nunca a la respuesta.
    #[error("error interno")]
    Interno(#[source] Box<dyn std::error::Error + Send + Sync>),
}

impl ErrorApi {
    pub fn interno(error: impl std::error::Error + Send + Sync + 'static) -> Self {
        Self::Interno(Box::new(error))
    }

    fn estado_y_codigo(&self) -> (StatusCode, &'static str) {
        match self {
            Self::NoEncontrado => (StatusCode::NOT_FOUND, "no_encontrado"),
            Self::SinSesion => (StatusCode::UNAUTHORIZED, "sin_sesion"),
            Self::SolicitudInvalida(_) => (StatusCode::BAD_REQUEST, "solicitud_invalida"),
            Self::Validacion(_) => (StatusCode::UNPROCESSABLE_ENTITY, "validacion"),
            Self::Saturado => (StatusCode::SERVICE_UNAVAILABLE, "saturado"),
            Self::Interno(_) => (StatusCode::INTERNAL_SERVER_ERROR, "interno"),
        }
    }
}

/// Cuerpo de toda respuesta de error.
#[derive(Serialize, ToSchema)]
pub struct CuerpoError {
    /// Código estable para que el front decida qué hacer.
    pub codigo: &'static str,
    /// Texto para mostrar.
    pub mensaje: String,
}

impl IntoResponse for ErrorApi {
    fn into_response(self) -> Response {
        if let Self::Interno(fuente) = &self {
            tracing::error!(error = %fuente, "error interno en la API");
        }
        let (estado, codigo) = self.estado_y_codigo();
        let cuerpo = CuerpoError {
            codigo,
            mensaje: self.to_string(),
        };
        (estado, Json(cuerpo)).into_response()
    }
}
