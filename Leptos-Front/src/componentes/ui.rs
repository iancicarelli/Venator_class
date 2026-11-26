//! Mini kit del portal: las piezas que se repiten en más de una pantalla. Las que se aplican igual
//! a `<a>` y `<button>` (botones, `.etq`, `.tarjeta`) son clases en `style/main.css`.

use leptos::prelude::*;
use leptos_router::components::A;

use crate::componentes::icono::{Glifo, Icono};
use crate::navegacion::RUTA_INICIO;

/// Monograma + nombre de la tienda. `claro` es para usarla sobre una banda de color.
#[component]
pub fn Marca(#[prop(optional)] claro: bool) -> impl IntoView {
    let (caja, texto) = if claro {
        ("bg-blanco text-tinta", "text-blanco")
    } else {
        ("bg-tinta text-blanco", "text-fuerte")
    };
    view! {
        <span class=format!("flex items-center gap-2.5 {texto}")>
            <span
                aria-hidden="true"
                class=format!("grid size-7 place-items-center rounded-lg text-[15px] font-bold {caja}")
            >
                "V"
            </span>
            <span class="font-titulo text-[19px] font-semibold tracking-[-0.01em]">"venator"</span>
        </span>
    }
}

/// Tono de un estado. Cada uno lleva texto + punto: el color refuerza, nunca reemplaza al texto.
#[derive(Clone, Copy)]
pub enum Tono {
    Ok,
    Aviso,
    Error,
    Neutro,
}

#[component]
pub fn Insignia(texto: &'static str, tono: Tono) -> impl IntoView {
    let (color, punto) = match tono {
        Tono::Ok => ("bg-ok-fondo text-ok", "bg-ok-punto"),
        Tono::Aviso => ("bg-aviso-fondo text-aviso", "bg-aviso-punto"),
        Tono::Error => ("bg-error-fondo text-error", "bg-error-punto"),
        Tono::Neutro => ("bg-n-50 text-debil", "bg-n-500"),
    };
    view! {
        <span class=format!(
            "inline-flex items-center gap-1.5 justify-self-start rounded-full py-0.5 pr-2.5 pl-2 text-xs font-semibold whitespace-nowrap {color}",
        )>
            <span class=format!("size-[7px] rounded-full {punto}") aria-hidden="true"></span>
            {texto}
        </span>
    }
}

/// Título de página con su bajada y, a la derecha, las acciones de la página (si hay).
#[component]
pub fn Encabezado(
    titulo: &'static str,
    detalle: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <header class="flex flex-wrap items-end justify-between gap-4">
            <div class="min-w-0">
                <h1 class="titulo text-[34px] leading-tight">{titulo}</h1>
                <p class="mt-1 text-[15px] text-debil">{detalle}</p>
            </div>
            {children.map(|acciones| view! { <div class="flex flex-wrap gap-2">{acciones()}</div> })}
        </header>
    }
}

/// Tarjeta de métrica: rótulo, cifra grande y una línea de contexto.
#[component]
pub fn Metrica(etiqueta: &'static str, valor: &'static str, children: Children) -> impl IntoView {
    view! {
        <div class="tarjeta-elevada grid content-start gap-2 px-5 py-5">
            <span class="etq">{etiqueta}</span>
            <b class="titulo cifras text-[32px] leading-none">{valor}</b>
            <div class="flex flex-wrap items-center gap-2 text-[13px] text-debil">{children()}</div>
        </div>
    }
}

#[derive(Clone, Copy)]
pub enum Fondo {
    /// Azul profundo (tinta): banners principales.
    Profundo,
    /// Azul medio (marca): banners secundarios y promociones.
    Medio,
}

/// Banda de color de marca con formas decorativas detrás del contenido. Es lo único "ruidoso"
/// de cada pantalla: el resto queda en neutros. El texto encima va siempre en blanco.
#[component]
pub fn Banda(fondo: Fondo, #[prop(optional)] class: &'static str, children: Children) -> impl IntoView {
    let (base, forma_a, forma_b) = match fondo {
        Fondo::Profundo => ("bg-tinta", "bg-marca", "bg-lavanda"),
        Fondo::Medio => ("bg-marca", "bg-tinta", "bg-lavanda"),
    };
    view! {
        <section class=format!(
            "relative isolate overflow-hidden rounded-3xl text-blanco shadow-alta {base} {class}",
        )>
            // Decoración: dos círculos grandes y un anillo, recortados por el borde de la banda.
            <span
                aria-hidden="true"
                class=format!(
                    "pointer-events-none absolute -top-24 -right-16 -z-10 size-72 rounded-full opacity-90 {forma_a}",
                )
            ></span>
            <span
                aria-hidden="true"
                class=format!(
                    "pointer-events-none absolute -right-6 -bottom-28 -z-10 size-56 rounded-full opacity-60 {forma_b}",
                )
            ></span>
            <span
                aria-hidden="true"
                class="pointer-events-none absolute top-10 right-52 -z-10 hidden size-24 rounded-full border-[10px] border-brillo md:block"
            ></span>
            {children()}
        </section>
    }
}

/// Sección que se construye en la etapa de funcionalidades. Dice qué va a tener, para que quien
/// recorra la demo no piense que algo se rompió.
#[component]
pub fn Proximamente(
    titulo: &'static str,
    detalle: &'static str,
    glifo: Glifo,
    incluye: &'static [&'static str],
) -> impl IntoView {
    view! {
        <div class="grid gap-6">
            <Encabezado titulo=titulo detalle=detalle/>
            <Banda fondo=Fondo::Profundo class="px-6 py-8 sm:px-10 sm:py-10">
                <div class="grid max-w-xl gap-3">
                    <span class="font-mono text-[11.5px] tracking-[0.16em] text-lavanda-clara uppercase">
                        "En construcción"
                    </span>
                    <h2 class="titulo text-[28px] leading-tight">"Esta sección llega en la próxima etapa"</h2>
                    <p class="text-[15px] text-lavanda-clara">"El diseño ya está listo; falta conectarla."</p>
                </div>
            </Banda>
            <section class="tarjeta mx-auto grid w-full max-w-2xl justify-items-start gap-4 p-6 sm:p-8">
                <span class="grid size-11 place-items-center rounded-xl bg-marca-tinte text-marca">
                    <Icono glifo=glifo/>
                </span>
                <h3 class="text-lg font-semibold">"Lo que vas a poder hacer"</h3>
                <ul class="grid gap-2 text-[15px]">
                    {incluye
                        .iter()
                        .map(|item| {
                            view! {
                                <li class="flex items-start gap-2.5">
                                    <Icono glifo=Glifo::Check class="mt-0.5 size-4 text-ok"/>
                                    {*item}
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
                <A href=RUTA_INICIO attr:class="btn btn-2 btn-sm">
                    "Volver al inicio"
                </A>
            </section>
        </div>
    }
}
