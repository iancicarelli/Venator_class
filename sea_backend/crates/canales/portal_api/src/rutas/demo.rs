//! Entrada y salida de la demo: listar plantillas, entrar (clona plantilla), reiniciar, salir y `yo`.

use axum::{Json, extract::State, http::StatusCode};
use axum_extra::extract::CookieJar;
use cuentas::{
    error::ErrorCuenta,
    tipos::{PlantillaDemo, UsuarioSesion},
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{
    ErrorApi, EstadoApp,
    json::JsonOpcional,
    sesion::{NOMBRE_COOKIE, SesionDemo, construir_cookie, cookie_expirada},
};

#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct EntradaDemo {
    /// ID del cliente plantilla a clonar. Si se omite, se entra con la plantilla principal.
    pub plantilla_id: Option<i64>,
}

/// Aviso derivado dinámicamente desde los datos del cliente (sin tablas adicionales).
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct AvisoPortal {
    pub titulo: String,
    pub detalle: String,
    /// `ok`, `aviso`, `error` o `neutro`.
    pub tono: &'static str,
    pub ruta: String,
}

/// Respuesta de `GET /api/portal/demo/yo`: datos del usuario + avisos derivados para la campana.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RespuestaYo {
    #[serde(flatten)]
    pub usuario: UsuarioSesion,
    pub avisos: Vec<AvisoPortal>,
}

async fn construir_avisos(bd: &sea_orm::DatabaseConnection, cliente_id: i64) -> Vec<AvisoPortal> {
    let mut avisos = Vec::new();

    if let Ok(Some(activo)) = pedidos::selectors::obtener_pedido_activo(bd, cliente_id).await {
        let estado_txt = match activo.estado.as_str() {
            "confirmado" => "confirmado",
            "preparado" => "en preparación",
            _ => "en camino",
        };
        let detalle = match activo.entrega_estimada {
            Some(fecha) => format!("Llegada estimada: {fecha}"),
            None => "Seguimiento activo en tu historial".to_string(),
        };
        avisos.push(AvisoPortal {
            titulo: format!("Pedido {} {estado_txt}", activo.numero),
            detalle,
            tono: "aviso",
            ruta: format!("/portal/pedidos/{}", activo.numero),
        });
    }

    if let Ok(fact) = pagos::selectors::obtener_facturacion(bd, cliente_id, None).await {
        if fact.cantidad_rechazadas > 0 {
            let titulo = if fact.cantidad_rechazadas == 1 {
                "Tienes 1 cobro rechazado".to_string()
            } else {
                format!("Tienes {} cobros rechazados", fact.cantidad_rechazadas)
            };
            avisos.push(AvisoPortal {
                titulo,
                detalle: "Puedes reintentar el pago desde Facturación.".to_string(),
                tono: "error",
                ruta: "/portal/facturacion".to_string(),
            });
        }
        if let Some(prox) = fact.proximo_cobro {
            avisos.push(AvisoPortal {
                titulo: format!("Próximo cobro: {}", prox.concepto),
                detalle: format!("Programado para {}", prox.fecha),
                tono: "aviso",
                ruta: "/portal/facturacion".to_string(),
            });
        }
    }

    avisos
}

/// Lista los perfiles plantilla disponibles para iniciar la demo.
#[utoipa::path(
    get,
    path = "/api/portal/demo/plantillas",
    tag = "demo",
    responses(
        (status = 200, description = "Plantillas disponibles", body = [PlantillaDemo]),
    )
)]
pub async fn plantillas(
    State(estado): State<EstadoApp>,
) -> Result<Json<Vec<PlantillaDemo>>, ErrorApi> {
    let lista = cuentas::selectors::listar_plantillas(&estado.bd)
        .await
        .map_err(ErrorApi::interno)?;
    Ok(Json(lista))
}

