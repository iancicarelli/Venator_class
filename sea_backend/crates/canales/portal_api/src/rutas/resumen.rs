//! Dashboard de Inicio: payload agregado en una sola llamada (`GET /api/portal/resumen`).

use axum::{Json, extract::State};
use cuentas::tipos::UsuarioSesion;
use pagos::tipos::{MetodoPago, ProximoCobro};
use pedidos::tipos::{PedidoDetalle, PedidoResumen};
use serde::Serialize;
use suscripciones::tipos::{PlanCatalogo, SuscripcionActual};
use utoipa::ToSchema;

use crate::{ErrorApi, EstadoApp, sesion::SesionDemo};

/// Valor referencial del despacho estándar en CLP (coincide con la semilla de clientes Gratis).
const COSTO_DESPACHO_ESTANDAR: i64 = 3_990;

#[derive(Debug, Serialize, ToSchema)]
pub struct ResumenInicio {
    pub usuario: UsuarioSesion,
    pub pedido_activo: Option<PedidoDetalle>,
    pub proximo_cobro: Option<ProximoCobro>,
    pub metodo_principal: Option<MetodoPago>,
    pub comprado_anio: i64,
    pub pedidos_anio: i64,
    pub ahorro_estimado: i64,
    pub pedidos_recientes: Vec<PedidoResumen>,
    pub suscripcion: SuscripcionActual,
    pub plan_siguiente: Option<PlanCatalogo>,
}

/// Resumen consolidado para la pantalla de Inicio del portal.
///
/// Las consultas corren de forma secuencial para ocupar como máximo una conexión del pool por
/// solicitud (el pool por defecto tiene 5 conexiones) y evitar esperas en cola bajo concurrencia.
#[utoipa::path(
    get,
    path = "/api/portal/resumen",
    tag = "portal",
    responses(
        (status = 200, description = "Resumen del portal", body = ResumenInicio),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
    )
)]
pub async fn obtener(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
) -> Result<Json<ResumenInicio>, ErrorApi> {
    let cid = sesion.cliente_id;

    let usuario = cuentas::selectors::obtener_usuario_sesion(&estado.bd, cid)
        .await
        .map_err(ErrorApi::interno)?;
    let pedido_activo = pedidos::selectors::obtener_pedido_activo(&estado.bd, cid)
        .await
        .map_err(ErrorApi::interno)?;
    let metricas = pedidos::selectors::obtener_metricas_anuales(&estado.bd, cid)
        .await
        .map_err(ErrorApi::interno)?;
    let pedidos_todos = pedidos::selectors::listar_pedidos(&estado.bd, cid, None)
        .await
        .map_err(ErrorApi::interno)?;
    let suscripcion_res = suscripciones::selectors::obtener_resumen(&estado.bd, cid)
        .await
        .map_err(ErrorApi::interno)?;
    let proximo_cobro = pagos::selectors::obtener_proximo_cobro(&estado.bd, cid)
        .await
        .map_err(ErrorApi::interno)?;
    let metodo_principal = pagos::selectors::obtener_metodo_principal(&estado.bd, cid)
        .await
        .map_err(ErrorApi::interno)?;

    let activo_id = pedido_activo.as_ref().map(|p| p.id);
    let pedidos_recientes: Vec<PedidoResumen> = pedidos_todos
        .into_iter()
        .filter(|p| Some(p.id) != activo_id)
        .take(3)
        .collect();

    let ahorro_estimado = if suscripcion_res.actual.plan_id == "gratis" {
        metricas.ahorro_descuentos
    } else {
        metricas.ahorro_descuentos + metricas.pedidos_despacho_gratis * COSTO_DESPACHO_ESTANDAR
    };

    Ok(Json(ResumenInicio {
        usuario,
        pedido_activo,
        proximo_cobro,
        metodo_principal,
        comprado_anio: metricas.total_comprado,
        pedidos_anio: metricas.cantidad_pedidos,
        ahorro_estimado,
        pedidos_recientes,
        suscripcion: suscripcion_res.actual,
        plan_siguiente: suscripcion_res.plan_siguiente,
    }))
}
