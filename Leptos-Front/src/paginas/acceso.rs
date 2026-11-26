//! Pantallas sin sesión: login y el flujo de activar / recuperar (`03-autenticacion.md`).
//! Solo visual: los formularios no validan ni llaman a nada, solo navegan.

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;

use crate::componentes::icono::{Glifo, Icono};
use crate::componentes::ui::{Aviso, Campo, Marca};
use crate::navegacion::RUTA_RESUMEN;

const ENLACE: &str = "font-semibold text-secondary no-underline hover:underline";

/// Tarjeta centrada con la marca arriba. Sin barra de navegación: desde acá no hay a dónde ir
/// hasta tener sesión.
#[component]
fn MarcoAcceso(titulo: &'static str, detalle: &'static str, children: Children) -> impl IntoView {
    view! {
        <main class="flex min-h-dvh flex-col items-center justify-center px-4 py-10">
            <div class="w-full max-w-md">
                <div class="mb-6 flex flex-col items-center gap-2">
                    <Marca/>
                    <p class="text-xs font-bold tracking-[0.14em] text-secondary uppercase">
                        "Portal Clientes"
                    </p>
                </div>

                <section class="rounded-2xl border border-line bg-raised p-6 shadow-card sm:p-8">
                    <h1 class="text-2xl font-bold tracking-tight">{titulo}</h1>
                    <p class="mt-1 text-sm text-muted">{detalle}</p>
                    <div class="mt-6">{children()}</div>
                </section>

                <p class="mt-6 text-center text-sm text-muted">
                    "Demo de portafolio: todos los datos son ficticios."
                </p>
            </div>
        </main>
    }
}

#[component]
pub fn Login() -> impl IntoView {
    let navegar = use_navigate();

    view! {
        <MarcoAcceso titulo="Ingresa a tu cuenta" detalle="Usa el RUT del titular del servicio.">
            <form
                class="flex flex-col gap-4"
                on:submit=move |ev| {
                    ev.prevent_default();
                    navegar(RUTA_RESUMEN, Default::default());
                }
            >
                <Campo id="rut" etiqueta="RUT" placeholder="12.345.678-5" autocompletar="username"/>
                <Campo
                    id="clave"
                    etiqueta="Clave"
                    tipo="password"
                    autocompletar="current-password"
                />
                <div class="text-right text-sm">
                    <A href="/recuperar" attr:class=ENLACE>
                        "Olvidé mi clave"
                    </A>
                </div>
                <button type="submit" class="btn btn-primary btn-block">
                    "Ingresar"
                </button>
            </form>

            <p class="mt-6 border-t border-line pt-5 text-center text-sm text-muted">
                "¿Primera vez en el portal? "
                <A href="/activar" attr:class=ENLACE>
                    "Activa tu cuenta"
                </A>
            </p>
        </MarcoAcceso>
    }
}

#[component]
pub fn Activar() -> impl IntoView {
    view! {
        <FlujoCodigo
            titulo="Activa tu cuenta"
            detalle="Solo necesitas el RUT del titular y acceso al correo registrado."
            accion_final="Crear clave e ingresar"
        />
    }
}

#[component]
pub fn Recuperar() -> impl IntoView {
    view! {
        <FlujoCodigo
            titulo="Recupera tu clave"
            detalle="Te enviaremos un código al correo registrado en tu cuenta."
            accion_final="Guardar clave e ingresar"
        />
    }
}

/// Activar y recuperar son el mismo flujo de tres pasos: RUT → código → clave nueva.
/// El paso es estado local de la pantalla y no una ruta: no tiene sentido llegar al paso 3 por URL.
#[component]
fn FlujoCodigo(
    titulo: &'static str,
    detalle: &'static str,
    accion_final: &'static str,
) -> impl IntoView {
    let (paso, set_paso) = signal(1u8);
    let navegar = use_navigate();

    view! {
        <MarcoAcceso titulo=titulo detalle=detalle>
            <div class="mb-6">
                <p class="text-xs font-semibold text-muted">
                    {move || format!("Paso {} de 3", paso.get())}
                </p>
                <div class="mt-2 grid grid-cols-3 gap-1.5" aria-hidden="true">
                    {(1..=3u8)
                        .map(|n| {
                            view! {
                                <span
                                    class="h-1.5 rounded-full transition-colors duration-200"
                                    class=("bg-secondary", move || paso.get() >= n)
                                    class=("bg-track", move || paso.get() < n)
                                ></span>
                            }
                        })
                        .collect_view()}
                </div>
            </div>

            <form
                class="flex flex-col gap-4"
                on:submit=move |ev| {
                    ev.prevent_default();
                    if paso.get() < 3 {
                        set_paso.update(|p| *p += 1);
                    } else {
                        navegar(RUTA_RESUMEN, Default::default());
                    }
                }
            >
                {move || match paso.get() {
                    1 => {
                        view! {
                            <Campo id="rut" etiqueta="RUT del titular" placeholder="12.345.678-5"/>
                            <button type="submit" class="btn btn-primary btn-block">
                                "Enviar código"
                            </button>
                        }
                            .into_any()
                    }
                    2 => {
                        view! {
                            <Aviso>
                                "Si el RUT tiene una cuenta asociada, enviamos un código de 6 dígitos al correo registrado. Vence en 10 minutos."
                            </Aviso>
                            <Campo
                                id="codigo"
                                etiqueta="Código de verificación"
                                placeholder="000000"
                                autocompletar="one-time-code"
                            />
                            <button type="submit" class="btn btn-primary btn-block">
                                "Verificar código"
                            </button>
                            <button type="button" class="btn btn-ghost btn-block">
                                "Reenviar código"
                            </button>
                        }
                            .into_any()
                    }
                    _ => {
                        view! {
                            <Campo
                                id="clave-nueva"
                                etiqueta="Clave nueva"
                                tipo="password"
                                ayuda="Mínimo 8 caracteres."
                                autocompletar="new-password"
                            />
                            <Campo
                                id="clave-repetir"
                                etiqueta="Repite la clave"
                                tipo="password"
                                autocompletar="new-password"
                            />
                            <button type="submit" class="btn btn-primary btn-block">
                                {accion_final}
                            </button>
                        }
                            .into_any()
                    }
                }}
            </form>

            <p class="mt-6 border-t border-line pt-5 text-center text-sm">
                <A href="/" attr:class=format!("inline-flex items-center gap-1.5 {ENLACE}")>
                    <Icono glifo=Glifo::FlechaIzquierda class="size-4"/>
                    "Volver a ingresar"
                </A>
            </p>
        </MarcoAcceso>
    }
}
