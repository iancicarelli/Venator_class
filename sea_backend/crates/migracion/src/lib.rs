//! Esquema propio de Venator (PostgreSQL 16) y datos semilla ficticios.
//!
//! - `Migrator`: migraciones SeaORM. El esquema está escrito en SQL (`sql/esquema.sql`) porque
//!   es solo Postgres y así se leen de una vez las restricciones (`CHECK`, índices parciales).
//! - [`preparar`]: lo que corre el servidor al arrancar (migrar + sembrar si la BD está vacía).
//! - [`reiniciar`]: vuelve la BD a la semilla. Lo usa el reset diario (PROYECTO.md, P4) y la CLI.

pub use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::DatabaseConnection;

mod m20261203_000001_esquema;
mod semilla;

pub use semilla::{hay_plantillas, reiniciar, sembrar};

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![Box::new(m20261203_000001_esquema::Migration)]
    }
}

/// Aplica las migraciones pendientes y, si no hay clientes plantilla, carga la semilla.
pub async fn preparar(bd: &DatabaseConnection) -> Result<(), DbErr> {
    Migrator::up(bd, None).await?;
    if !hay_plantillas(bd).await? {
        tracing::info!("BD sin clientes plantilla: cargando la semilla");
        sembrar(bd).await?;
    }
    Ok(())
}
