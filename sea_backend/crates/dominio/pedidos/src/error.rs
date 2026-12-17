//! Errores del dominio `pedidos`.

use sea_orm::DbErr;

#[derive(Debug, thiserror::Error)]
pub enum ErrorPedido {
    #[error("pedido no encontrado")]
    NoEncontrado,
    #[error("estado de filtro no válido")]
    EstadoInvalido,
    #[error("error de base de datos: {0}")]
    Bd(#[from] DbErr),
}
