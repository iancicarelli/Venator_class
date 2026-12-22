//! Extractor de la sesión demo (cookie `venator_sesion`: `HttpOnly` + `SameSite=Lax`,
//! `Secure` configurable según `COOKIE_SEGURA`).

use axum::{extract::FromRequestParts, http::request::Parts};
use axum_extra::extract::cookie::{Cookie, CookieJar};

use crate::{ErrorApi, EstadoApp};

pub const NOMBRE_COOKIE: &str = "venator_sesion";

/// Sesión autenticada extraída desde la cookie `venator_sesion`.
#[derive(Debug, Clone)]
pub struct SesionDemo {
    pub cliente_id: i64,
    #[allow(dead_code)]
    pub plantilla_id: i64,
    pub token_hash: String,
}

impl FromRequestParts<EstadoApp> for SesionDemo {
    type Rejection = ErrorApi;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &EstadoApp,
    ) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_headers(&parts.headers);
        let token = jar
            .get(NOMBRE_COOKIE)
            .map(Cookie::value)
            .filter(|v| !v.is_empty())
            .ok_or(ErrorApi::SinSesion)?;

        let token_hash = cuentas::services::hashear_token(token);
        let sesion = cuentas::selectors::obtener_sesion(&state.bd, &token_hash)
            .await
            .map_err(ErrorApi::interno)?
            .ok_or(ErrorApi::SinSesion)?;

        Ok(Self {
            cliente_id: sesion.cliente_id,
            plantilla_id: sesion.plantilla_id,
            token_hash,
        })
    }
}

/// Construye la cookie de sesión activa con `HttpOnly`, `SameSite=Lax`, `Path=/` y `Max-Age`.
pub fn construir_cookie(token: &str, segura: bool, ttl_horas: i64) -> Cookie<'static> {
    let max_age = ttl_horas.saturating_mul(3600).max(0);
    let sufijo_segura = if segura { "; Secure" } else { "" };
    let texto = format!(
        "{NOMBRE_COOKIE}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{sufijo_segura}"
    );
    Cookie::parse_encoded(texto)
        .expect("formato de cookie válido")
        .into_owned()
}

/// Construye la cookie expirada (`Max-Age=0`) para limpiar la sesión en el navegador al salir.
pub fn cookie_expirada(segura: bool) -> Cookie<'static> {
    let sufijo_segura = if segura { "; Secure" } else { "" };
    let texto =
        format!("{NOMBRE_COOKIE}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{sufijo_segura}");
    Cookie::parse_encoded(texto)
        .expect("formato de cookie expirada válido")
        .into_owned()
}
