//! CLI de la BD de Venator. Lee `DATABASE_URL` del entorno (o de `.env`).
//!
//! ```text
//! cargo run -p migracion -- subir       # migraciones pendientes + semilla si está vacía
//! cargo run -p migracion -- reiniciar   # borra todos los datos y vuelve a la semilla
//! cargo run -p migracion -- estado      # lista las migraciones y si están aplicadas
//! ```

use anyhow::{Context, bail};
use migracion::{Migrator, MigratorTrait};
use sea_orm_migration::sea_orm::{ConnectOptions, Database};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    // `Migrator::status` informa por `tracing`.
    tracing_subscriber::fmt()
        .with_target(false)
        .without_time()
        .init();
    let orden = std::env::args().nth(1).unwrap_or_default();
    let url = std::env::var("DATABASE_URL").context("falta la variable de entorno DATABASE_URL")?;
    let mut opciones = ConnectOptions::new(url);
    opciones.sqlx_logging(false);
    let bd = Database::connect(opciones)
        .await
        .context("no se pudo conectar a la BD")?;

    match orden.as_str() {
        "subir" => {
            migracion::preparar(&bd).await?;
            println!("BD al día.");
        }
        "reiniciar" => {
            Migrator::up(&bd, None).await?;
            migracion::reiniciar(&bd).await?;
            println!("BD reiniciada a la semilla.");
        }
        "estado" => Migrator::status(&bd).await?,
        _ => bail!("uso: migracion <subir|reiniciar|estado>"),
    }
    Ok(())
}