/// Abre una sesión demo clonando la plantilla elegida y fija la cookie `venator_sesion`.
#[utoipa::path(
    post,
    path = "/api/portal/demo/entrar",
    tag = "demo",
    request_body(content = Option<EntradaDemo>, description = "Plantilla a clonar (opcional)"),
    responses(
        (status = 200, description = "Sesión creada", body = RespuestaYo),
        (status = 400, description = "Cuerpo JSON inválido", body = crate::error::CuerpoError),
        (status = 404, description = "Plantilla inexistente", body = crate::error::CuerpoError),
        (status = 429, description = "Demasiadas entradas desde la misma IP (ver `Retry-After`)", body = crate::error::CuerpoError),
        (status = 503, description = "Límite de sesiones demo alcanzado", body = crate::error::CuerpoError),
    )
)]
pub async fn entrar(
    State(estado): State<EstadoApp>,
    jar: CookieJar,
    JsonOpcional(entrada): JsonOpcional<EntradaDemo>,
) -> Result<(CookieJar, Json<RespuestaYo>), ErrorApi> {
    // Si ya traía una sesión, la nueva la reemplaza para no dejar copias huérfanas.
    let hash_previo = jar
        .get(NOMBRE_COOKIE)
        .map(|cookie| cuentas::services::hashear_token(cookie.value()));

    let creada = cuentas::services::crear_sesion(
        &estado.bd,
        entrada.plantilla_id,
        estado.sesion.ttl_horas,
        estado.sesion.max_sesiones,
        hash_previo.as_deref(),
    )
    .await
    .map_err(|err| match err {
        ErrorCuenta::PlantillaNoEncontrada => ErrorApi::NoEncontrado,
        ErrorCuenta::Saturado => ErrorApi::Saturado,
        ErrorCuenta::SinSesion => ErrorApi::SinSesion,
        ErrorCuenta::Bd(e) => ErrorApi::interno(e),
    })?;

    let usuario = cuentas::selectors::obtener_usuario_sesion(&estado.bd, creada.cliente_id)
        .await
        .map_err(ErrorApi::interno)?;
    let avisos = construir_avisos(&estado.bd, creada.cliente_id).await;

    let cookie = construir_cookie(
        &creada.token,
        estado.sesion.cookie_segura,
        estado.sesion.ttl_horas,
    );
    Ok((jar.add(cookie), Json(RespuestaYo { usuario, avisos })))
}

/// Re-clona la plantilla original para la sesión actual manteniendo la misma cookie.
#[utoipa::path(
    post,
    path = "/api/portal/demo/reiniciar",
    tag = "demo",
    responses(
        (status = 200, description = "Sesión reiniciada a la plantilla original", body = RespuestaYo),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
    )
)]
pub async fn reiniciar(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
) -> Result<Json<RespuestaYo>, ErrorApi> {
    let nuevo_cliente_id = cuentas::services::reiniciar_sesion(&estado.bd, &sesion.token_hash)
        .await
        .map_err(|err| match err {
            ErrorCuenta::SinSesion => ErrorApi::SinSesion,
            ErrorCuenta::PlantillaNoEncontrada => ErrorApi::NoEncontrado,
            otro => ErrorApi::interno(otro),
        })?;

    let usuario = cuentas::selectors::obtener_usuario_sesion(&estado.bd, nuevo_cliente_id)
        .await
        .map_err(ErrorApi::interno)?;
    let avisos = construir_avisos(&estado.bd, nuevo_cliente_id).await;

    Ok(Json(RespuestaYo { usuario, avisos }))
}

/// Cierra la sesión actual, borra la copia del cliente en BD y limpia la cookie.
#[utoipa::path(
    post,
    path = "/api/portal/demo/salir",
    tag = "demo",
    responses(
        (status = 204, description = "Sesión cerrada y cookie limpiada"),
    )
)]
pub async fn salir(
    State(estado): State<EstadoApp>,
    jar: CookieJar,
) -> Result<(CookieJar, StatusCode), ErrorApi> {
    if let Some(cookie) = jar.get(NOMBRE_COOKIE) {
        let token_hash = cuentas::services::hashear_token(cookie.value());
        cuentas::services::cerrar_sesion(&estado.bd, &token_hash)
            .await
            .map_err(ErrorApi::interno)?;
    }

    let jar = jar.add(cookie_expirada(estado.sesion.cookie_segura));
    Ok((jar, StatusCode::NO_CONTENT))
}

/// Verifica la sesión activa y devuelve los datos básicos del cliente + avisos para el marco.
#[utoipa::path(
    get,
    path = "/api/portal/demo/yo",
    tag = "demo",
    responses(
        (status = 200, description = "Sesión activa", body = RespuestaYo),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
    )
)]
pub async fn yo(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
) -> Result<Json<RespuestaYo>, ErrorApi> {
    let usuario = cuentas::selectors::obtener_usuario_sesion(&estado.bd, sesion.cliente_id)
        .await
        .map_err(|err| match err {
            ErrorCuenta::SinSesion => ErrorApi::SinSesion,
            otro => ErrorApi::interno(otro),
        })?;
    let avisos = construir_avisos(&estado.bd, sesion.cliente_id).await;
    Ok(Json(RespuestaYo { usuario, avisos }))
}
