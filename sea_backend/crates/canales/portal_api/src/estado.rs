//! Estado compartido por todas las rutas.

use sea_orm::DatabaseConnection;

#[derive(Clone)]
pub struct EstadoApp {
    /// Pool de conexiones a PostgreSQL (barato de clonar).
    pub bd: DatabaseConnection,
}

impl EstadoApp {
    pub fn new(bd: DatabaseConnection) -> Self {
        Self { bd }
    }
}
