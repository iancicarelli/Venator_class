//! Errores del dominio `pagos`.

use sea_orm::DbErr;

#[derive(Debug, thiserror::Error)]
pub enum ErrorPago {
    #[error("boleta no encontrada")]
    BoletaNoEncontrada,
    #[error("medio de pago no encontrado")]
    MetodoNoEncontrado,
    #[error("filtro de boletas no válido")]
    FiltroInvalido,
    #[error("{0}")]
    Validacion(String),
    #[error("error de base de datos: {0}")]
    Bd(#[from] DbErr),
}
