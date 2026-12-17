//! Pedidos: historial, detalle y seguimiento del envío del cliente de la sesión.

use axum::{
    Json,
    extract::{Path, Query, State},
};
use pedidos::{
    error::ErrorPedido,
    tipos::{PedidoDetalle, PedidoResumen},
};
use serde::Deserialize;

use crate::{ErrorApi, EstadoApp, sesion::SesionDemo};

#[derive(Debug, Default, Deserialize)]
pub struct FiltroPedidos {
    pub estado: Option<String>,
}

/// Lista los pedidos del cliente autenticado (filtrable por `?estado=`).
#[utoipa::path(
    get,
    path = "/api/portal/pedidos",
    tag = "pedidos",
    params(
        ("estado" = Option<String>, Query, description = "Filtro opcional: todos, en_curso, entregados, otros o un estado puntual"),
    ),
    responses(
        (status = 200, description = "Listado de pedidos", body = [PedidoResumen]),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
        (status = 422, description = "Filtro inválido", body = crate::error::CuerpoError),
    )
)]
pub async fn listar(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
    Query(filtro): Query<FiltroPedidos>,
) -> Result<Json<Vec<PedidoResumen>>, ErrorApi> {
    let lista =
        pedidos::selectors::listar_pedidos(&estado.bd, sesion.cliente_id, filtro.estado.as_deref())
            .await
            .map_err(|err| match err {
                ErrorPedido::EstadoInvalido => {
                    ErrorApi::Validacion("el filtro de estado no es válido".into())
                }
                otro => ErrorApi::interno(otro),
            })?;
    Ok(Json(lista))
}

/// Obtiene el detalle completo de un pedido por su número (ítems, totales, seguimiento y boleta).
#[utoipa::path(
    get,
    path = "/api/portal/pedidos/{numero}",
    tag = "pedidos",
    params(
        ("numero" = String, Path, description = "Número del pedido, ej. VN-104821"),
    ),
    responses(
        (status = 200, description = "Detalle del pedido", body = PedidoDetalle),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
        (status = 404, description = "Pedido no encontrado", body = crate::error::CuerpoError),
    )
)]
pub async fn detalle(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
    Path(numero): Path<String>,
) -> Result<Json<PedidoDetalle>, ErrorApi> {
    let pedido =
        pedidos::selectors::obtener_pedido_por_numero(&estado.bd, sesion.cliente_id, &numero)
            .await
            .map_err(|err| match err {
                ErrorPedido::NoEncontrado => ErrorApi::NoEncontrado,
                otro => ErrorApi::interno(otro),
            })?;
    Ok(Json(pedido))
}
