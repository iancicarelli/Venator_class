//! Errores del dominio `suscripciones`.

use sea_orm::DbErr;

#[derive(Debug, thiserror::Error)]
pub enum ErrorSuscripcion {
    #[error("suscripción no encontrada")]
    NoEncontrada,
    #[error("{0}")]
    Validacion(String),
    #[error("error de base de datos: {0}")]
    Bd(#[from] DbErr),
}
