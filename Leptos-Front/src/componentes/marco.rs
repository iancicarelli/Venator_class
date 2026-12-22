//! Navegación del portal: barra superior con el botón de menú, ayuda, notificaciones derivadas
//! y cierre de sesión, más una barra lateral oculta que se despliega encima del contenido.

use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::{use_location, use_navigate};
use leptos_router::NavigateOptions;

use crate::api;
use crate::componentes::icono::{Glifo, Icono};
use crate::componentes::ui::Marca;
use crate::formato;
use crate::navegacion::{self, Seccion, GRUPOS, RUTA_INICIO};
use crate::paginas::portal::{ContextoAyuda, ContextoSesion};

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
    let sesion = expect_context::<ContextoSesion>();

    // Cerrar al navegar (incluye atrás/adelante del navegador).
    let ubicacion = use_location();
    Effect::watch(
        move || ubicacion.pathname.get(),
        move |_, _, _| abierto.set(false),
        false,
    );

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

            {move || {
                sesion.usuario.get().map(|u| {
                    let subtitulo = match (&u.plan_estado[..], &u.renueva_el) {
                        ("cancelada", Some(fecha)) => {
                            format!("Vigente hasta {}", formato::fecha_corta(fecha))
                        }
                        (_, Some(fecha)) => format!("Renueva el {}", formato::fecha_corta(fecha)),
                        _ => "Sin cobro mensual".to_string(),
                    };
                    view! {
                        <div class="mt-auto grid gap-1 rounded-2xl bg-marca-tinte px-4 py-3.5 text-[13px]">
                            <span class="etq text-[10.5px] text-marca">"Plan " {u.plan_nombre}</span>
                            <span class="text-debil">{subtitulo}</span>
                        </div>
                    }
                })
            }}
        </aside>
    }
}

/// Aviso permanente del portal: chip en la barra desde `lg`, franja bajo ella en pantallas chicas.
const AVISO_DEMO: &str = "Demo · datos ficticios";

