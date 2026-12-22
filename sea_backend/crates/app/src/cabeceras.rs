//! Cabeceras de seguridad de toda respuesta: CSP, `X-Frame-Options` y `Permissions-Policy`. Las que
//! dependen de HTTPS o son comunes a cualquier sitio (HSTS, `nosniff`, `Referrer-Policy`) las pone
//! el proxy.

use axum::{
    Router,
    http::{HeaderName, HeaderValue, header},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use sha2::{Digest, Sha256};
use tower_http::set_header::SetResponseHeaderLayer;

const PERMISOS: &str = "camera=(), microphone=(), geolocation=(), payment=(), usb=()";

/// Política de contenido: todo desde el mismo origen y nada en línea, salvo los scripts que ya trae
/// `index` (Trunk genera uno para arrancar el WASM), que se autorizan por su hash.
///
/// El hash cambia en cada build del front: tras un `trunk build` hay que reiniciar el servidor.
pub fn politica_contenido(index: &str) -> HeaderValue {
    let hashes: String = scripts_en_linea(index)
        .map(|script| format!(" 'sha256-{}'", STANDARD.encode(Sha256::digest(script))))
        .collect();
    let politica = format!(
        "default-src 'none'; \
         script-src 'self' 'wasm-unsafe-eval'{hashes}; \
         style-src 'self'; \
         img-src 'self'; \
         font-src 'self'; \
         connect-src 'self'; \
         form-action 'self'; \
         base-uri 'none'; \
         frame-ancestors 'none'"
    );
    HeaderValue::from_str(&politica).expect("la política solo tiene ASCII visible")
}

/// Contenido exacto de cada `<script>` sin `src`. Alcanza para el HTML que genera Trunk; no es un
/// analizador de HTML general.
fn scripts_en_linea(html: &str) -> impl Iterator<Item = &str> {
    html.split("<script").skip(1).filter_map(|resto| {
        let (atributos, resto) = resto.split_once('>')?;
        let (contenido, _) = resto.split_once("</script")?;
        (!atributos.contains(" src=")).then_some(contenido)
    })
}

/// Agrega las cabeceras a todas las respuestas del router, también a los errores.
pub fn aplicar(app: Router, politica: HeaderValue) -> Router {
    let fijar =
        |nombre: HeaderName, valor: HeaderValue| SetResponseHeaderLayer::overriding(nombre, valor);
    app.layer(fijar(header::CONTENT_SECURITY_POLICY, politica))
        .layer(fijar(
            header::X_FRAME_OPTIONS,
            HeaderValue::from_static("DENY"),
        ))
        .layer(fijar(
            HeaderName::from_static("permissions-policy"),
            HeaderValue::from_static(PERMISOS),
        ))
}

#[cfg(test)]
mod pruebas {
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    use super::*;

    #[test]
    fn autoriza_solo_los_scripts_en_linea() {
        let html = r#"<head><script src="/a.js"></script>
            <script type="module">alert('hola')</script></head>"#;
        assert_eq!(
            scripts_en_linea(html).collect::<Vec<_>>(),
            ["alert('hola')"]
        );
        let politica = politica_contenido(html);
        let politica = politica.to_str().unwrap();
        // printf "alert('hola')" | openssl dgst -sha256 -binary | base64
        assert!(
            politica.contains("script-src 'self' 'wasm-unsafe-eval' 'sha256-1nAZetdOMGPsg3IHBHYQQQdKCIvcmuXtRQlqIrqdDhE=';"),
            "{politica}"
        );
        assert!(!politica.contains("unsafe-inline"));
    }

    #[test]
    fn sin_index_no_autoriza_nada_en_linea() {
        let politica = politica_contenido("");
        assert!(
            politica
                .to_str()
                .unwrap()
                .contains("script-src 'self' 'wasm-unsafe-eval';")
        );
    }

    #[tokio::test]
    async fn van_en_toda_respuesta() {
        let app = aplicar(Router::new(), politica_contenido(""));
        let req = Request::get("/no-existe").body(Body::empty()).unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), 404);
        for nombre in [
            "content-security-policy",
            "x-frame-options",
            "permissions-policy",
        ] {
            assert!(resp.headers().contains_key(nombre), "falta {nombre}");
        }
    }
}
