//! Generador PDF 1.4 minimalista en Rust puro (sin dependencias externas ni del SO) para emitir
//! comprobantes de boleta de demostración con tipografía estándar `Helvetica` en `WinAnsiEncoding`.

use std::fmt::Write as _;

use chrono::Datelike;
use pagos::tipos::BoletaPdfDatos;

const MESES: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];

fn clp(monto: i64) -> String {
    let digitos = monto.unsigned_abs().to_string();
    let mut agrupado = String::with_capacity(digitos.len() + digitos.len() / 3);
    for (i, c) in digitos.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            agrupado.push('.');
        }
        agrupado.push(c);
    }
    let numero: String = agrupado.chars().rev().collect();
    if monto < 0 {
        format!("-${numero}")
    } else {
        format!("${numero}")
    }
}

fn fecha_larga(d: chrono::NaiveDate) -> String {
    let idx = usize::try_from(d.month().saturating_sub(1))
        .unwrap_or(0)
        .min(11);
    format!("{} de {} de {}", d.day(), MESES[idx], d.year())
}

/// Codifica una cadena UTF-8 a un literal de texto PDF en `WinAnsiEncoding` (escapando tildes,
/// `ñ`, `—`, `·`, paréntesis y barras invertidas para que el stream sea ASCII puro).
fn pdf_texto(entrada: &str) -> String {
    let mut out = String::with_capacity(entrada.len() + 8);
    out.push('(');
    for ch in entrada.chars() {
        let byte: u8 = match ch {
            '\u{2014}' => 0x97, // —
            '\u{2013}' => 0x96, // –
            '\u{2022}' => 0x95, // •
            '\u{20AC}' => 0x80, // €
            c if (c as u32) <= 0xFF => c as u8,
            _ => b'?',
        };
        match byte {
            b'(' => out.push_str("\\("),
            b')' => out.push_str("\\)"),
            b'\\' => out.push_str("\\\\"),
            0x20..=0x7E => out.push(byte as char),
            b => {
                let _ = write!(&mut out, "\\{:03o}", b);
            }
        }
    }
    out.push(')');
    out
}

/// Parte un texto largo en líneas de a lo sumo `max_chars` caracteres sin cortar palabras.
fn envolver(texto: &str, max_chars: usize) -> Vec<String> {
    let mut lineas = Vec::new();
    let mut actual = String::new();
    for palabra in texto.split_whitespace() {
        let suma = if actual.is_empty() {
            palabra.chars().count()
        } else {
            actual.chars().count() + 1 + palabra.chars().count()
        };
        if !actual.is_empty() && suma > max_chars {
            lineas.push(actual);
            actual = palabra.to_string();
        } else {
            if !actual.is_empty() {
                actual.push(' ');
            }
            actual.push_str(palabra);
        }
    }
    if !actual.is_empty() {
        lineas.push(actual);
    }
    lineas
}

fn escribir_texto(buf: &mut String, fuente: &str, tam: u16, x: u16, y: u16, texto: &str) {
    let _ = writeln!(
        buf,
        "BT /{fuente} {tam} Tf 1 0 0 1 {x} {y} Tm {} Tj ET",
        pdf_texto(texto)
    );
}

