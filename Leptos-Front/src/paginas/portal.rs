use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::Outlet;
use leptos_router::hooks::use_navigate;
use leptos_router::NavigateOptions;

use crate::api::{self, ErrorCliente, tipos::UsuarioSesion};
use crate::componentes::icono::{Glifo, Icono};
use crate::componentes::marco::{BarraLateral, BarraSuperior, MenuAbierto};
use crate::componentes::ui::{
    Cargando, ContenedorToasts, ContextoToast, ErrorBloque, Modal,
};

/// Sesión demo activa compartida por contexto con el marco y todas las páginas del portal.
#[derive(Clone, Copy)]
pub struct ContextoSesion {
    pub usuario: RwSignal<Option<UsuarioSesion>>,
    pub recargar: Callback<()>,
}

/// Control del modal "Acerca de la demo / Ayuda", compartido entre `BarraSuperior` e `Inicio`.
#[derive(Clone, Copy)]
pub struct ContextoAyuda(pub RwSignal<bool>);

const QUE_PROBAR: &[&str] = &[
    "Seguir pedidos en curso y ver el detalle con productos, totales y boleta asociada",
    "Cambiar de plan (Gratis / Premium / Ultra), cancelar o reactivar la suscripción",
    "Descargar boletas en PDF de demostración, exportar CSV y reintentar cobros rechazados",
    "Editar datos personales, direcciones de despacho, preferencias y tarjetas ficticias",
];

/// Marco de todas las páginas del portal. Verifica la sesión asíncronamente contra
/// `GET /api/portal/demo/yo`: muestra carga mientras resuelve, redirige a `/` en `401`, y monta
/// las barras una vez que la sesión está confirmada.
#[component]
pub fn MarcoPortal() -> impl IntoView {
    let navegar = use_navigate();
    let menu_abierto = RwSignal::new(false);
    let ayuda_abierta = RwSignal::new(false);
    let usuario = RwSignal::new(None::<UsuarioSesion>);
    let intento = RwSignal::new(0_u32);
    let version_demo = RwSignal::new(0_u32);
    let toasts = ContextoToast::nuevo();

    provide_context(MenuAbierto(menu_abierto));
    provide_context(ContextoAyuda(ayuda_abierta));
    provide_context(toasts);
    provide_context(ContextoSesion {
        usuario,
        recargar: Callback::new(move |_| intento.update(|n| *n += 1)),
    });

    let recurso = LocalResource::new(move || {
        let _ = intento.get();
        async move { api::obtener_yo().await }
    });

    let nav_efecto = navegar.clone();
    Effect::new(move |_| match recurso.get() {
        Some(Ok(u)) => usuario.set(Some(u)),
        Some(Err(ErrorCliente::SinSesion)) => {
            usuario.set(None);
            nav_efecto(
                "/",
                NavigateOptions {
                    replace: true,
                    ..Default::default()
                },
            );
        }
        _ => {}
    });

    let reintentar = Callback::new(move |_| intento.update(|n| *n += 1));

    let reiniciando = RwSignal::new(false);
    let nav_reset = navegar.clone();
    let reiniciar_sesion = Callback::new(move |_: ()| {
        if reiniciando.get_untracked() {
            return;
        }
        reiniciando.set(true);
        let nav = nav_reset.clone();
        spawn_local(async move {
            let res = api::reiniciar_demo().await;
            reiniciando.set(false);
            match res {
                Ok(nuevo_usuario) => {
                    usuario.set(Some(nuevo_usuario));
                    ayuda_abierta.set(false);
                    version_demo.update(|n| *n += 1);
                    toasts.ok("Datos de tu sesión demo reiniciados a la plantilla original.");
                }
                Err(ErrorCliente::SinSesion) => {
                    ayuda_abierta.set(false);
                    usuario.set(None);
                    nav(
                        "/",
                        NavigateOptions {
                            replace: true,
                            ..Default::default()
                        },
                    );
                }
                Err(err) => toasts.error(err.to_string()),
            }
        });
    });

    let cerrar_ayuda = Callback::new(move |_| {
        if !reiniciando.get_untracked() {
            ayuda_abierta.set(false);
        }
    });
    let ayuda_signal = Signal::derive(move || ayuda_abierta.get());

    view! {
        {move || {
            if usuario.get().is_some() {
                return view! {
                    <BarraSuperior/>
                    <BarraLateral/>
                    <main class="mx-auto w-full max-w-6xl px-4 pt-6 pb-16 sm:px-7 lg:pt-8">
                        {move || {
                            let _ = version_demo.get();
                            view! { <Outlet/> }
                        }}
                    </main>
                    <ContenedorToasts/>
                    <Modal
                        abierto=ayuda_signal
                        titulo="Acerca de esta demo"
                        al_cerrar=cerrar_ayuda
                    >
                        <div class="grid gap-4">
                            <p class="text-sm text-debil">
                                "Venator es un portal de clientes de portafolio escrito de punta a punta en Rust (Leptos + axum + SeaORM + PostgreSQL). Tu sesión trabaja sobre una copia aislada: puedes editar sin afectar a otros visitantes."
                            </p>

                            <div class="grid gap-2 rounded-2xl border border-borde bg-fondo p-4">
                                <span class="etq text-[10.5px]">"Qué puedes probar"</span>
                                <ul class="grid gap-2 text-sm text-fuerte">
                                    {QUE_PROBAR
                                        .iter()
                                        .map(|item| {
                                            view! {
                                                <li class="flex items-start gap-2.5">
                                                    <Icono glifo=Glifo::Check class="mt-0.5 size-4 text-ok"/>
                                                    <span>{*item}</span>
                                                </li>
                                            }
                                        })
                                        .collect_view()}
                                </ul>
                            </div>

                            <div class="flex flex-wrap items-center justify-between gap-3 border-t border-divisor pt-3">
                                <a
                                    href="/api/openapi.json"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="btn btn-3 btn-sm text-marca"
                                >
                                    "Ver contrato OpenAPI"
                                    <Icono glifo=Glifo::ChevronDerecha class="size-4"/>
                                </a>
                                <button
                                    type="button"
                                    class="btn btn-1 btn-sm disabled:opacity-60"
                                    disabled=move || reiniciando.get()
                                    on:click=move |_| reiniciar_sesion.run(())
                                >
                                    {move || {
                                        if reiniciando.get() {
                                            "Reiniciando…"
                                        } else {
                                            "Reiniciar datos de mi demo"
                                        }
                                    }}
                                </button>
                            </div>
                        </div>
                    </Modal>
                }
                .into_any();
            }
            match recurso.get() {
                None => {
                    view! {
                        <main class="flex min-h-dvh items-center justify-center px-4 py-10">
                            <Cargando mensaje="Cargando tu portal…"/>
                        </main>
                    }
                    .into_any()
                }
                Some(Err(ErrorCliente::SinSesion)) => {
                    view! {
                        <main class="flex min-h-dvh items-center justify-center px-4 py-10">
                            <Cargando mensaje="Volviendo al acceso…"/>
                        </main>
                    }
                    .into_any()
                }
                Some(Err(err)) => {
                    view! {
                        <main class="flex min-h-dvh items-center justify-center px-4 py-10">
                            <ErrorBloque mensaje=err.to_string() al_reintentar=reintentar/>
                        </main>
                    }
                    .into_any()
                }
                Some(Ok(_)) => {
                    view! {
                        <main class="flex min-h-dvh items-center justify-center px-4 py-10">
                            <Cargando mensaje="Cargando tu portal…"/>
                        </main>
                    }
                    .into_any()
                }
            }
        }}
    }
}
