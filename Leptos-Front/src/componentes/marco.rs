//! Navegación del portal: barra superior con el botón de menú y las acciones secundarias, y una
//! barra lateral oculta que se despliega encima del contenido.

use leptos::ev;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_location;

use crate::componentes::icono::{Glifo, Icono};
use crate::componentes::ui::Marca;
use crate::demo;
use crate::navegacion::{self, Seccion, GRUPOS, RUTA_INICIO};

/// Estado de la barra lateral, compartido por contexto entre el botón de la barra superior y la
/// barra misma.
#[derive(Clone, Copy)]
pub struct MenuAbierto(pub RwSignal<bool>);

/// `<A>` marca el enlace de la ruta actual con `aria-current="page"`: el estado activo se
/// estiliza contra ese atributo, sin estado propio. El activo es el único lugar del menú con color
/// de marca.
const ITEM: &str = "group flex items-center gap-3 rounded-xl px-3 py-2.5 text-[15px] font-medium text-debil no-underline transition-colors duration-150 hover:bg-n-50 hover:text-fuerte aria-[current=page]:bg-marca-tinte aria-[current=page]:font-semibold aria-[current=page]:text-marca";

/// Ícono + texto + flecha. Inicio necesita `exact`: si no, quedaría activo en todas las páginas,
/// porque todas empiezan con /portal.
#[component]
fn EnlaceSeccion(seccion: &'static Seccion) -> impl IntoView {
    view! {
        <A href=seccion.ruta exact=seccion.ruta == RUTA_INICIO attr:class=ITEM>
            <Icono glifo=seccion.glifo class="size-[18px]"/>
            <span class="flex-1">{seccion.titulo}</span>
            <Icono
                glifo=Glifo::ChevronDerecha
                class="size-4 opacity-50 transition-transform duration-150 group-hover:translate-x-0.5 group-hover:opacity-100"
            />
        </A>
    }
}

/// Barra lateral de ancho fijo, oculta por defecto. Se abre con el botón de menú y se cierra con
/// la X, el velo, Escape o al elegir una sección. Cerrada queda `inert`: ni el teclado ni un
/// lector de pantalla entran a ella.
#[component]
pub fn BarraLateral() -> impl IntoView {
    let MenuAbierto(abierto) = expect_context::<MenuAbierto>();

    // Cerrar al navegar (incluye atrás/adelante del navegador).
    let ubicacion = use_location();
    Effect::watch(move || ubicacion.pathname.get(), move |_, _, _| abierto.set(false), false);

    let escape = window_event_listener(ev::keydown, move |tecla| {
        if tecla.key() == "Escape" {
            abierto.set(false);
        }
    });
    on_cleanup(move || escape.remove());

    view! {
        <div
            class="fixed inset-0 z-30 bg-velo transition-opacity duration-200"
            class=("opacity-0", move || !abierto.get())
            class=("pointer-events-none", move || !abierto.get())
            on:click=move |_| abierto.set(false)
            aria-hidden="true"
        ></div>

        <aside
            id="barra-lateral"
            class="fixed inset-y-0 left-0 z-40 flex w-[280px] max-w-[85vw] flex-col gap-7 bg-tarjeta px-4 py-5 transition-[translate,box-shadow] duration-200 ease-out"
            class=("-translate-x-full", move || !abierto.get())
            class=("shadow-alta", move || abierto.get())
            inert=move || !abierto.get()
            aria-label="Menú"
        >
            <div class="flex items-center justify-between px-2">
                <Marca/>
                <button
                    type="button"
                    class="grid size-9 cursor-pointer place-items-center rounded-full text-debil hover:bg-n-50 hover:text-fuerte"
                    aria-label="Cerrar menú"
                    on:click=move |_| abierto.set(false)
                >
                    <Icono glifo=Glifo::Cerrar class="size-[18px]"/>
                </button>
            </div>

            {GRUPOS
                .iter()
                .map(|grupo| {
                    view! {
                        <nav class="grid gap-1" aria-label=grupo.titulo>
                            <span class="etq px-3 pb-1 text-[10.5px]">{grupo.titulo}</span>
                            {grupo
                                .secciones
                                .iter()
                                .map(|seccion| view! { <EnlaceSeccion seccion=seccion/> })
                                .collect_view()}
                        </nav>
                    }
                })
                .collect_view()}

            <div class="mt-auto grid gap-1 rounded-2xl bg-marca-tinte px-4 py-3.5 text-[13px]">
                <span class="etq text-[10.5px] text-marca">"Plan " {demo::PLAN}</span>
                <span class="text-debil">"Renueva el " {demo::PLAN_RENUEVA}</span>
            </div>
        </aside>
    }
}

