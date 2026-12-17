//! Estado compartido por todas las rutas.

use sea_orm::DatabaseConnection;

/// Parámetros de las sesiones demo leídos desde la configuración del binario.
#[derive(Clone, Copy, Debug)]
pub struct ConfigSesion {
    pub cookie_segura: bool,
    pub ttl_horas: i64,
    pub max_sesiones: i64,
}

impl Default for ConfigSesion {
    fn default() -> Self {
        Self {
            cookie_segura: false,
            ttl_horas: 24,
            max_sesiones: 200,
        }
    }
}

#[derive(Clone)]
pub struct EstadoApp {
    /// Pool de conexiones a PostgreSQL (barato de clonar).
    pub bd: DatabaseConnection,
    pub sesion: ConfigSesion,
}

impl EstadoApp {
    pub fn new(bd: DatabaseConnection, sesion: ConfigSesion) -> Self {
        Self { bd, sesion }
    }
}
