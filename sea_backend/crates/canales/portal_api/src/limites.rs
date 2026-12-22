//! Protección contra abuso: límites por IP (`429` con `Retry-After`) y tiempo máximo por solicitud.
//!
//! El límite es una ventana deslizante exacta en memoria: hay un solo proceso y perder la cuenta al
//! reiniciar no importa.

use std::{
    collections::{HashMap, VecDeque},
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::Mutex,
    time::{Duration, Instant},
};

use axum::{
    extract::{ConnectInfo, Request, State},
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::{
    ErrorApi, EstadoApp,
    ip_cliente::{RedesProxy, clave_limite},
};

/// Tope del cuerpo de una solicitud. El JSON más grande del portal es una dirección.
pub(crate) const MAX_CUERPO: usize = 16 * 1024;

/// IP distintas que se recuerdan por límite; acota la memoria ante un ataque distribuido.
const MAX_IPS: usize = 10_000;

/// Parámetros de protección leídos desde la configuración del binario.
#[derive(Clone, Debug)]
pub struct ConfigProteccion {
    pub redes_proxy: RedesProxy,
    /// Entradas a la demo por IP en una hora.
    pub entradas_por_hora: usize,
    /// Solicitudes a `/api/portal/*` por IP en un minuto.
    pub solicitudes_por_minuto: usize,
    pub tiempo_maximo: Duration,
}

impl Default for ConfigProteccion {
    fn default() -> Self {
        Self {
            redes_proxy: RedesProxy::default(),
            entradas_por_hora: 10,
            solicitudes_por_minuto: 240,
            tiempo_maximo: Duration::from_secs(10),
        }
    }
}

/// Estado de los límites, compartido por todas las solicitudes.
pub(crate) struct Proteccion {
    redes_proxy: RedesProxy,
    entradas: Limite,
    solicitudes: Limite,
    tiempo_maximo: Duration,
}

impl Proteccion {
    pub(crate) fn new(config: ConfigProteccion) -> Self {
        Self {
            redes_proxy: config.redes_proxy,
            entradas: Limite::new(config.entradas_por_hora, Duration::from_secs(3600)),
            solicitudes: Limite::new(config.solicitudes_por_minuto, Duration::from_secs(60)),
            tiempo_maximo: config.tiempo_maximo,
        }
    }

    fn clave(&self, req: &Request) -> IpAddr {
        // Sin `ConnectInfo` (no debería pasar) todas comparten clave: falla hacia limitar de más.
        let conexion = req
            .extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .map_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED), |c| c.0.ip());
        clave_limite(self.redes_proxy.resolver(conexion, req.headers()))
    }
}

/// Hasta `maximo` usos por clave en cualquier tramo de largo `ventana`.
struct Limite {
    maximo: usize,
    ventana: Duration,
    usos: Mutex<HashMap<IpAddr, VecDeque<Instant>>>,
}

impl Limite {
    fn new(maximo: usize, ventana: Duration) -> Self {
        Self {
            maximo,
            ventana,
            usos: Mutex::default(),
        }
    }

    /// Anota un uso. Si no queda cupo, devuelve cuánto falta para que se libere uno.
    fn usar(&self, clave: IpAddr, ahora: Instant) -> Result<(), Duration> {
        let mut usos = self.usos.lock().unwrap_or_else(|e| e.into_inner());
        let vencido = |uso: &Instant| ahora.saturating_duration_since(*uso) >= self.ventana;

        if usos.len() >= MAX_IPS && !usos.contains_key(&clave) {
            usos.retain(|_, fechas| fechas.back().is_some_and(|ultimo| !vencido(ultimo)));
            if usos.len() >= MAX_IPS {
                // Preferible olvidar la cuenta que crecer sin tope o rechazar a quien llega.
                tracing::warn!("demasiadas IP distintas: se reinicia la cuenta de un límite");
                usos.clear();
            }
        }

        let fechas = usos.entry(clave).or_default();
        while fechas.front().is_some_and(vencido) {
            fechas.pop_front();
        }
        if fechas.len() >= self.maximo {
            let espera = fechas.front().map_or(self.ventana, |primero| {
                self.ventana
                    .saturating_sub(ahora.saturating_duration_since(*primero))
            });
            return Err(espera);
        }
        fechas.push_back(ahora);
        Ok(())
    }

    /// Devuelve el último cupo usado por la clave.
    fn devolver(&self, clave: IpAddr) {
        let mut usos = self.usos.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(fechas) = usos.get_mut(&clave) {
            fechas.pop_back();
        }
    }
}

