use leptos::prelude::*;

/// Íconos de línea propios, en una grilla de 24 con trazo redondeado. Van inline (sin librería ni
/// fuente de íconos) para que tomen el color del texto con `currentColor`.
#[derive(Clone, Copy)]
pub enum Glifo {
    Inicio,
    Medidor,
    Ajustes,
    Boleta,
    Capas,
    Barras,
    Wifi,
    Router,
    Usuario,
    Candado,
    Tele,
    Ubicacion,
    Info,
    Check,
    Descarga,
    Salir,
    ChevronAbajo,
    ChevronDerecha,
    FlechaIzquierda,
}

impl Glifo {
    fn trazos(self) -> &'static str {
        match self {
            Glifo::Inicio => {
                r#"<path d="M3 10.5 12 3l9 7.5"/><path d="M5 9.5V20a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V9.5"/><path d="M10 21v-6h4v6"/>"#
            }
            Glifo::Medidor => {
                r#"<path d="M4 18a9 9 0 1 1 16 0"/><path d="m12 14 4-5"/><circle cx="12" cy="14" r="1"/>"#
            }
            Glifo::Ajustes => {
                r#"<path d="M4 6h10"/><path d="M18 6h2"/><circle cx="16" cy="6" r="2"/><path d="M4 12h2"/><path d="M10 12h10"/><circle cx="8" cy="12" r="2"/><path d="M4 18h10"/><path d="M18 18h2"/><circle cx="16" cy="18" r="2"/>"#
            }
            Glifo::Boleta => {
                r#"<path d="M6 3h9l4 4v13a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1z"/><path d="M14 3v5h5"/><path d="M9 13h6"/><path d="M9 17h6"/>"#
            }
            Glifo::Capas => r#"<path d="m12 3 9 5-9 5-9-5 9-5z"/><path d="m3 13 9 5 9-5"/>"#,
            Glifo::Barras => {
                r#"<path d="M5 20V10"/><path d="M12 20V4"/><path d="M19 20v-8"/><path d="M2 20h20"/>"#
            }
            Glifo::Wifi => {
                r#"<path d="M2 9a14.5 14.5 0 0 1 20 0"/><path d="M5 12.5a10 10 0 0 1 14 0"/><path d="M8.5 16a5 5 0 0 1 7 0"/><path d="M12 20h.01"/>"#
            }
            Glifo::Router => {
                r#"<rect x="3" y="13" width="18" height="7" rx="2"/><path d="M7 16.5h.01"/><path d="M11 16.5h.01"/><path d="M12 13V9"/><path d="M9 6.5a4.5 4.5 0 0 1 6 0"/>"#
            }
            Glifo::Usuario => r#"<circle cx="12" cy="8" r="4"/><path d="M4 21a8 8 0 0 1 16 0"/>"#,
            Glifo::Candado => {
                r#"<rect x="4" y="11" width="16" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/>"#
            }
            Glifo::Tele => r#"<rect x="3" y="5" width="18" height="12" rx="2"/><path d="M8 21h8"/>"#,
            Glifo::Ubicacion => {
                r#"<path d="M12 21s7-6.1 7-11a7 7 0 0 0-14 0c0 4.9 7 11 7 11z"/><circle cx="12" cy="10" r="2.5"/>"#
            }
            Glifo::Info => {
                r#"<circle cx="12" cy="12" r="9"/><path d="M12 11v5"/><path d="M12 8h.01"/>"#
            }
            Glifo::Check => r#"<path d="m5 12 5 5 9-10"/>"#,
            Glifo::Descarga => {
                r#"<path d="M12 3v12"/><path d="m7 10 5 5 5-5"/><path d="M4 21h16"/>"#
            }
            Glifo::Salir => {
                r#"<path d="M9 21H5a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h4"/><path d="m16 17 5-5-5-5"/><path d="M21 12H9"/>"#
            }
            Glifo::ChevronAbajo => r#"<path d="m6 9 6 6 6-6"/>"#,
            Glifo::ChevronDerecha => r#"<path d="m9 6 6 6-6 6"/>"#,
            Glifo::FlechaIzquierda => r#"<path d="M19 12H5"/><path d="m11 6-6 6 6 6"/>"#,
        }
    }
}

/// Siempre decorativo (`aria-hidden`): el texto que lo acompaña es el que nombra la acción.
#[component]
pub fn Icono(glifo: Glifo, #[prop(default = "size-5")] class: &'static str) -> impl IntoView {
    view! {
        <svg
            class=format!("shrink-0 {class}")
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.8"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
            inner_html=glifo.trazos()
        ></svg>
    }
}
