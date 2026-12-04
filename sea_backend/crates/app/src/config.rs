//! Configuración leída del entorno (`.env` en desarrollo, variables del contenedor en producción).
//! Si falta o no sirve una variable, el error dice CUÁL, nunca su valor.

use std::{net::SocketAddr, path::PathBuf, str::FromStr};

use anyhow::{Context, anyhow};

pub struct Config {
    pub url_bd: String,
    pub max_conexiones_bd: u32,
    pub direccion: SocketAddr,
    pub dir_estaticos: PathBuf,
    pub log_json: bool,
}

impl Config {
    pub fn desde_entorno() -> anyhow::Result<Self> {
        Ok(Self {
            url_bd: requerida("DATABASE_URL")?,
            max_conexiones_bd: opcional("DB_MAX_CONEXIONES", 5)?,
            direccion: interpretar("DIRECCION", &requerida("DIRECCION")?)?,
            dir_estaticos: PathBuf::from(requerida("DIR_ESTATICOS")?),
            log_json: match std::env::var("LOG_FORMATO").as_deref() {
                Ok("json") => true,
                Ok("texto") | Err(_) => false,
                Ok(_) => return Err(anyhow!("LOG_FORMATO debe ser `texto` o `json`")),
            },
        })
    }
}

fn requerida(nombre: &str) -> anyhow::Result<String> {
    std::env::var(nombre)
        .ok()
        .filter(|v| !v.trim().is_empty())
        .with_context(|| format!("falta la variable de entorno {nombre}"))
}

fn opcional<T: FromStr>(nombre: &str, por_defecto: T) -> anyhow::Result<T> {
    match std::env::var(nombre) {
        Ok(valor) => interpretar(nombre, &valor),
        Err(_) => Ok(por_defecto),
    }
}

fn interpretar<T: FromStr>(nombre: &str, valor: &str) -> anyhow::Result<T> {
    valor
        .trim()
        .parse()
        .map_err(|_| anyhow!("la variable de entorno {nombre} no tiene un valor válido"))
}