/// Encabezado superior: menú, ubicación y acciones secundarias (ayuda, notificaciones, usuario,
/// salir).
#[component]
pub fn BarraSuperior() -> impl IntoView {
    let MenuAbierto(abierto) = expect_context::<MenuAbierto>();
    let ContextoAyuda(ayuda_abierta) = expect_context::<ContextoAyuda>();
    let sesion = expect_context::<ContextoSesion>();
    let ubicacion = use_location();
    let navegar = use_navigate();
    let (saliendo, set_saliendo) = signal(false);
    let notif_abiertas = RwSignal::new(false);

    // Cerrar popover de notificaciones al navegar o presionar Escape.
    Effect::watch(
        move || ubicacion.pathname.get(),
        move |_, _, _| notif_abiertas.set(false),
        false,
    );
    let escape_notif = window_event_listener(ev::keydown, move |tecla| {
        if tecla.key() == "Escape" {
            notif_abiertas.set(false);
        }
    });
    on_cleanup(move || escape_notif.remove());

    let miga = move || navegacion::ubicar(&ubicacion.pathname.get());

    let al_salir = move |_| {
        if saliendo.get_untracked() {
            return;
        }
        set_saliendo.set(true);
        let navegar = navegar.clone();
        spawn_local(async move {
            let _ = api::salir_demo().await;
            sesion.usuario.set(None);
            set_saliendo.set(false);
            navegar(
                "/",
                NavigateOptions {
                    replace: true,
                    ..Default::default()
                },
            );
        });
    };

    view! {
        <header class="sticky top-0 z-20 border-b border-borde bg-tarjeta/95 backdrop-blur">
            <div class="mx-auto flex h-16 max-w-6xl items-center gap-2 px-4 sm:gap-3 sm:px-7">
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
                // Bajo 360 px el nombre no cabe: queda el monograma y el texto solo para lectores.
                <A
                    href=RUTA_INICIO
                    attr:class="no-underline max-[359px]:[&_.font-titulo]:sr-only"
                >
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
                    <span class="chip-demo hidden lg:inline-block">{AVISO_DEMO}</span>
                    <button
                        type="button"
                        class="grid size-9 cursor-pointer place-items-center rounded-full text-debil transition-colors hover:bg-n-50 hover:text-fuerte"
                        aria-label="Acerca de la demo y ayuda"
                        title="Ayuda y reiniciar demo"
                        on:click=move |_| {
                            notif_abiertas.set(false);
                            ayuda_abierta.set(true);
                        }
                    >
                        <Icono glifo=Glifo::Ayuda class="size-[18px]"/>
                    </button>

                    // Bajo `sm` el panel se ancla al encabezado y ocupa el ancho; desde `sm`, a la campana.
                    <div class="sm:relative">
                        <button
                            type="button"
                            class="relative grid size-9 cursor-pointer place-items-center rounded-full text-debil transition-colors hover:bg-n-50 hover:text-fuerte"
                            aria-label="Notificaciones"
                            aria-expanded=move || notif_abiertas.get().to_string()
                            title="Notificaciones"
                            on:click=move |_| notif_abiertas.update(|v| *v = !*v)
                        >
                            <Icono glifo=Glifo::Campana class="size-[18px]"/>
                            {move || {
                                let tiene_avisos = sesion
                                    .usuario
                                    .get()
                                    .is_some_and(|u| !u.avisos.is_empty());
                                tiene_avisos.then(|| {
                                    view! {
                                        <span
                                            aria-hidden="true"
                                            class="absolute top-1.5 right-1.5 size-2 rounded-full bg-rosa ring-2 ring-tarjeta"
                                        ></span>
                                    }
                                })
                            }}
                        </button>

                        <Show when=move || notif_abiertas.get()>
                            // Alto explícito: el `backdrop-blur` del encabezado hace que `fixed` se mida
                            // contra él y no contra la pantalla.
                            <div
                                class="fixed inset-x-0 top-0 z-20 h-dvh"
                                aria-hidden="true"
                                on:click=move |_| notif_abiertas.set(false)
                            ></div>
                            <div
                                role="region"
                                aria-label="Avisos de tu cuenta"
                                class="tarjeta-elevada absolute inset-x-4 top-14 z-30 overflow-hidden sm:inset-x-auto sm:top-full sm:right-0 sm:mt-2 sm:w-80"
                            >
                                <div class="flex items-center justify-between border-b border-divisor px-4 py-3">
                                    <span class="etq text-[10.5px]">"Notificaciones"</span>
                                    <button
                                        type="button"
                                        class="grid size-7 cursor-pointer place-items-center rounded-full text-debil hover:bg-n-50 hover:text-fuerte"
                                        aria-label="Cerrar notificaciones"
                                        on:click=move |_| notif_abiertas.set(false)
                                    >
                                        <Icono glifo=Glifo::Cerrar class="size-3.5"/>
                                    </button>
                                </div>
                                {move || {
                                    let avisos = sesion
                                        .usuario
                                        .get()
                                        .map(|u| u.avisos)
                                        .unwrap_or_default();
                                    if avisos.is_empty() {
                                        view! {
                                            <div class="grid justify-items-center gap-1.5 px-4 py-6 text-center">
                                                <p class="text-sm font-semibold text-fuerte">
                                                    "Todo al día"
                                                </p>
                                                <p class="text-xs text-debil">
                                                    "No tienes avisos pendientes en tu cuenta."
                                                </p>
                                            </div>
                                        }
                                        .into_any()
                                    } else {
                                        view! {
                                            <ul>
                                                {avisos
                                                    .into_iter()
                                                    .map(|aviso| {
                                                        let punto = match aviso.tono.as_str() {
                                                            "error" => "bg-error-punto",
                                                            "ok" => "bg-ok-punto",
                                                            "aviso" => "bg-aviso-punto",
                                                            _ => "bg-n-500",
                                                        };
                                                        let detalle_fmt = if let Some(iso) = aviso
                                                            .detalle
                                                            .strip_prefix("Llegada estimada: ")
                                                        {
                                                            format!(
                                                                "Llegada estimada: {}",
                                                                formato::fecha_dia_mes(iso)
                                                            )
                                                        } else if let Some(iso) = aviso
                                                            .detalle
                                                            .strip_prefix("Programado para ")
                                                        {
                                                            formato::cobro_relativo(iso)
                                                        } else {
                                                            aviso.detalle
                                                        };
                                                        view! {
                                                            <li class="border-t border-divisor first:border-t-0">
                                                                <A
                                                                    href=aviso.ruta
                                                                    attr:class="flex items-start gap-3 px-4 py-3 text-fuerte no-underline transition-colors hover:bg-fondo"
                                                                    on:click=move |_| notif_abiertas.set(false)
                                                                >
                                                                    <span
                                                                        aria-hidden="true"
                                                                        class=format!("mt-1.5 size-2 shrink-0 rounded-full {punto}")
                                                                    ></span>
                                                                    <div class="grid min-w-0 flex-1 gap-0.5">
                                                                        <span class="text-sm font-semibold text-fuerte">
                                                                            {aviso.titulo}
                                                                        </span>
                                                                        <span class="text-xs text-debil">
                                                                            {detalle_fmt}
                                                                        </span>
                                                                    </div>
                                                                    <Icono
                                                                        glifo=Glifo::ChevronDerecha
                                                                        class="mt-1 size-4 shrink-0 text-tenue"
                                                                    />
                                                                </A>
                                                            </li>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </ul>
                                        }
                                        .into_any()
                                    }
                                }}
                            </div>
                        </Show>
                    </div>

                    {move || {
                        let nombre = sesion
                            .usuario
                            .get()
                            .map(|u| u.nombre)
                            .unwrap_or_default();
                        let ini = formato::iniciales(&nombre);
                        view! {
                            <A
                                href="/portal/cuenta"
                                attr:class="ml-1 flex items-center gap-2.5 border-l border-divisor pl-2.5 text-[13.5px] font-semibold text-fuerte no-underline hover:text-marca"
                            >
                                <span
                                    class="grid size-8 place-items-center rounded-full bg-tinta text-xs font-bold text-blanco"
                                    aria-hidden="true"
                                >
                                    {ini}
                                </span>
                                <span class="hidden md:inline">{nombre}</span>
                            </A>
                        }
                    }}
                    <button
                        type="button"
                        class="grid size-9 cursor-pointer place-items-center rounded-full text-debil transition-colors hover:bg-n-50 hover:text-fuerte disabled:opacity-50"
                        aria-label="Salir de la demo"
                        title="Salir de la demo"
                        disabled=move || saliendo.get()
                        on:click=al_salir
                    >
                        <Icono glifo=Glifo::Salir class="size-[18px]"/>
                    </button>
                </div>
            </div>
            // En pantallas chicas el aviso no cabe en la barra: va en una franja propia, dentro del
            // encabezado fijo para que siga a la vista al desplazarse.
            <p class="franja-demo lg:hidden">{AVISO_DEMO}</p>
        </header>
    }
}