/// Segundos hacia arriba, para que esperar lo indicado siempre alcance.
fn segundos(espera: Duration) -> u64 {
    espera.as_millis().div_ceil(1000).max(1) as u64
}

/// Límite general de `/api/portal/*`.
pub(crate) async fn por_solicitud(
    State(estado): State<EstadoApp>,
    req: Request,
    next: Next,
) -> Response {
    let clave = estado.proteccion.clave(&req);
    if let Err(espera) = estado.proteccion.solicitudes.usar(clave, Instant::now()) {
        let espera_seg = segundos(espera);
        return ErrorApi::Limite {
            mensaje: format!(
                "Hiciste demasiadas solicitudes seguidas. Espera {espera_seg} s y vuelve a intentar."
            ),
            espera_seg,
        }
        .into_response();
    }
    next.run(req).await
}

/// Límite estricto de `POST /demo/entrar`: cada entrada clona un cliente completo en la BD. Una
/// entrada que no se concreta (demo llena, plantilla inexistente) no gasta cupo.
pub(crate) async fn por_entrada(
    State(estado): State<EstadoApp>,
    req: Request,
    next: Next,
) -> Response {
    let clave = estado.proteccion.clave(&req);
    if let Err(espera) = estado.proteccion.entradas.usar(clave, Instant::now()) {
        let espera_seg = segundos(espera);
        let minutos = espera_seg.div_ceil(60);
        let unidad = if minutos == 1 { "minuto" } else { "minutos" };
        return ErrorApi::Limite {
            mensaje: format!(
                "Ya se entró muchas veces a la demo desde tu conexión. Podrás volver a entrar en \
                 {minutos} {unidad}."
            ),
            espera_seg,
        }
        .into_response();
    }
    let resp = next.run(req).await;
    if !resp.status().is_success() {
        estado.proteccion.entradas.devolver(clave);
    }
    resp
}

/// Corta la solicitud que tarda demasiado, incluida la lectura del cuerpo. Al soltar el handler,
/// su transacción se deshace.
pub(crate) async fn con_tiempo_maximo(
    State(estado): State<EstadoApp>,
    req: Request,
    next: Next,
) -> Response {
    tokio::time::timeout(estado.proteccion.tiempo_maximo, next.run(req))
        .await
        .unwrap_or_else(|_| ErrorApi::TiempoAgotado.into_response())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const HORA: Duration = Duration::from_secs(3600);

    fn ip(n: u32) -> IpAddr {
        IpAddr::V4(Ipv4Addr::from_bits(n))
    }

    #[test]
    fn nunca_deja_pasar_mas_del_maximo_en_una_ventana() {
        let limite = Limite::new(10, HORA);
        let inicio = Instant::now();
        // Un intento por minuto durante tres horas.
        let aceptados: Vec<u64> = (0..180)
            .filter(|m| {
                limite
                    .usar(ip(1), inicio + Duration::from_secs(m * 60))
                    .is_ok()
            })
            .collect();
        assert_eq!(aceptados.len(), 30);
        for tramo in aceptados.windows(11) {
            assert!(tramo[10] - tramo[0] >= 60, "11 usos en menos de una hora");
        }
    }

    #[test]
    fn informa_la_espera_y_separa_por_ip() {
        let limite = Limite::new(1, HORA);
        let inicio = Instant::now();
        assert!(limite.usar(ip(1), inicio).is_ok());
        let espera = limite
            .usar(ip(1), inicio + Duration::from_secs(600))
            .unwrap_err();
        assert_eq!(espera, Duration::from_secs(3000));
        assert!(limite.usar(ip(2), inicio).is_ok());
        assert!(limite.usar(ip(1), inicio + HORA).is_ok());
    }

    #[test]
    fn devolver_libera_el_cupo() {
        let limite = Limite::new(1, HORA);
        let ahora = Instant::now();
        assert!(limite.usar(ip(1), ahora).is_ok());
        limite.devolver(ip(1));
        assert!(limite.usar(ip(1), ahora).is_ok());
        assert!(limite.usar(ip(1), ahora).is_err());
    }

    #[test]
    fn la_memoria_no_crece_sin_tope() {
        let limite = Limite::new(1, HORA);
        let ahora = Instant::now();
        for n in 0..(MAX_IPS as u32 * 2 + 5) {
            assert!(limite.usar(ip(n), ahora).is_ok());
        }
        assert!(limite.usos.lock().unwrap().len() <= MAX_IPS);
    }

    #[test]
    fn segundos_redondea_hacia_arriba() {
        assert_eq!(segundos(Duration::from_millis(1)), 1);
        assert_eq!(segundos(Duration::from_millis(1001)), 2);
        assert_eq!(segundos(Duration::ZERO), 1);
    }
}
