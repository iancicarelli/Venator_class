//! Utilidades de formateo para moneda chilena (CLP), fechas en español, tiempo relativo,
//! conversión de timestamps UTC a hora local del navegador y estados de negocio.

use js_sys::Date;
use wasm_bindgen::JsValue;

use crate::componentes::ui::Tono;

const MESES_CORTOS: [&str; 12] = [
    "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
];

/// Formatea un monto entero en pesos chilenos: `583471` → `"$583.471"`.
pub fn clp(monto: i64) -> String {
    let negativo = monto < 0;
    let digitos = monto.unsigned_abs().to_string();
    let mut agrupado = String::with_capacity(digitos.len() + digitos.len() / 3);
    for (i, c) in digitos.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            agrupado.push('.');
        }
        agrupado.push(c);
    }
    let numero: String = agrupado.chars().rev().collect();
    if negativo {
        format!("-${numero}")
    } else {
        format!("${numero}")
    }
}

/// Extrae `(anio, mes, dia)` desde `"YYYY-MM-DD"` o un timestamp ISO `"YYYY-MM-DDTHH:MM..."`.
fn parsear_fecha_iso(iso: &str) -> Option<(u32, usize, u32)> {
    let fecha = iso.get(..10)?;
    let mut partes = fecha.split('-');
    let anio: u32 = partes.next()?.parse().ok()?;
    let mes: usize = partes.next()?.parse().ok()?;
    let dia: u32 = partes.next()?.parse().ok()?;
    if (1..=12).contains(&mes) && (1..=31).contains(&dia) {
        Some((anio, mes, dia))
    } else {
        None
    }
}

/// Convierte una fecha civil `(anio, mes, dia)` a días desde época Unix (algoritmo de Hinnant).
fn dias_desde_epoca(anio: i64, mes: i64, dia: i64) -> i64 {
    let y = anio - i64::from(mes <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (mes + if mes > 2 { -3 } else { 9 }) + 2) / 5 + dia - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Diferencia en días calendario entre una fecha ISO `"YYYY-MM-DD"` y el día actual local.
pub fn dias_hasta(iso: &str) -> Option<i64> {
    let (anio, mes, dia) = parsear_fecha_iso(iso)?;
    let hoy = Date::new_0();
    let hoy_dias = dias_desde_epoca(
        i64::from(hoy.get_full_year()),
        i64::from(hoy.get_month()) + 1,
        i64::from(hoy.get_date()),
    );
    let obj_dias = dias_desde_epoca(i64::from(anio), mes as i64, i64::from(dia));
    Some(obj_dias - hoy_dias)
}

/// Texto relativo para un cobro programado: `"Se cobra hoy"`, `"Se cobra mañana"`,
/// `"Se cobra en 9 días"` o `"Venció hace 2 días"`.
pub fn cobro_relativo(iso: &str) -> String {
    match dias_hasta(iso) {
        Some(0) => "Se cobra hoy".to_string(),
        Some(1) => "Se cobra mañana".to_string(),
        Some(d) if d > 1 => format!("Se cobra en {d} días"),
        Some(-1) => "Venció ayer".to_string(),
        Some(d) => format!("Venció hace {} días", -d),
        None => format!("Se cobra el {}", fecha_dia_mes(iso)),
    }
}

/// `"2026-12-12"` → `"12 dic 2026"`. Si recibe timestamp con `T`, convierte a fecha local.
pub fn fecha_corta(iso: &str) -> String {
    if iso.contains('T') {
        let fecha = Date::new(&JsValue::from_str(iso));
        if !fecha.get_time().is_nan() {
            let mes = usize::try_from(fecha.get_month()).unwrap_or(0).min(11);
            return format!(
                "{} {} {}",
                fecha.get_date(),
                MESES_CORTOS[mes],
                fecha.get_full_year()
            );
        }
    }
    match parsear_fecha_iso(iso) {
        Some((anio, mes, dia)) => format!("{dia} {} {anio}", MESES_CORTOS[mes - 1]),
        None => iso.to_string(),
    }
}

/// `"2026-12-12"` → `"12 dic"`.
pub fn fecha_dia_mes(iso: &str) -> String {
    match parsear_fecha_iso(iso) {
        Some((_, mes, dia)) => format!("{dia} {}", MESES_CORTOS[mes - 1]),
        None => iso.to_string(),
    }
}

/// Convierte un timestamp ISO UTC (`"2026-11-22T13:14:00Z"`) a la hora local del navegador:
/// `"22 nov · 10:14"` en hora de Chile.
pub fn fecha_hora_corta(iso: &str) -> String {
    let fecha = Date::new(&JsValue::from_str(iso));
    if !fecha.get_time().is_nan() {
        let mes = usize::try_from(fecha.get_month()).unwrap_or(0).min(11);
        return format!(
            "{} {} · {:02}:{:02}",
            fecha.get_date(),
            MESES_CORTOS[mes],
            fecha.get_hours(),
            fecha.get_minutes()
        );
    }
    let dia_mes = fecha_dia_mes(iso);
    if let Some(hora) = iso.get(11..16) {
        format!("{dia_mes} · {hora}")
    } else {
        dia_mes
    }
}

/// `"Martina Fuentes"` → `"MF"`.
pub fn iniciales(nombre: &str) -> String {
    let texto: String = nombre
        .split_whitespace()
        .take(2)
        .filter_map(|palabra| palabra.chars().next())
        .flat_map(char::to_uppercase)
        .collect();
    if texto.is_empty() {
        "VN".to_string()
    } else {
        texto
    }
}

/// `"visa"`, `"4242"` → `"Visa •••• 4242"`.
pub fn marca_tarjeta(marca: &str, ultimos4: &str) -> String {
    let etiqueta = match marca {
        "visa" => "Visa",
        "mastercard" => "Mastercard",
        "amex" => "Amex",
        otra => otra,
    };
    format!("{etiqueta} •••• {ultimos4}")
}

/// Etiqueta legible y tono de estado para un pedido.
pub fn estado_pedido(estado: &str) -> (&'static str, Tono) {
    match estado {
        "confirmado" => ("Confirmado", Tono::Aviso),
        "preparado" => ("Preparado", Tono::Aviso),
        "en_camino" => ("En camino", Tono::Aviso),
        "entregado" => ("Entregado", Tono::Ok),
        "devuelto" => ("Devuelto", Tono::Neutro),
        "cancelado" => ("Cancelado", Tono::Error),
        _ => ("En proceso", Tono::Neutro),
    }
}

/// Etiqueta legible para un paso del seguimiento.
pub fn titulo_paso_pedido(paso: &str) -> &'static str {
    match paso {
        "confirmado" => "Confirmado",
        "preparado" => "Preparado",
        "en_camino" => "En camino",
        "entregado" => "Entregado",
        "devuelto" => "Devuelto",
        "cancelado" => "Cancelado",
        _ => "Actualización",
    }
}

/// Etiqueta legible y tono de estado para una boleta (usa tiempo relativo en cobros pendientes).
pub fn estado_boleta(estado: &str, fecha: &str) -> (String, Tono) {
    match estado {
        "pagada" => ("Pagada".to_string(), Tono::Ok),
        "pendiente" => (cobro_relativo(fecha), Tono::Aviso),
        "rechazada" => ("Cobro rechazado".to_string(), Tono::Error),
        otra => (otra.to_string(), Tono::Neutro),
    }
}
