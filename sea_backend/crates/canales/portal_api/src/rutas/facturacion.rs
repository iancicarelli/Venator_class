//! Facturación: boletas, reintento de cobro y métodos de pago enmascarados del cliente.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::IntoResponse,
};
use pagos::{
    error::ErrorPago,
    tipos::{EntradaMetodoPago, MetodoPago, ResumenFacturacion},
};
use serde::Deserialize;

use crate::{ErrorApi, EstadoApp, json::JsonApi, pdf, sesion::SesionDemo};

#[derive(Debug, Default, Deserialize)]
pub struct FiltroBoletas {
    pub filtro: Option<String>,
}

fn mapear_error(err: ErrorPago) -> ErrorApi {
    match err {
        ErrorPago::BoletaNoEncontrada | ErrorPago::MetodoNoEncontrado => ErrorApi::NoEncontrado,
        ErrorPago::FiltroInvalido => {
            ErrorApi::Validacion("el filtro debe ser todas, pendientes o pagadas".into())
        }
        ErrorPago::Validacion(msg) => ErrorApi::Validacion(msg),
        ErrorPago::Bd(e) => ErrorApi::interno(e),
    }
}

/// Resumen de facturación y boletas del cliente (filtrable por `?filtro=todas|pendientes|pagadas`).
#[utoipa::path(
    get,
    path = "/api/portal/facturacion/boletas",
    tag = "facturacion",
    params(
        ("filtro" = Option<String>, Query, description = "Filtro: todas, pendientes o pagadas"),
    ),
    responses(
        (status = 200, description = "Resumen y listado de boletas", body = ResumenFacturacion),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
        (status = 422, description = "Filtro inválido", body = crate::error::CuerpoError),
    )
)]
pub async fn boletas(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
    Query(query): Query<FiltroBoletas>,
) -> Result<Json<ResumenFacturacion>, ErrorApi> {
    let resumen = pagos::selectors::obtener_facturacion(
        &estado.bd,
        sesion.cliente_id,
        query.filtro.as_deref(),
    )
    .await
    .map_err(mapear_error)?;
    Ok(Json(resumen))
}

/// Simula el reintento de cobro de una boleta rechazada, pasándola a `pagada`.
#[utoipa::path(
    post,
    path = "/api/portal/facturacion/boletas/{id}/reintentar",
    tag = "facturacion",
    params(
        ("id" = i64, Path, description = "ID de la boleta rechazada"),
    ),
    responses(
        (status = 200, description = "Boleta marcada como pagada", body = ResumenFacturacion),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
        (status = 404, description = "Boleta no encontrada", body = crate::error::CuerpoError),
        (status = 422, description = "La boleta no está rechazada", body = crate::error::CuerpoError),
    )
)]
pub async fn reintentar_boleta(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
    Path(id): Path<i64>,
) -> Result<Json<ResumenFacturacion>, ErrorApi> {
    let resumen = pagos::services::reintentar_boleta(&estado.bd, sesion.cliente_id, id)
        .await
        .map_err(mapear_error)?;
    Ok(Json(resumen))
}

/// Genera y descarga un comprobante PDF de demostración para una boleta emitida.
#[utoipa::path(
    get,
    path = "/api/portal/facturacion/boletas/{id}/pdf",
    tag = "facturacion",
    params(
        ("id" = i64, Path, description = "ID de la boleta emitida"),
    ),
    responses(
        (status = 200, description = "Archivo PDF del comprobante", content_type = "application/pdf"),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
        (status = 404, description = "Boleta no encontrada", body = crate::error::CuerpoError),
        (status = 422, description = "Boleta pendiente sin folio emitido", body = crate::error::CuerpoError),
    )
)]
pub async fn descargar_pdf(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
    Path(id): Path<i64>,
) -> Result<impl IntoResponse, ErrorApi> {
    let datos = pagos::selectors::obtener_boleta_para_pdf(&estado.bd, sesion.cliente_id, id)
        .await
        .map_err(mapear_error)?;

    let bytes = pdf::generar_boleta_pdf(&datos);
    let mut cabeceras = HeaderMap::new();
    cabeceras.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/pdf"),
    );
    let disposicion = format!("attachment; filename=\"boleta-{}.pdf\"", datos.folio);
    if let Ok(val) = HeaderValue::from_str(&disposicion) {
        cabeceras.insert(header::CONTENT_DISPOSITION, val);
    }
    cabeceras.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));

    Ok((StatusCode::OK, cabeceras, bytes))
}

fn escapar_csv(valor: &str) -> String {
    if valor.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", valor.replace('"', "\"\""))
    } else {
        valor.to_string()
    }
}

