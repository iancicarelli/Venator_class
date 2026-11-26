//! Navegación del portal: barra superior en escritorio, barra inferior en el celular.

use leptos::prelude::*;
use leptos_router::components::A;

use crate::componentes::icono::{Glifo, Icono};
use crate::componentes::ui::Marca;
use crate::demo;
use crate::navegacion::{Seccion, AUTOGESTION, PLAN, RUTA_RESUMEN};

/// `<A>` marca el enlace de la ruta actual con `aria-current="page"`: el estado activo se
/// estiliza contra ese atributo, sin estado propio.
const ITEM: &str = "flex items-center gap-2 rounded-lg px-3 py-2 text-sm font-semibold text-muted no-underline transition duration-200 hover:bg-raised hover:text-ink aria-[current=page]:bg-raised aria-[current=page]:text-ink";

const ITEM_MOVIL: &str = "flex flex-col items-center gap-1 px-2 py-2.5 text-xs font-semibold text-muted no-underline aria-[current=page]:text-secondary";

#[component]
pub fn BarraSuperior() -> impl IntoView {
    view! {
        <header class="sticky top-0 z-10 border-b border-line bg-surface">
            <div class="mx-auto flex h-16 max-w-5xl items-center gap-4 px-4">
                <A href=RUTA_RESUMEN attr:class="flex items-center gap-3 text-ink no-underline">
                    <Marca/>
                    <span class="hidden border-l border-line pl-3 text-xs font-bold tracking-[0.14em] text-secondary uppercase sm:block">
                        "Portal Clientes"
                    </span>
                </A>

                <nav class="ml-4 hidden items-center gap-1 md:flex" aria-label="Navegación principal">
                    // `exact`: sin eso /portal quedaría activo en todas las páginas, porque todas
                    // empiezan con /portal.
                    <A href=RUTA_RESUMEN exact=true attr:class=ITEM>
                        <Icono glifo=Glifo::Inicio/>
                        "Resumen"
                    </A>
                    <MenuSeccion seccion=&PLAN/>
                    <MenuSeccion seccion=&AUTOGESTION/>
                </nav>

                <div class="ml-auto flex items-center gap-3">
                    <span class="hidden text-sm font-medium lg:block">{demo::NOMBRE_CORTO}</span>
                    <span
                        class="flex size-9 items-center justify-center rounded-full bg-secondary/15 text-sm font-bold text-secondary"
                        aria-hidden="true"
                    >
                        {demo::INICIALES}
                    </span>
                    <A href="/" attr:class="btn btn-ghost px-3">
                        <Icono glifo=Glifo::Salir class="size-4"/>
                        <span class="hidden sm:inline">"Salir"</span>
                        <span class="sr-only sm:hidden">"Cerrar sesión"</span>
                    </A>
                </div>
            </div>
        </header>
    }
}

/// Ítem de la barra con menú desplegable. El ítem mismo navega al índice de la sección; el menú
/// es un atajo que se abre al pasar el mouse o al llegar con el teclado.
///
/// Se maneja con un signal y no con `:hover` de CSS para poder cerrarlo al elegir una opción: con
/// CSS puro el menú seguiría abierto encima de la página nueva mientras el mouse no se mueva.
#[component]
fn MenuSeccion(seccion: &'static Seccion) -> impl IntoView {
    let (abierto, set_abierto) = signal(false);

    view! {
        <div
            class="relative"
            on:mouseenter=move |_| set_abierto.set(true)
            on:mouseleave=move |_| set_abierto.set(false)
            on:focusin=move |_| set_abierto.set(true)
            on:focusout=move |_| set_abierto.set(false)
            on:keydown=move |ev| {
                if ev.key() == "Escape" {
                    set_abierto.set(false);
                }
            }
        >
            <A href=seccion.ruta attr:class=ITEM on:click=move |_| set_abierto.set(false)>
                <Icono glifo=seccion.glifo/>
                {seccion.titulo}
                <Icono glifo=Glifo::ChevronAbajo class="size-4"/>
            </A>

            // El `pt-2` es parte del área del menú: hace de puente entre el ítem y el panel, para
            // que el mouse no "salga" al cruzar el espacio entre los dos.
            <div class="absolute top-full left-0 w-80 pt-2" class:hidden=move || !abierto.get()>
                <ul class="rounded-2xl border border-line bg-raised p-2 shadow-card">
                    {seccion
                        .enlaces
                        .iter()
                        .map(|enlace| {
                            view! {
                                <li>
                                    <A
                                        href=enlace.ruta
                                        attr:class="flex items-center gap-3 rounded-xl px-3 py-2.5 text-ink no-underline transition duration-200 hover:bg-surface aria-[current=page]:bg-surface"
                                        on:click=move |_| set_abierto.set(false)
                                    >
                                        <span class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-secondary/15 text-secondary">
                                            <Icono glifo=enlace.glifo class="size-4"/>
                                        </span>
                                        <span>
                                            <span class="block text-sm font-semibold">
                                                {enlace.titulo}
                                            </span>
                                            <span class="block text-xs text-muted">
                                                {enlace.detalle}
                                            </span>
                                        </span>
                                    </A>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </div>
        </div>
    }
}

/// En el celular no hay hover: cada ítem lleva al índice de su sección, que lista las mismas
/// opciones del menú desplegable.
#[component]
pub fn BarraInferior() -> impl IntoView {
    view! {
        <nav
            class="fixed inset-x-0 bottom-0 z-10 grid grid-cols-3 border-t border-line bg-surface pb-[env(safe-area-inset-bottom)] md:hidden"
            aria-label="Navegación principal"
        >
            <A href=RUTA_RESUMEN exact=true attr:class=ITEM_MOVIL>
                <Icono glifo=Glifo::Inicio/>
                "Resumen"
            </A>
            <A href=PLAN.ruta attr:class=ITEM_MOVIL>
                <Icono glifo=PLAN.glifo/>
                {PLAN.titulo}
            </A>
            <A href=AUTOGESTION.ruta attr:class=ITEM_MOVIL>
                <Icono glifo=AUTOGESTION.glifo/>
                {AUTOGESTION.titulo}
            </A>
        </nav>
    }
}
