//! Errores del dominio `cuentas`.

use sea_orm::DbErr;

#[derive(Debug, thiserror::Error)]
pub enum ErrorCuenta {
    #[error("la plantilla de demostración no existe")]
    PlantillaNoEncontrada,
    #[error("no hay una sesión de demo activa")]
    SinSesion,
    #[error("hay demasiadas sesiones activas, intenta en un momento")]
    Saturado,
    #[error("error de base de datos: {0}")]
    Bd(#[from] DbErr),
}