/// Exporta las boletas del cliente en formato CSV (`folio,fecha,tipo,concepto,monto_clp,estado`).
#[utoipa::path(
    get,
    path = "/api/portal/facturacion/boletas/exportar.csv",
    tag = "facturacion",
    responses(
        (status = 200, description = "Archivo CSV de boletas", content_type = "text/csv; charset=utf-8"),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
    )
)]
pub async fn exportar_csv(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
) -> Result<impl IntoResponse, ErrorApi> {
    let resumen = pagos::selectors::obtener_facturacion(&estado.bd, sesion.cliente_id, None)
        .await
        .map_err(mapear_error)?;

    let mut csv = String::from("\u{FEFF}folio,fecha,tipo,concepto,monto_clp,estado\r\n");
    for b in resumen.boletas {
        let folio = b
            .folio
            .map(|f| f.to_string())
            .unwrap_or_else(|| "por_emitir".to_string());
        csv.push_str(&format!(
            "{},{},{},{},{},{}\r\n",
            escapar_csv(&folio),
            b.fecha,
            escapar_csv(&b.tipo),
            escapar_csv(&b.concepto),
            b.monto,
            escapar_csv(&b.estado),
        ));
    }

    let mut cabeceras = HeaderMap::new();
    cabeceras.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    cabeceras.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"venator-boletas.csv\""),
    );
    cabeceras.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));

    Ok((StatusCode::OK, cabeceras, csv))
}

/// Lista los métodos de pago enmascarados del cliente.
#[utoipa::path(
    get,
    path = "/api/portal/facturacion/metodos",
    tag = "facturacion",
    responses(
        (status = 200, description = "Métodos de pago", body = [MetodoPago]),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
    )
)]
pub async fn metodos(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
) -> Result<Json<Vec<MetodoPago>>, ErrorApi> {
    let lista = pagos::selectors::listar_metodos(&estado.bd, sesion.cliente_id)
        .await
        .map_err(mapear_error)?;
    Ok(Json(lista))
}

/// Agrega un medio de pago ficticio enmascarado (marca, últimos 4 dígitos y vencimiento).
#[utoipa::path(
    post,
    path = "/api/portal/facturacion/metodos",
    tag = "facturacion",
    request_body = EntradaMetodoPago,
    responses(
        (status = 200, description = "Medio de pago agregado", body = [MetodoPago]),
        (status = 400, description = "JSON inválido", body = crate::error::CuerpoError),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
        (status = 422, description = "Error de validación", body = crate::error::CuerpoError),
    )
)]
pub async fn agregar_metodo(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
    JsonApi(entrada): JsonApi<EntradaMetodoPago>,
) -> Result<Json<Vec<MetodoPago>>, ErrorApi> {
    let lista = pagos::services::agregar_metodo(&estado.bd, sesion.cliente_id, entrada)
        .await
        .map_err(mapear_error)?;
    Ok(Json(lista))
}

/// Marca un medio de pago existente como principal.
#[utoipa::path(
    patch,
    path = "/api/portal/facturacion/metodos/{id}/principal",
    tag = "facturacion",
    params(
        ("id" = i64, Path, description = "ID del medio de pago"),
    ),
    responses(
        (status = 200, description = "Medio principal actualizado", body = [MetodoPago]),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
        (status = 404, description = "Medio de pago no encontrado", body = crate::error::CuerpoError),
    )
)]
pub async fn marcar_metodo_principal(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
    Path(id): Path<i64>,
) -> Result<Json<Vec<MetodoPago>>, ErrorApi> {
    let lista = pagos::services::marcar_principal(&estado.bd, sesion.cliente_id, id)
        .await
        .map_err(mapear_error)?;
    Ok(Json(lista))
}

/// Elimina un medio de pago (no permite borrar el último con un plan pago activo).
#[utoipa::path(
    delete,
    path = "/api/portal/facturacion/metodos/{id}",
    tag = "facturacion",
    params(
        ("id" = i64, Path, description = "ID del medio de pago"),
    ),
    responses(
        (status = 200, description = "Medio de pago eliminado", body = [MetodoPago]),
        (status = 401, description = "Sin sesión activa", body = crate::error::CuerpoError),
        (status = 404, description = "Medio de pago no encontrado", body = crate::error::CuerpoError),
        (status = 422, description = "No se puede eliminar", body = crate::error::CuerpoError),
    )
)]
pub async fn eliminar_metodo(
    State(estado): State<EstadoApp>,
    sesion: SesionDemo,
    Path(id): Path<i64>,
) -> Result<Json<Vec<MetodoPago>>, ErrorApi> {
    let lista = pagos::services::eliminar_metodo(&estado.bd, sesion.cliente_id, id)
        .await
        .map_err(mapear_error)?;
    Ok(Json(lista))
}
