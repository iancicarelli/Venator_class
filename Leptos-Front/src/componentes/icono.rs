use leptos::prelude::*;

/// Íconos de línea propios, en una grilla de 24 con trazo redondeado. Van inline (sin librería ni
/// fuente de íconos) para que tomen el color del texto con `currentColor`.
#[derive(Clone, Copy)]
pub enum Glifo {
    Inicio,
    Caja,
    Estrella,
    Boleta,
    Usuario,
    Ayuda,
    Campana,
    Salir,
    Descarga,
    Tarjeta,
    Check,
    Camion,
    ChevronDerecha,
    ChevronIzquierda,
    Pin,
    Menu,
    Cerrar,
    Chispa,
}

impl Glifo {
    fn trazos(self) -> &'static str {
        match self {
            Glifo::Inicio => {
                r#"<path d="M3 10.5 12 3l9 7.5"/><path d="M5 9.5V20a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V9.5"/><path d="M10 21v-6h4v6"/>"#
            }
            Glifo::Caja => {
                r#"<path d="M3 7.5 12 3l9 4.5v9L12 21l-9-4.5z"/><path d="m3 7.5 9 4.5 9-4.5"/><path d="M12 12v9"/>"#
            }
            Glifo::Estrella => {
                r#"<path d="m12 3 2.7 5.6 6.1.8-4.5 4.2 1.1 6.1L12 16.8l-5.4 2.9 1.1-6.1-4.5-4.2 6.1-.8z"/>"#
            }
            Glifo::Boleta => {
                r#"<path d="M6 3h12v18l-3-2-3 2-3-2-3 2z"/><path d="M9 8h6"/><path d="M9 12h6"/><path d="M9 16h3"/>"#
            }
            Glifo::Usuario => r#"<circle cx="12" cy="8" r="4"/><path d="M4 21a8 8 0 0 1 16 0"/>"#,
            Glifo::Ayuda => {
                r#"<circle cx="12" cy="12" r="9"/><path d="M9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.6.3-1 .9-1 1.6v.6"/><path d="M12 17.2h.01"/>"#
            }
            Glifo::Campana => {
                r#"<path d="M6 16v-5a6 6 0 1 1 12 0v5l1.5 2h-15z"/><path d="M10 20a2 2 0 0 0 4 0"/>"#
            }
            Glifo::Salir => {
                r#"<path d="M15 4h4v16h-4"/><path d="m10 8-4 4 4 4"/><path d="M6 12h10"/>"#
            }
            Glifo::Descarga => {
                r#"<path d="M12 4v11"/><path d="m7.5 10.5 4.5 4.5 4.5-4.5"/><path d="M5 20h14"/>"#
            }
            Glifo::Tarjeta => {
                r#"<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M3 10h18"/><path d="M7 15h4"/>"#
            }
            Glifo::Check => r#"<path d="m5 12 5 5 9-10"/>"#,
            Glifo::Camion => {
                r#"<path d="M3 6h11v10H3z"/><path d="M14 9h4l3 3.5V16h-7"/><circle cx="7" cy="17.5" r="1.8"/><circle cx="17" cy="17.5" r="1.8"/>"#
            }
            Glifo::ChevronDerecha => r#"<path d="m9 6 6 6-6 6"/>"#,
            Glifo::ChevronIzquierda => r#"<path d="m15 6-6 6 6 6"/>"#,
            Glifo::Pin => {
                r#"<path d="M12 21s7-5.5 7-11a7 7 0 1 0-14 0c0 5.5 7 11 7 11z"/><circle cx="12" cy="10" r="2.5"/>"#
            }
            Glifo::Menu => r#"<path d="M4 7h16"/><path d="M4 12h16"/><path d="M4 17h10"/>"#,
            Glifo::Cerrar => r#"<path d="M6 6l12 12"/><path d="M18 6 6 18"/>"#,
            Glifo::Chispa => {
                r#"<path d="M12 3v4"/><path d="M12 17v4"/><path d="M3 12h4"/><path d="M17 12h4"/><path d="m6 6 2.5 2.5"/><path d="m15.5 15.5 2.5 2.5"/><path d="m18 6-2.5 2.5"/><path d="M8.5 15.5 6 18"/>"#
            }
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
