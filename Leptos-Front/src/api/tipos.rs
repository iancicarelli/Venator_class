//! Tipos DTO que espejan el contrato JSON de `/api/portal/*`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlantillaDemo {
    pub id: i64,
    pub nombre: String,
    pub nombre_corto: String,
    pub plan_id: String,
    pub plan_nombre: String,
    pub plan_precio: i32,
    pub plan_gancho: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AvisoPortal {
    pub titulo: String,
    pub detalle: String,
    pub tono: String,
    pub ruta: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsuarioSesion {
    pub nombre: String,
    pub nombre_corto: String,
    pub correo: String,
    pub plan_id: String,
    pub plan_nombre: String,
    pub plan_estado: String,
    pub renueva_el: Option<String>,
    #[serde(default)]
    pub avisos: Vec<AvisoPortal>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanCatalogo {
    pub id: String,
    pub nombre: String,
    pub precio_mensual: i32,
    pub gancho: String,
    pub orden: i16,
    pub beneficios: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SuscripcionActual {
    pub plan_id: String,
    pub plan_nombre: String,
    pub precio_mensual: i32,
    pub estado: String,
    pub desde: String,
    pub renueva_el: Option<String>,
    pub beneficios: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PedidoResumen {
    pub id: i64,
    pub numero: String,
    pub creado_en: String,
    pub estado: String,
    pub resumen_productos: String,
    pub cantidad_items: i64,
    pub total: i32,
    pub entrega_estimada: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemPedido {
    pub id: i64,
    pub producto: String,
    pub cantidad: i16,
    pub precio_unitario: i32,
    pub subtotal: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventoPedido {
    pub paso: String,
    pub ocurrido_en: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BoletaVinculada {
    pub id: i64,
    pub folio: Option<i32>,
    pub monto: i32,
    pub estado: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PedidoDetalle {
    pub id: i64,
    pub numero: String,
    pub creado_en: String,
    pub estado: String,
    pub subtotal: i32,
    pub descuento: i32,
    pub despacho: i32,
    pub total: i32,
    pub entrega_estimada: Option<String>,
    pub direccion_entrega: String,
    pub items: Vec<ItemPedido>,
    pub eventos: Vec<EventoPedido>,
    pub boleta: Option<BoletaVinculada>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MetodoPago {
    pub id: i64,
    pub marca: String,
    pub ultimos4: String,
    pub vence_mes: i16,
    pub vence_anio: i16,
    pub principal: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProximoCobro {
    pub monto: i32,
    pub fecha: String,
    pub concepto: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Boleta {
    pub id: i64,
    pub folio: Option<i32>,
    pub tipo: String,
    pub pedido_id: Option<i64>,
    pub pedido_numero: Option<String>,
    pub concepto: String,
    pub fecha: String,
    pub monto: i32,
    pub estado: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResumenFacturacion {
    pub por_pagar: i64,
    pub cantidad_rechazadas: i64,
    pub proximo_cobro: Option<ProximoCobro>,
    pub total_pagado_anio: i64,
    pub cantidad_boletas_pagadas_anio: i64,
    pub metodo_principal: Option<MetodoPago>,
    pub total_boletas: usize,
    pub boletas: Vec<Boleta>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResumenSuscripcion {
    pub actual: SuscripcionActual,
    pub planes: Vec<PlanCatalogo>,
    pub plan_siguiente: Option<PlanCatalogo>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PerfilCliente {
    pub nombre: String,
    pub nombre_corto: String,
    pub correo: String,
    pub telefono: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PreferenciasAvisos {
    pub aviso_pedidos: bool,
    pub aviso_facturacion: bool,
    pub aviso_ofertas: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Direccion {
    pub id: i64,
    pub etiqueta: String,
    pub calle: String,
    pub numero: String,
    pub depto: Option<String>,
    pub comuna: String,
    pub region: String,
    pub principal: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CuentaCliente {
    pub perfil: PerfilCliente,
    pub preferencias: PreferenciasAvisos,
    pub direcciones: Vec<Direccion>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EntradaPerfil {
    pub nombre: String,
    pub nombre_corto: String,
    pub correo: String,
    pub telefono: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EntradaDireccion {
    pub etiqueta: String,
    pub calle: String,
    pub numero: String,
    pub depto: Option<String>,
    pub comuna: String,
    pub region: String,
    pub principal: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct EntradaMetodoPago {
    pub marca: String,
    pub ultimos4: String,
    pub vence_mes: i16,
    pub vence_anio: i16,
    pub principal: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
