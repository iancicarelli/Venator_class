//! Contrato OpenAPI de la API, servido en `GET /api/openapi.json`. Cada ruta nueva se agrega a
//! `paths(...)` y sus tipos a `components(...)`.

use axum::Json;
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Venator · API del portal de clientes (demo)",
        description = "Portal de clientes de una multitienda ficticia. Todos los datos son ficticios. Las rutas de `/api/portal` tienen un límite de solicitudes por IP: al superarlo responden `429` con `Retry-After`.",
    ),
    paths(
        crate::salud::salud,
        crate::rutas::demo::plantillas,
        crate::rutas::demo::entrar,
        crate::rutas::demo::reiniciar,
        crate::rutas::demo::salir,
        crate::rutas::demo::yo,
        crate::rutas::resumen::obtener,
        crate::rutas::pedidos::listar,
        crate::rutas::pedidos::detalle,
        crate::rutas::suscripcion::obtener,
        crate::rutas::suscripcion::cambiar,
        crate::rutas::suscripcion::cancelar,
        crate::rutas::suscripcion::reactivar,
        crate::rutas::facturacion::boletas,
        crate::rutas::facturacion::descargar_pdf,
        crate::rutas::facturacion::exportar_csv,
        crate::rutas::facturacion::reintentar_boleta,
        crate::rutas::facturacion::metodos,
        crate::rutas::facturacion::agregar_metodo,
        crate::rutas::facturacion::marcar_metodo_principal,
        crate::rutas::facturacion::eliminar_metodo,
        crate::rutas::cuenta::obtener,
        crate::rutas::cuenta::actualizar_perfil,
        crate::rutas::cuenta::actualizar_preferencias,
        crate::rutas::cuenta::crear_direccion,
        crate::rutas::cuenta::marcar_direccion_principal,
        crate::rutas::cuenta::eliminar_direccion,
    ),
    components(schemas(
        crate::salud::Salud,
        crate::error::CuerpoError,
        crate::rutas::demo::EntradaDemo,
        crate::rutas::demo::AvisoPortal,
        crate::rutas::demo::RespuestaYo,
        crate::rutas::resumen::ResumenInicio,
        crate::rutas::suscripcion::EntradaCambiarPlan,
        cuentas::tipos::PlantillaDemo,
        cuentas::tipos::UsuarioSesion,
        clientes::tipos::PerfilCliente,
        clientes::tipos::PreferenciasAvisos,
        clientes::tipos::Direccion,
        clientes::tipos::CuentaCliente,
        clientes::tipos::EntradaPerfil,
        clientes::tipos::EntradaDireccion,
        suscripciones::tipos::PlanCatalogo,
        suscripciones::tipos::SuscripcionActual,
        suscripciones::tipos::ResumenSuscripcion,
        pedidos::tipos::PedidoResumen,
        pedidos::tipos::ItemPedido,
        pedidos::tipos::EventoPedido,
        pedidos::tipos::BoletaVinculada,
        pedidos::tipos::PedidoDetalle,
        pagos::tipos::MetodoPago,
        pagos::tipos::EntradaMetodoPago,
        pagos::tipos::Boleta,
        pagos::tipos::ProximoCobro,
        pagos::tipos::ResumenFacturacion,
    )),
    tags(
        (name = "servicio", description = "Estado del servicio"),
        (name = "demo", description = "Entrada, salida y sesión demo"),
        (name = "portal", description = "Resumen del inicio"),
        (name = "pedidos", description = "Historial, detalle y seguimiento de pedidos"),
        (name = "suscripcion", description = "Planes y gestión de suscripción"),
        (name = "facturacion", description = "Boletas, reintentos y métodos de pago enmascarados"),
        (name = "cuenta", description = "Perfil, preferencias y direcciones"),
    ),
)]
pub struct DocApi;

pub async fn documento() -> Json<utoipa::openapi::OpenApi> {
    Json(DocApi::openapi())
}
