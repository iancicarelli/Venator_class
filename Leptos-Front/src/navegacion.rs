//! El mapa del portal. La barra superior, la barra inferior del celular y las páginas índice de
//! cada sección se arman con estos mismos datos: agregar una opción es agregar una línea acá (y
//! su ruta en `app.rs`).

use crate::componentes::icono::Glifo;

pub struct Enlace {
    pub titulo: &'static str,
    pub detalle: &'static str,
    pub ruta: &'static str,
    pub glifo: Glifo,
}

pub struct Seccion {
    pub titulo: &'static str,
    pub ruta: &'static str,
    pub glifo: Glifo,
    pub enlaces: &'static [Enlace],
}

pub const RUTA_RESUMEN: &str = "/portal";

pub static PLAN: Seccion = Seccion {
    titulo: "Plan",
    ruta: "/portal/plan",
    glifo: Glifo::Medidor,
    enlaces: &[
        Enlace {
            titulo: "Boletas y facturas",
            detalle: "Revisa y descarga tus documentos",
            ruta: "/portal/plan/boletas",
            glifo: Glifo::Boleta,
        },
        Enlace {
            titulo: "Servicios",
            detalle: "Lo que tienes contratado",
            ruta: "/portal/plan/servicios",
            glifo: Glifo::Capas,
        },
        Enlace {
            titulo: "Plan actual",
            detalle: "Velocidad, precio y condiciones",
            ruta: "/portal/plan/actual",
            glifo: Glifo::Medidor,
        },
        Enlace {
            titulo: "Consumo",
            detalle: "Cuánto has navegado cada mes",
            ruta: "/portal/plan/consumo",
            glifo: Glifo::Barras,
        },
    ],
};

pub static AUTOGESTION: Seccion = Seccion {
    titulo: "Autogestión",
    ruta: "/portal/autogestion",
    glifo: Glifo::Ajustes,
    enlaces: &[
        Enlace {
            titulo: "Mi WiFi",
            detalle: "Cambia el nombre y la clave de tu red",
            ruta: "/portal/autogestion/wifi",
            glifo: Glifo::Wifi,
        },
        Enlace {
            titulo: "Reiniciar router",
            detalle: "Soluciona problemas de conexión",
            ruta: "/portal/autogestion/router",
            glifo: Glifo::Router,
        },
        Enlace {
            titulo: "Mis datos",
            detalle: "Tu información de contacto",
            ruta: "/portal/autogestion/datos",
            glifo: Glifo::Usuario,
        },
        Enlace {
            titulo: "Clave del portal",
            detalle: "Cambia la clave con la que ingresas",
            ruta: "/portal/autogestion/clave",
            glifo: Glifo::Candado,
        },
    ],
};
