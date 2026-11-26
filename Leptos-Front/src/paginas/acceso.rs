//! Entrada a la demo. No hay autenticación: se entra con un clic como la clienta ficticia.
//! Sin campos de RUT ni clave a propósito (PROYECTO.md §5, P1): una página que pide credenciales
//! sin dueño real es lo primero que se marca como phishing.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use crate::componentes::icono::{Glifo, Icono};
use crate::componentes::ui::{Banda, Fondo, Marca};
use crate::demo;
use crate::navegacion::RUTA_INICIO;

const PUEDES: &[&str] = &[
    "Seguir un pedido en camino y revisar tu historial de compras",
    "Descargar tus boletas",
    "Cambiar o cancelar tu suscripción Gratis, Premium o Ultra",
];

#[component]
pub fn Login() -> impl IntoView {
    let navegar = use_navigate();

    view! {
        <main class="flex min-h-dvh flex-col items-center justify-center px-4 py-10">
            <div class="grid w-full max-w-[460px] gap-5">
                <Banda fondo=Fondo::Profundo class="px-7 pt-7 pb-9">
                    <div class="grid gap-6">
                        <div class="flex items-center justify-between gap-3">
                            <Marca claro=true/>
                            <span class="rounded-full border border-brillo px-2.5 py-1 font-mono text-[10.5px] tracking-[0.14em] uppercase">
                                "Demo"
                            </span>
                        </div>
                        <div class="grid gap-2">
                            <span class="font-mono text-[11.5px] tracking-[0.16em] text-lavanda-clara uppercase">
                                "Portal de clientes"
                            </span>
                            <h1 class="titulo text-[36px] leading-[1.1]">"Entra a la demo"</h1>
                        </div>
                    </div>
                </Banda>

                <section class="tarjeta-elevada grid gap-6 p-6 sm:p-7">
                    <p class="text-[15px] text-debil">
                        "Recorre el portal como " <b class="font-semibold text-fuerte">{demo::NOMBRE}</b>
                        ", una clienta ficticia con plan " {demo::PLAN} ". No necesitas cuenta ni clave."
                    </p>

                    <ul class="grid gap-2.5 border-y border-divisor py-5 text-[15px]">
                        {PUEDES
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

                    <button
                        type="button"
                        class="btn btn-1 btn-block py-3 text-[15px]"
                        on:click=move |_| navegar(RUTA_INICIO, Default::default())
                    >
                        "Entrar como " {demo::NOMBRE_CORTO}
                        <Icono glifo=Glifo::ChevronDerecha class="size-4"/>
                    </button>
                </section>

                <p class="text-center font-mono text-xs text-debil">
                    "Proyecto de portafolio · todos los datos son ficticios"
                </p>
            </div>
        </main>
    }
}
