//! Datos de ejemplo. Todo lo que la interfaz muestra y que después vendrá de la API vive acá,
//! para que sea evidente qué es falso y haya un solo lugar que reemplazar.

pub const NOMBRE: &str = "María Fernanda Soto";
pub const NOMBRE_CORTO: &str = "María Fernanda";
pub const INICIALES: &str = "MS";
pub const RUT: &str = "12.345.678-5";
pub const NUMERO_CLIENTE: &str = "104582";
pub const EMAIL: &str = "m***@gmail.com";
pub const TELEFONO: &str = "+56 9 •••• 4821";
pub const DIRECCION: &str = "Los Aromos 245, Cabrero";
pub const ACTUALIZADO: &str = "16 nov 2026, 09:30";

pub const PLAN_NOMBRE: &str = "Fibra 500";
pub const PLAN_BAJADA: &str = "500 Mbps";
pub const PLAN_SUBIDA: &str = "250 Mbps";
pub const PLAN_PRECIO: &str = "$33.500";
pub const PLAN_DESDE: &str = "14 mar 2024";
pub const PLAN_INCLUYE: &[&str] = &[
    "Fibra óptica hasta el hogar",
    "Router WiFi en comodato",
    "Navegación sin límite de datos",
    "Soporte técnico local",
];

pub const PROXIMO_PAGO_MONTO: &str = "$53.300";
pub const PROXIMO_PAGO_VENCE: &str = "5 dic 2026";

pub const WIFI_RED: &str = "Hogar_Soto";
pub const ROUTER_MODELO: &str = "ZTE F670L";
pub const ROUTER_ENCENDIDO: &str = "12 días, 4 horas";

pub struct Boleta {
    pub periodo: &'static str,
    pub folio: &'static str,
    pub emision: &'static str,
    pub monto: &'static str,
    pub pagada: bool,
}

pub const BOLETAS: &[Boleta] = &[
    Boleta { periodo: "Noviembre 2026", folio: "184213", emision: "20 nov 2026", monto: "$53.300", pagada: false },
    Boleta { periodo: "Octubre 2026", folio: "181977", emision: "20 oct 2026", monto: "$53.300", pagada: true },
    Boleta { periodo: "Septiembre 2026", folio: "179640", emision: "21 sep 2026", monto: "$53.300", pagada: true },
    Boleta { periodo: "Agosto 2026", folio: "177318", emision: "20 ago 2026", monto: "$53.300", pagada: true },
    Boleta { periodo: "Julio 2026", folio: "175002", emision: "20 jul 2026", monto: "$33.500", pagada: true },
];

pub struct Servicio {
    pub nombre: &'static str,
    pub detalle: &'static str,
    pub precio: &'static str,
    pub desde: &'static str,
    pub es_tv: bool,
}

pub const SERVICIOS: &[Servicio] = &[
    Servicio {
        nombre: "Internet Fibra 500",
        detalle: "500 Mbps de bajada · 250 Mbps de subida",
        precio: "$33.500",
        desde: "14 mar 2024",
        es_tv: false,
    },
    Servicio {
        nombre: "Televisión",
        detalle: "Más de 110 canales",
        precio: "$19.800",
        desde: "2 jul 2026",
        es_tv: true,
    },
];

pub struct MesConsumo {
    pub mes: &'static str,
    pub gigas: u32,
}

pub const CONSUMO_BAJADA: &str = "412 GB";
pub const CONSUMO_SUBIDA: &str = "38 GB";
pub const CONSUMO_MESES: &[MesConsumo] = &[
    MesConsumo { mes: "Noviembre", gigas: 412 },
    MesConsumo { mes: "Octubre", gigas: 587 },
    MesConsumo { mes: "Septiembre", gigas: 498 },
    MesConsumo { mes: "Agosto", gigas: 630 },
    MesConsumo { mes: "Julio", gigas: 544 },
    MesConsumo { mes: "Junio", gigas: 471 },
];
