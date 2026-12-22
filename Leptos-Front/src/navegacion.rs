//! El mapa del portal. La barra lateral y la miga de la barra superior se arman con estos mismos
//! datos: agregar una sección es agregar una línea acá (y su
//! ruta en `app.rs`).

use crate::componentes::icono::Glifo;

pub struct Seccion {
    pub titulo: &'static str,
    pub ruta: &'static str,
    pub glifo: Glifo,
}

pub struct Grupo {
    pub titulo: &'static str,
    pub secciones: &'static [Seccion],
}

pub const RUTA_INICIO: &str = "/portal";

pub static GRUPOS: &[Grupo] = &[
    Grupo {
        titulo: "Mi compra",
        secciones: &[
            Seccion {
                titulo: "Inicio",
                ruta: RUTA_INICIO,
                glifo: Glifo::Inicio,
            },
            Seccion {
                titulo: "Pedidos",
                ruta: "/portal/pedidos",
                glifo: Glifo::Caja,
            },
            Seccion {
                titulo: "Suscripción",
                ruta: "/portal/suscripcion",
                glifo: Glifo::Estrella,
            },
            Seccion {
                titulo: "Facturación",
                ruta: "/portal/facturacion",
                glifo: Glifo::Boleta,
            },
        ],
    },
    Grupo {
        titulo: "Cuenta",
        secciones: &[Seccion {
            titulo: "Mi cuenta",
            ruta: "/portal/cuenta",
            glifo: Glifo::Usuario,
        }],
    },
];

/// Grupo y sección de una ruta, para la miga de la barra superior. Gana la ruta más larga que
/// coincida, así `/portal/pedidos/123` cae en Pedidos y no en Inicio.
pub fn ubicar(ruta: &str) -> Option<(&'static Grupo, &'static Seccion)> {
    GRUPOS
        .iter()
        .flat_map(|grupo| grupo.secciones.iter().map(move |seccion| (grupo, seccion)))
        .filter(|(_, seccion)| {
            ruta == seccion.ruta || ruta.starts_with(&format!("{}/", seccion.ruta))
        })
        .max_by_key(|(_, seccion)| seccion.ruta.len())
}
