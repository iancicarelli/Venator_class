//! IP real del cliente. Único lugar que decide si creerle a `X-Forwarded-For`.
//!
//! La cabecera la puede inventar cualquiera, así que solo vale si la conexión viene de una red de
//! confianza (`REDES_PROXY`: la del proxy inverso). Si no, cuenta la IP de la conexión.

use std::{
    net::{IpAddr, Ipv6Addr},
    str::FromStr,
};

use axum::http::HeaderMap;
use ipnet::IpNet;

/// Redes desde las que se acepta `X-Forwarded-For`. Se lee como lista CIDR separada por comas;
/// vacía significa que no hay proxy.
#[derive(Clone, Debug, Default)]
pub struct RedesProxy(Vec<IpNet>);

impl FromStr for RedesProxy {
    type Err = ipnet::AddrParseError;

    fn from_str(texto: &str) -> Result<Self, Self::Err> {
        texto
            .split(',')
            .map(str::trim)
            .filter(|red| !red.is_empty())
            .map(str::parse)
            .collect::<Result<_, _>>()
            .map(Self)
    }
}

impl RedesProxy {
    fn confia(&self, ip: IpAddr) -> bool {
        self.0.iter().any(|red| red.contains(&ip))
    }

    /// Recorre `X-Forwarded-For` de derecha a izquierda (lo último lo agregó el proxy más cercano)
    /// y devuelve la primera IP que no sea de un proxy propio.
    pub(crate) fn resolver(&self, conexion: IpAddr, cabeceras: &HeaderMap) -> IpAddr {
        let conexion = conexion.to_canonical();
        if !self.confia(conexion) {
            return conexion;
        }
        let saltos = cabeceras
            .get_all("x-forwarded-for")
            .iter()
            .rev()
            .flat_map(|valor| valor.to_str().unwrap_or_default().rsplit(','));
        for salto in saltos {
            let Ok(ip) = salto.trim().parse::<IpAddr>() else {
                return conexion;
            };
            let ip = ip.to_canonical();
            if !self.confia(ip) {
                return ip;
            }
        }
        conexion
    }
}

/// Clave para limitar: en IPv6 un solo cliente suele tener una red /64 entera, así que se agrupa.
pub(crate) fn clave_limite(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V4(_) => ip,
        IpAddr::V6(v6) => IpAddr::V6(Ipv6Addr::from_bits(v6.to_bits() & !u128::from(u64::MAX))),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn resolver(conexion: &str, reenviada: &[&str]) -> String {
        let redes: RedesProxy = "10.9.0.0/24, fd00::/8".parse().unwrap();
        let mut cabeceras = HeaderMap::new();
        for valor in reenviada {
            cabeceras.append("x-forwarded-for", valor.parse().unwrap());
        }
        redes
            .resolver(conexion.parse().unwrap(), &cabeceras)
            .to_string()
    }

    #[test]
    fn solo_cree_la_cabecera_si_viene_del_proxy() {
        assert_eq!(resolver("10.9.0.2", &["203.0.113.7"]), "203.0.113.7");
        assert_eq!(resolver("::ffff:10.9.0.2", &["203.0.113.7"]), "203.0.113.7");
        assert_eq!(resolver("198.51.100.4", &["203.0.113.7"]), "198.51.100.4");
        assert_eq!(resolver("10.9.0.2", &[]), "10.9.0.2");
    }

    #[test]
    fn ignora_lo_que_el_cliente_antepone() {
        assert_eq!(
            resolver("10.9.0.2", &["1.1.1.1, 203.0.113.7"]),
            "203.0.113.7"
        );
        assert_eq!(
            resolver("10.9.0.2", &["1.1.1.1", "203.0.113.7"]),
            "203.0.113.7"
        );
        assert_eq!(
            resolver("10.9.0.2", &["203.0.113.7, 10.9.0.3"]),
            "203.0.113.7"
        );
        assert_eq!(resolver("10.9.0.2", &["203.0.113.7, basura"]), "10.9.0.2");
    }

    #[test]
    fn redes_invalidas_o_vacias() {
        assert!("".parse::<RedesProxy>().unwrap().0.is_empty());
        assert!("10.9.0.0/99".parse::<RedesProxy>().is_err());
    }

    #[test]
    fn agrupa_ipv6_por_red_64() {
        let clave = |ip: &str| clave_limite(ip.parse().unwrap());
        assert_eq!(clave("2001:db8:1:2::1"), clave("2001:db8:1:2:ffff::9"));
        assert_ne!(clave("2001:db8:1:2::1"), clave("2001:db8:1:3::1"));
        assert_ne!(clave("203.0.113.7"), clave("203.0.113.8"));
    }
}
