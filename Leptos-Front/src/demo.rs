//! Datos de ejemplo. Todo lo que la interfaz muestra y que después vendrá de la API vive acá,
//! para que sea evidente qué es falso y haya un solo lugar que reemplazar.
//!
//! Venator es una multitienda ficticia; la clienta, sus pedidos y sus boletas también.

use crate::componentes::ui::Tono;

pub const NOMBRE: &str = "Martina Fuentes";
pub const NOMBRE_CORTO: &str = "Martina";
pub const INICIALES: &str = "MF";

// Suscripción
pub const PLAN: &str = "Premium";
pub const PLAN_PRECIO: &str = "$4.990";
pub const PLAN_RENUEVA: &str = "12 dic 2026";
pub const PLAN_BENEFICIOS: &[&str] = &[
    "Despacho gratis sobre $19.990",
    "5 % de descuento en tecnología",
    "Devoluciones extendidas a 60 días",
];
pub const AHORRO_ANUAL: &str = "$86.400";
pub const MEDIO_DE_PAGO: &str = "Visa •••• 4242";

// Plan superior que se le ofrece (banner de Inicio)
pub const PLAN_SIGUIENTE: &str = "Ultra";
pub const PLAN_SIGUIENTE_PRECIO: &str = "$8.990";
pub const PLAN_SIGUIENTE_GANCHO: &str = "10 % en todo y despacho en 24 horas";

// Compras del año
pub const COMPRADO_ANUAL: &str = "$1.284.640";
pub const PEDIDOS_ANUALES: &str = "23 pedidos";

pub struct PasoEnvio {
    pub titulo: &'static str,
    pub fecha: &'static str,
    pub hecho: bool,
}

pub struct Pedido {
    pub numero: &'static str,
    pub fecha: &'static str,
    pub resumen: &'static str,
    pub total: &'static str,
    pub estado: &'static str,
    pub tono: Tono,
}

pub const EN_CAMINO_NUMERO: &str = "VN-2611-4821";
pub const EN_CAMINO_LLEGA: &str = "jueves 28 nov";
pub const EN_CAMINO_TOTAL: &str = "$612.970";
pub const EN_CAMINO_PRODUCTOS: &[&str] = &["Smart TV 55\" 4K", "Barra de sonido 2.1", "Soporte de pared"];
pub const EN_CAMINO_PASOS: &[PasoEnvio] = &[
    PasoEnvio { titulo: "Confirmado", fecha: "22 nov · 10:14", hecho: true },
    PasoEnvio { titulo: "Preparado", fecha: "24 nov · 08:40", hecho: true },
    PasoEnvio { titulo: "En camino", fecha: "26 nov · 07:55", hecho: true },
    PasoEnvio { titulo: "Entregado", fecha: "Estimado 28 nov", hecho: false },
];

pub const PEDIDOS_RECIENTES: &[Pedido] = &[
    Pedido {
        numero: "VN-2610-3377",
        fecha: "18 oct 2026",
        resumen: "Zapatillas trail",
        total: "$59.990",
        estado: "Entregado",
        tono: Tono::Ok,
    },
    Pedido {
        numero: "VN-2609-1190",
        fecha: "02 sep 2026",
        resumen: "Juego de sábanas 2 plazas",
        total: "$34.990",
        estado: "Entregado",
        tono: Tono::Ok,
    },
    Pedido {
        numero: "VN-2608-0912",
        fecha: "11 ago 2026",
        resumen: "Freidora de aire 5 L",
        total: "$79.990",
        estado: "Devuelto",
        tono: Tono::Neutro,
    },
];

// Facturación
pub const POR_PAGAR: &str = "$4.990";
pub const POR_PAGAR_CUANDO: &str = "Se cobra el 12 dic";
pub const TOTAL_BOLETAS: usize = 26;

pub struct Boleta {
    pub concepto: &'static str,
    pub folio: &'static str,
    pub emision: &'static str,
    pub monto: &'static str,
    pub estado: &'static str,
    pub tono: Tono,
}

pub const BOLETAS: &[Boleta] = &[
    Boleta {
        concepto: "Pedido VN-2611-4821 · Smart TV y 2 más",
        folio: "184213",
        emision: "22 nov 2026",
        monto: "$612.970",
        estado: "Pagada",
        tono: Tono::Ok,
    },
    Boleta {
        concepto: "Suscripción Premium · diciembre",
        folio: "Por emitir",
        emision: "12 dic 2026",
        monto: "$4.990",
        estado: "Se cobra en 16 días",
        tono: Tono::Aviso,
    },
    Boleta {
        concepto: "Suscripción Premium · noviembre",
        folio: "183960",
        emision: "12 nov 2026",
        monto: "$4.990",
        estado: "Pagada",
        tono: Tono::Ok,
    },
    Boleta {
        concepto: "Pedido VN-2610-3377 · Zapatillas trail",
        folio: "181977",
        emision: "18 oct 2026",
        monto: "$59.990",
        estado: "Pagada",
        tono: Tono::Ok,
    },
    Boleta {
        concepto: "Suscripción Premium · agosto",
        folio: "177318",
        emision: "12 ago 2026",
        monto: "$4.990",
        estado: "Cobro rechazado",
        tono: Tono::Error,
    },
];
