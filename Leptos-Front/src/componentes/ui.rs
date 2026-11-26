//! Mini kit del portal: las piezas que se repiten en más de una pantalla.

use leptos::prelude::*;
use leptos_router::components::A;

use crate::componentes::icono::{Glifo, Icono};
use crate::navegacion::{Enlace, Seccion};

/// Marca provisoria (se reemplaza en el rediseño): monograma + nombre.
#[component]
pub fn Marca() -> impl IntoView {
    view! {
        <span class="flex items-center gap-2.5">
            <span
                aria-hidden="true"
                class="grid h-9 w-9 place-items-center rounded-xl bg-primary text-lg font-bold text-on-primary"
            >
                "V"
            </span>
            <span class="text-lg font-bold tracking-tight">
                "Vena" <span class="text-accent">"tor"</span>
            </span>
        </span>
    }
}

/// Superficie base de todo el portal.
#[component]
pub fn Tarjeta(#[prop(optional)] class: &'static str, children: Children) -> impl IntoView {
    view! {
        <section class=format!("rounded-2xl border border-line bg-raised p-5 sm:p-6 {class}")>
            {children()}
        </section>
    }
}

/// Título de página. En las páginas internas de una sección muestra el enlace de vuelta a su
/// índice, que es la única forma de subir un nivel desde el celular (ahí no hay menú desplegable).
#[component]
pub fn Encabezado(
    titulo: &'static str,
    detalle: &'static str,
    #[prop(optional)] volver: Option<&'static Seccion>,
) -> impl IntoView {
    view! {
        <header class="mb-6">
            {volver
                .map(|seccion| {
                    view! {
                        <A
                            href=seccion.ruta
                            attr:class="mb-3 inline-flex items-center gap-1.5 text-sm font-semibold text-secondary no-underline hover:underline"
                        >
                            <Icono glifo=Glifo::FlechaIzquierda class="size-4"/>
                            {seccion.titulo}
                        </A>
                    }
                })}
            <h1 class="text-2xl font-bold tracking-tight sm:text-3xl">{titulo}</h1>
            <p class="mt-1 text-muted">{detalle}</p>
        </header>
    }
}

#[derive(Clone, Copy)]
pub enum Tono {
    Exito,
    Aviso,
}

/// Estado corto (Activo, Pagada, Pendiente). El texto dice el estado: el color solo lo refuerza.
#[component]
pub fn Etiqueta(texto: &'static str, tono: Tono) -> impl IntoView {
    let color = match tono {
        Tono::Exito => "bg-success/15 text-success",
        Tono::Aviso => "bg-primary/15 text-primary",
    };
    view! {
        <span class=format!(
            "inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-semibold {color}",
        )>{texto}</span>
    }
}

/// Par etiqueta / valor para fichas de datos. Va dentro de un `<dl>`.
#[component]
pub fn Dato(etiqueta: &'static str, valor: &'static str) -> impl IntoView {
    view! {
        <div>
            <dt class="text-xs font-semibold tracking-wide text-muted uppercase">{etiqueta}</dt>
            <dd class="mt-0.5 font-medium">{valor}</dd>
        </div>
    }
}

/// Nota informativa dentro de una página.
#[component]
pub fn Aviso(children: Children) -> impl IntoView {
    view! {
        <div class="flex gap-3 rounded-xl border border-line bg-surface p-4 text-sm text-muted">
            <Icono glifo=Glifo::Info class="mt-0.5 size-4 text-secondary"/>
            <p>{children()}</p>
        </div>
    }
}

/// Campo de formulario: etiqueta, control y ayuda. El control va en `--surface` dentro de una
/// tarjeta `--surface-raised`, así se lee hundido.
#[component]
pub fn Campo(
    id: &'static str,
    etiqueta: &'static str,
    #[prop(default = "text")] tipo: &'static str,
    #[prop(optional)] placeholder: &'static str,
    #[prop(optional)] valor: &'static str,
    #[prop(optional)] ayuda: &'static str,
    #[prop(default = "off")] autocompletar: &'static str,
) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-1.5">
            <label for=id class="text-sm font-semibold">
                {etiqueta}
            </label>
            <input
                id=id
                name=id
                type=tipo
                placeholder=placeholder
                value=valor
                autocomplete=autocompletar
                class="w-full rounded-lg border border-line bg-surface px-3.5 py-2.5 text-base text-ink placeholder:text-muted hover:border-secondary"
            />
            {(!ayuda.is_empty()).then(|| view! { <p class="text-xs text-muted">{ayuda}</p> })}
        </div>
    }
}

/// Opción de una página índice: toda la tarjeta es el enlace.
#[component]
pub fn TarjetaEnlace(enlace: &'static Enlace) -> impl IntoView {
    view! {
        <A
            href=enlace.ruta
            attr:class="group flex items-center gap-4 rounded-2xl border border-line bg-raised p-5 no-underline transition duration-200 hover:border-secondary"
        >
            <span class="flex size-11 shrink-0 items-center justify-center rounded-xl bg-secondary/15 text-secondary">
                <Icono glifo=enlace.glifo/>
            </span>
            <span class="min-w-0 flex-1">
                <span class="block font-semibold">{enlace.titulo}</span>
                <span class="block text-sm text-muted">{enlace.detalle}</span>
            </span>
            <Icono
                glifo=Glifo::ChevronDerecha
                class="size-5 text-muted transition duration-200 group-hover:translate-x-0.5 group-hover:text-secondary"
            />
        </A>
    }
}

/// Página índice de una sección: es a donde lleva el ítem de la barra, y en el celular reemplaza
/// al menú desplegable.
#[component]
pub fn IndiceSeccion(seccion: &'static Seccion, detalle: &'static str) -> impl IntoView {
    view! {
        <Encabezado titulo=seccion.titulo detalle=detalle/>
        <div class="grid gap-4 sm:grid-cols-2">
            {seccion
                .enlaces
                .iter()
                .map(|enlace| view! { <TarjetaEnlace enlace=enlace/> })
                .collect_view()}
        </div>
    }
}
