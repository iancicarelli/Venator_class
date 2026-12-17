//! Errores del dominio `clientes`.

use sea_orm::DbErr;

#[derive(Debug, thiserror::Error)]
pub enum ErrorCliente {
    #[error("cliente no encontrado")]
    NoEncontrado,
    #[error("dirección no encontrada")]
    DireccionNoEncontrada,
    #[error("{0}")]
    Validacion(String),
    #[error("error de base de datos: {0}")]
    Bd(#[from] DbErr),
}
