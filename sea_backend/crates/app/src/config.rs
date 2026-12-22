//! Configuración leída del entorno (`.env` en desarrollo, variables del contenedor en producción).
//! Si falta o no sirve una variable, el error dice CUÁL, nunca su valor.

use std::{net::SocketAddr, path::PathBuf, str::FromStr};

use anyhow::{Context, anyhow, ensure};
use chrono::{NaiveTime, TimeDelta};
use portal_api::RedesProxy;

/// 04:00, contado desde la medianoche.
const HORA_REINICIO: TimeDelta = TimeDelta::hours(4);

pub struct Config {
    pub url_bd: String,
    pub max_conexiones_bd: u32,
    pub direccion: SocketAddr,
    pub dir_estaticos: PathBuf,
    pub log_json: bool,
    pub cookie_segura: bool,
    pub sesion_ttl_horas: i64,
    pub max_sesiones_demo: i64,
    pub redes_proxy: RedesProxy,
    pub limite_entradas_hora: usize,
    pub limite_solicitudes_minuto: usize,
    /// Hora de Chile a la que la BD vuelve a la semilla.
    pub hora_reinicio: NaiveTime,
}

impl Config {
    pub fn desde_entorno() -> anyhow::Result<Self> {
        let sesion_ttl_horas = opcional("SESION_TTL_HORAS", 1_i64)?;
        ensure!(
            sesion_ttl_horas >= 1,
            "SESION_TTL_HORAS debe ser mayor o igual a 1"
        );
        let max_sesiones_demo = opcional("MAX_SESIONES_DEMO", 200_i64)?;
        ensure!(
            max_sesiones_demo >= 1,
            "MAX_SESIONES_DEMO debe ser mayor o igual a 1"
        );
        let limite_entradas_hora = opcional("LIMITE_ENTRADAS_HORA", 10_usize)?;
        let limite_solicitudes_minuto = opcional("LIMITE_SOLICITUDES_MINUTO", 240_usize)?;
        ensure!(
            limite_entradas_hora >= 1 && limite_solicitudes_minuto >= 1,
            "LIMITE_ENTRADAS_HORA y LIMITE_SOLICITUDES_MINUTO deben ser mayores o iguales a 1"
        );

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
            cookie_segura: opcional("COOKIE_SEGURA", false)?,
            sesion_ttl_horas,
            max_sesiones_demo,
            redes_proxy: opcional("REDES_PROXY", RedesProxy::default())?,
            limite_entradas_hora,
            limite_solicitudes_minuto,
            hora_reinicio: opcional("HORA_REINICIO_DIARIO", NaiveTime::MIN + HORA_REINICIO)?,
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