/// Genera los bytes de un documento PDF 1.4 válido (A4) para una boleta emitida de Venator.
pub fn generar_boleta_pdf(datos: &BoletaPdfDatos) -> Vec<u8> {
    let mut contenido = String::with_capacity(2048);

    // Banda superior en tinta Venator (#130071)
    contenido.push_str("0.075 0.000 0.443 rg 40 710 515 92 re f\n");

    // Textos blancos sobre la banda
    contenido.push_str("1 1 1 rg\n");
    escribir_texto(&mut contenido, "F2", 24, 62, 762, "venator");
    escribir_texto(
        &mut contenido,
        "F1",
        10,
        62,
        740,
        "COMPROBANTE DE DEMOSTRACIÓN · PORTAL DE CLIENTES",
    );
    escribir_texto(
        &mut contenido,
        "F2",
        16,
        390,
        762,
        &format!("Folio #{}", datos.folio),
    );
    escribir_texto(
        &mut contenido,
        "F1",
        10,
        390,
        740,
        &fecha_larga(datos.fecha),
    );

    // Sección cliente y metadatos
    let tipo_txt = match datos.tipo.as_str() {
        "pedido" => match datos.pedido_numero.as_deref() {
            Some(num) => format!("Compra · Pedido {num}"),
            None => "Compra en tienda".to_string(),
        },
        "suscripcion" => "Suscripción mensual".to_string(),
        otro => otro.to_string(),
    };
    let estado_txt = match datos.estado.as_str() {
        "pagada" => "Pagada",
        "rechazada" => "Cobro rechazado",
        _ => "Emitida",
    };

    // Etiquetas en gris azulado (#4e5180)
    contenido.push_str("0.306 0.318 0.502 rg\n");
    escribir_texto(&mut contenido, "F2", 9, 62, 672, "CLIENTE");
    escribir_texto(&mut contenido, "F2", 9, 340, 672, "TIPO DE DOCUMENTO");
    escribir_texto(&mut contenido, "F2", 9, 340, 622, "ESTADO");

    // Valores en tinta (#130071)
    contenido.push_str("0.075 0.000 0.443 rg\n");
    escribir_texto(&mut contenido, "F2", 13, 62, 654, &datos.cliente_nombre);
    escribir_texto(&mut contenido, "F1", 10, 62, 638, &datos.cliente_correo);
    escribir_texto(&mut contenido, "F1", 11, 340, 654, &tipo_txt);
    escribir_texto(&mut contenido, "F2", 11, 340, 604, estado_txt);

    // Divisor
    contenido.push_str("0.863 0.871 0.925 RG 1 w 62 582 m 533 582 l S\n");

    // Bloque detalle
    contenido.push_str("0.306 0.318 0.502 rg\n");
    escribir_texto(&mut contenido, "F2", 9, 62, 558, "CONCEPTO");
    escribir_texto(&mut contenido, "F2", 9, 440, 558, "MONTO CLP");

    contenido.push_str("0.075 0.000 0.443 rg\n");
    let lineas_concepto = envolver(&datos.concepto, 54);
    let mut y_concepto: u16 = 536;
    for linea in &lineas_concepto {
        escribir_texto(&mut contenido, "F1", 12, 62, y_concepto, linea);
        y_concepto = y_concepto.saturating_sub(17);
    }
    let monto_txt = clp(i64::from(datos.monto));
    escribir_texto(&mut contenido, "F2", 13, 440, 536, &monto_txt);

    // Caja de total
    let y_total_box = y_concepto.min(486).saturating_sub(42);
    let _ = writeln!(
        contenido,
        "0.953 0.953 0.969 rg 62 {y_total_box} 471 44 re f"
    );
    contenido.push_str("0.075 0.000 0.443 rg\n");
    escribir_texto(
        &mut contenido,
        "F2",
        12,
        78,
        y_total_box + 17,
        "TOTAL PAGADO",
    );
    escribir_texto(&mut contenido, "F2", 18, 418, y_total_box + 15, &monto_txt);

    // Sello inferior de demostración
    contenido.push_str("0.992 0.910 0.929 rg 62 82 471 48 re f\n");
    contenido.push_str("0.702 0.071 0.227 rg\n");
    escribir_texto(
        &mut contenido,
        "F2",
        10,
        92,
        108,
        "DOCUMENTO DE DEMOSTRACIÓN — SIN VALIDEZ TRIBUTARIA",
    );
    contenido.push_str("0.306 0.318 0.502 rg\n");
    escribir_texto(
        &mut contenido,
        "F1",
        9,
        92,
        92,
        "Generado por Venator (proyecto de portafolio). Todos los datos son ficticios.",
    );

    // Ensamblar objetos PDF 1.4 con tabla xref exacta.
    let objetos: Vec<String> = vec![
        "1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n".to_string(),
        "2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n".to_string(),
        "3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 4 0 R /F2 5 0 R >> >> /Contents 6 0 R >>\nendobj\n".to_string(),
        "4 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>\nendobj\n".to_string(),
        "5 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>\nendobj\n".to_string(),
        format!(
            "6 0 obj\n<< /Length {} >>\nstream\n{}endstream\nendobj\n",
            contenido.len(),
            contenido
        ),
    ];

    let mut pdf = Vec::with_capacity(contenido.len() + 1024);
    pdf.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");

    let mut offsets = Vec::with_capacity(objetos.len() + 1);
    offsets.push(0_usize);
    for obj in &objetos {
        offsets.push(pdf.len());
        pdf.extend_from_slice(obj.as_bytes());
    }

    let xref_pos = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n", offsets.len()).as_bytes());
    pdf.extend_from_slice(b"0000000000 65535 f \n");
    for offset in offsets.iter().skip(1) {
        pdf.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n",
            offsets.len()
        )
        .as_bytes(),
    );
    pdf
}
