//! Binario que compone el monolito. NO contiene lógica de negocio.
//!
//! 1. Lee la configuración del entorno (`.env` en desarrollo).
//! 2. Inicia los logs (`RUST_LOG`, `LOG_FORMATO`).
//! 3. Conecta a PostgreSQL, aplica migraciones y carga la semilla si la BD está vacía.
//! 4. Compone el router: `/api/*` → `portal_api`; el resto → estáticos del build de Trunk, con
//!    fallback a `index.html` (el front es CSR con rutas propias).
//! 5. Sirve con apagado ordenado (Ctrl+C / SIGTERM).

mod config;

use std::{path::Path, time::Duration};

use anyhow::Context;
use axum::Router;
use sea_orm::{ConnectOptions, Database, DatabaseConnection};
use tokio::net::TcpListener;
use tower_http::{
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};
use tracing_subscriber::EnvFilter;

use config::Config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    let config = Config::desde_entorno()?;
    iniciar_logs(config.log_json);

    let bd = conectar(&config).await?;
    migracion::preparar(&bd)
        .await
        .context("no se pudo migrar o sembrar la BD")?;

    let app = componer(bd.clone(), &config.dir_estaticos);

    let escucha = TcpListener::bind(config.direccion)
        .await
        .with_context(|| format!("no se pudo escuchar en {}", config.direccion))?;
    tracing::info!(direccion = %config.direccion, "Venator escuchando");

    axum::serve(escucha, app)
        .with_graceful_shutdown(senal_de_apagado())
        .await?;

    bd.close().await.context("al cerrar la BD")?;
    tracing::info!("apagado ordenado");
    Ok(())
}

fn iniciar_logs(json: bool) {
    let filtro = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let logs = tracing_subscriber::fmt().with_env_filter(filtro);
    if json {
        logs.json().init();
    } else {
        logs.init();
    }
}

async fn conectar(config: &Config) -> anyhow::Result<DatabaseConnection> {
    let mut opciones = ConnectOptions::new(&config.url_bd);
    opciones
        .max_connections(config.max_conexiones_bd)
        .min_connections(1)
        .connect_timeout(Duration::from_secs(5))
        .acquire_timeout(Duration::from_secs(5))
        .sqlx_logging(false);
    Database::connect(opciones)
        .await
        .context("no se pudo conectar a la BD (revisa DATABASE_URL y que Postgres esté arriba)")
}

fn componer(bd: DatabaseConnection, dir_estaticos: &Path) -> Router {
    let index = dir_estaticos.join("index.html");
    if !index.is_file() {
        tracing::warn!(
            dir = %dir_estaticos.display(),
            "no hay build del front (falta index.html): corre `trunk build` en Leptos-Front"
        );
    }
    let estaticos = ServeDir::new(dir_estaticos).fallback(ServeFile::new(index));

    Router::new()
        .nest("/api", portal_api::router(portal_api::EstadoApp::new(bd)))
        .fallback_service(estaticos)
        .layer(TraceLayer::new_for_http())
}

async fn senal_de_apagado() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("no se pudo escuchar Ctrl+C");
    };
    #[cfg(unix)]
    let sigterm = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("no se pudo escuchar SIGTERM")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let sigterm = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = sigterm => {},
    }
    tracing::info!("señal de apagado recibida");
}
