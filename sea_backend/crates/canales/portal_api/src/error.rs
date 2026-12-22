//! Error de la API y su traducción a HTTP. Toda respuesta de error tiene la misma forma JSON:
//! `{ "codigo": "no_encontrado", "mensaje": "…" }`.

use axum::{
    Json,
    http::{HeaderValue, StatusCode, header},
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
    /// Se alcanzó el tope global de sesiones demo.
    #[error("La demo está llena en este momento. Vuelve a intentar en unos minutos.")]
    Saturado,
    /// Límite por IP. `espera_seg` va en `Retry-After`.
    #[error("{mensaje}")]
    Limite { mensaje: String, espera_seg: u64 },
    #[error("La solicitud es demasiado grande.")]
    CuerpoGrande,
    #[error("El servidor tardó demasiado en responder. Vuelve a intentar.")]
    TiempoAgotado,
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
            Self::Limite { .. } => (StatusCode::TOO_MANY_REQUESTS, "limite"),
            Self::CuerpoGrande => (StatusCode::PAYLOAD_TOO_LARGE, "cuerpo_grande"),
            Self::TiempoAgotado => (StatusCode::SERVICE_UNAVAILABLE, "tiempo_agotado"),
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
        let mut resp = (estado, Json(cuerpo)).into_response();
        if let Self::Limite { espera_seg, .. } = self {
            resp.headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from(espera_seg));
        }
        resp
    }
}
