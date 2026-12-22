//! Tabla de rutas del portal (`/api/portal/*`). El cliente es siempre el de la sesión: ninguna
//! ruta recibe un `{cliente_id}`.

pub(crate) mod cuenta;
pub(crate) mod demo;
pub(crate) mod facturacion;
pub(crate) mod pedidos;
pub(crate) mod resumen;
pub(crate) mod suscripcion;

use axum::{
    Router,
    middleware::from_fn_with_state,
    routing::{delete, get, patch, post},
};

use crate::{EstadoApp, limites};

pub(crate) fn router(estado: &EstadoApp) -> Router<EstadoApp> {
    Router::new()
        // Demo / Sesión
        .route("/demo/plantillas", get(demo::plantillas))
        .route(
            "/demo/entrar",
            post(demo::entrar)
                .route_layer(from_fn_with_state(estado.clone(), limites::por_entrada)),
        )
        .route("/demo/reiniciar", post(demo::reiniciar))
        .route("/demo/salir", post(demo::salir))
        .route("/demo/yo", get(demo::yo))
        // Inicio
        .route("/resumen", get(resumen::obtener))
        // Pedidos
        .route("/pedidos", get(pedidos::listar))
        .route("/pedidos/{numero}", get(pedidos::detalle))
        // Suscripción
        .route("/suscripcion", get(suscripcion::obtener))
        .route("/suscripcion/cambiar", post(suscripcion::cambiar))
        .route("/suscripcion/cancelar", post(suscripcion::cancelar))
        .route("/suscripcion/reactivar", post(suscripcion::reactivar))
        // Facturación
        .route("/facturacion/boletas", get(facturacion::boletas))
        .route(
            "/facturacion/boletas/exportar.csv",
            get(facturacion::exportar_csv),
        )
        .route(
            "/facturacion/boletas/{id}/pdf",
            get(facturacion::descargar_pdf),
        )
        .route(
            "/facturacion/boletas/{id}/reintentar",
            post(facturacion::reintentar_boleta),
        )
        .route(
            "/facturacion/metodos",
            get(facturacion::metodos).post(facturacion::agregar_metodo),
        )
        .route(
            "/facturacion/metodos/{id}/principal",
            patch(facturacion::marcar_metodo_principal),
        )
        .route(
            "/facturacion/metodos/{id}",
            delete(facturacion::eliminar_metodo),
        )
        // Mi cuenta
        .route("/cuenta", get(cuenta::obtener))
        .route("/cuenta/perfil", patch(cuenta::actualizar_perfil))
        .route(
            "/cuenta/preferencias",
            patch(cuenta::actualizar_preferencias),
        )
        .route("/cuenta/direcciones", post(cuenta::crear_direccion))
        .route(
            "/cuenta/direcciones/{id}/principal",
            patch(cuenta::marcar_direccion_principal),
        )
        .route(
            "/cuenta/direcciones/{id}",
            delete(cuenta::eliminar_direccion),
        )
        .layer(from_fn_with_state(estado.clone(), limites::por_solicitud))
}