/// Encabezado superior: menú, ubicación y acciones secundarias (ayuda, notificaciones, usuario,
/// salir). Ninguna acción de negocio vive acá.
#[component]
pub fn BarraSuperior() -> impl IntoView {
    let MenuAbierto(abierto) = expect_context::<MenuAbierto>();
    let ubicacion = use_location();
    let miga = move || navegacion::ubicar(&ubicacion.pathname.get());

    view! {
        <header class="sticky top-0 z-20 border-b border-borde bg-tarjeta/95 backdrop-blur">
            <div class="mx-auto flex h-16 max-w-6xl items-center gap-3 px-4 sm:px-7">
                <button
                    type="button"
                    class="btn btn-2 btn-sm gap-1.5 pl-2.5"
                    aria-label="Abrir menú"
                    aria-controls="barra-lateral"
                    aria-expanded=move || abierto.get().to_string()
                    on:click=move |_| abierto.update(|a| *a = !*a)
                >
                    <Icono glifo=Glifo::Menu class="size-[18px]"/>
                    <span class="hidden sm:inline">"Menú"</span>
                </button>
                <A href=RUTA_INICIO attr:class="no-underline">
                    <Marca/>
                </A>
                <p class="hidden border-l border-divisor pl-3 text-[13.5px] text-debil md:block">
                    {move || {
                        miga()
                            .map(|(grupo, seccion)| {
                                view! {
                                    {grupo.titulo}
                                    " / "
                                    <b class="font-semibold text-fuerte">{seccion.titulo}</b>
                                }
                            })
                    }}
                </p>

                <div class="ml-auto flex items-center gap-1.5">
                    <span class="chip-demo hidden lg:inline-block">"Demo · datos ficticios"</span>
                    <BotonIcono glifo=Glifo::Ayuda etiqueta="Ayuda"/>
                    <BotonIcono glifo=Glifo::Campana etiqueta="Notificaciones"/>
                    <div class="ml-1 flex items-center gap-2.5 border-l border-divisor pl-2.5 text-[13.5px] font-semibold">
                        <span
                            class="grid size-8 place-items-center rounded-full bg-tinta text-xs font-bold text-blanco"
                            aria-hidden="true"
                        >
                            {demo::INICIALES}
                        </span>
                        <span class="hidden md:inline">{demo::NOMBRE}</span>
                    </div>
                    <A
                        href="/"
                        attr:class="grid size-9 place-items-center rounded-full text-debil transition-colors hover:bg-n-50 hover:text-fuerte"
                        attr:aria-label="Salir de la demo"
                        attr:title="Salir de la demo"
                    >
                        <Icono glifo=Glifo::Salir class="size-[18px]"/>
                    </A>
                </div>
            </div>
        </header>
    }
}

/// Botón redondo de solo ícono. Sin acción todavía: ayuda y notificaciones llegan con las
/// funcionalidades.
#[component]
fn BotonIcono(glifo: Glifo, etiqueta: &'static str) -> impl IntoView {
    view! {
        <button
            type="button"
            class="hidden size-9 cursor-pointer place-items-center rounded-full text-debil transition-colors hover:bg-n-50 hover:text-fuerte sm:grid"
            aria-label=etiqueta
            title=etiqueta
        >
            <Icono glifo=glifo class="size-[18px]"/>
        </button>
    }
}
