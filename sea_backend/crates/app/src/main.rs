//! Binario que compone el monolito. NO contiene lógica de negocio.
//!
//! Qué debe hacer `main`:
//! 1. Cargar `.env` y `config::Config::desde_entorno()`.
//! 2. Iniciar `tracing_subscriber` con `RUST_LOG`.
//! 3. Abrir la conexión a la BD (motor por definir) y correr migraciones/semilla si corresponde.
//! 4. Componer el router:
//!    - `/api/portal/*` → `portal_api`
//!    - resto           → `tower_http::services::ServeDir` sobre `DIR_ESTATICOS` (build de Trunk)
//!                        con fallback a `index.html` (el front es CSR con rutas propias).
//! 5. `axum::serve` con apagado ordenado (Ctrl+C / SIGTERM).

mod config;

fn main() {
    // Reemplazar por `#[tokio::main] async fn main() -> anyhow::Result<()>` al implementar.
    println!("sea_backend: esqueleto, ver comentarios en crates/app/src/main.rs");
}
