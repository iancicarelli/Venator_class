//! Tipos públicos (DTO) del dominio `clientes`.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PerfilCliente {
    pub nombre: String,
    pub nombre_corto: String,
    pub correo: String,
    pub telefono: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PreferenciasAvisos {
    pub aviso_pedidos: bool,
    pub aviso_facturacion: bool,
    pub aviso_ofertas: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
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

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CuentaCliente {
    pub perfil: PerfilCliente,
    pub preferencias: PreferenciasAvisos,
    pub direcciones: Vec<Direccion>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct EntradaPerfil {
    pub nombre: String,
    pub nombre_corto: String,
    pub correo: String,
    pub telefono: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct EntradaDireccion {
    pub etiqueta: String,
    pub calle: String,
    pub numero: String,
    pub depto: Option<String>,
    pub comuna: String,
    pub region: String,
    #[serde(default)]
    pub principal: bool,
}
