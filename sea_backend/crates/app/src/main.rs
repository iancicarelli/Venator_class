//! Binario que compone el monolito. NO contiene lógica de negocio.
//!
//! 1. Lee la configuración del entorno (`.env` en desarrollo).
//! 2. Inicia los logs (`RUST_LOG`, `LOG_FORMATO`).
//! 3. Conecta a PostgreSQL, aplica migraciones y carga la semilla si la BD está vacía.
//! 4. Inicia dos tareas de fondo: la purga de sesiones demo expiradas cada 15 minutos y el
//!    reinicio diario de la BD a la semilla.
//! 5. Compone el router: `/api/*` → `portal_api`; el resto → estáticos del build de Trunk, con
//!    fallback a `index.html` (el front es CSR con rutas propias). Todo sale con cabeceras de
//!    seguridad.
//! 6. Sirve con apagado ordenado (Ctrl+C / SIGTERM).

mod cabeceras;
mod config;
mod reinicio;

use std::{net::SocketAddr, path::Path, time::Duration};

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

const INTERVALO_PURGA_SESIONES: Duration = Duration::from_secs(15 * 60);

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    let config = Config::desde_entorno()?;
    iniciar_logs(config.log_json);

    let bd = conectar(&config).await?;
    migracion::preparar(&bd)
        .await
        .context("no se pudo migrar o sembrar la BD")?;

    let tarea_purga = iniciar_purga_sesiones(bd.clone());
    let tarea_reinicio = reinicio::iniciar(bd.clone(), config.hora_reinicio);
    let estado = portal_api::EstadoApp::new(
        bd.clone(),
        portal_api::ConfigSesion {
            cookie_segura: config.cookie_segura,
            ttl_horas: config.sesion_ttl_horas,
            max_sesiones: config.max_sesiones_demo,
        },
        portal_api::ConfigProteccion {
            redes_proxy: config.redes_proxy,
            entradas_por_hora: config.limite_entradas_hora,
            solicitudes_por_minuto: config.limite_solicitudes_minuto,
            ..Default::default()
        },
    );
    let app = componer(estado, &config.dir_estaticos);

    let escucha = TcpListener::bind(config.direccion)
        .await
        .with_context(|| format!("no se pudo escuchar en {}", config.direccion))?;
    tracing::info!(direccion = %config.direccion, "Venator escuchando");

    axum::serve(
        escucha,
        // Con la IP de la conexión, que necesitan los límites por IP.
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(senal_de_apagado())
    .await?;

    tarea_purga.abort();
    tarea_reinicio.abort();
    bd.close().await.context("al cerrar la BD")?;
    tracing::info!("apagado ordenado");
    Ok(())
}

fn iniciar_purga_sesiones(bd: DatabaseConnection) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut intervalo = tokio::time::interval(INTERVALO_PURGA_SESIONES);
        intervalo.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            intervalo.tick().await;
            match cuentas::services::purgar_expiradas(&bd).await {
                Ok(0) => {}
                Ok(borradas) => {
                    tracing::info!(borradas, "sesiones demo expiradas purgadas");
                }
                Err(error) => {
                    tracing::warn!(%error, "falló la purga periódica de sesiones demo");
                }
            }
        }
    })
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

fn componer(estado: portal_api::EstadoApp, dir_estaticos: &Path) -> Router {
    let index = dir_estaticos.join("index.html");
    let html = std::fs::read_to_string(&index).unwrap_or_else(|error| {
        tracing::warn!(
            dir = %dir_estaticos.display(),
            %error,
            "no hay build del front (no se pudo leer index.html): corre `trunk build` en Leptos-Front"
        );
        String::new()
    });
    let estaticos = ServeDir::new(dir_estaticos).fallback(ServeFile::new(index));

    let app = Router::new()
        .nest("/api", portal_api::router(estado))
        .fallback_service(estaticos);
    cabeceras::aplicar(app, cabeceras::politica_contenido(&html)).layer(TraceLayer::new_for_http())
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
