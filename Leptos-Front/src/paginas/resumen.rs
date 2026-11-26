use leptos::prelude::*;
use leptos_router::components::A;

use crate::componentes::icono::{Glifo, Icono};
use crate::componentes::ui::{Etiqueta, Tarjeta, Tono};
use crate::demo;

const ENLACE: &str = "mt-4 inline-flex items-center gap-1 text-sm font-semibold text-secondary no-underline hover:underline";

/// Lo primero que ve el cliente al entrar: quién es y qué plan tiene, en una sola tarjeta.
/// Debajo, las tres respuestas que más se buscan (cuánto debo, mi última boleta, si hay servicio).
#[component]
pub fn Resumen() -> impl IntoView {
    view! {
        <section class="rounded-2xl border border-line bg-raised shadow-card md:grid md:grid-cols-[1fr_1.15fr]">
            // Quién
            <div class="flex items-center gap-4 p-6 sm:p-8">
                <span
                    class="flex size-16 shrink-0 items-center justify-center rounded-full bg-secondary/15 text-xl font-bold text-secondary"
                    aria-hidden="true"
                >
                    {demo::INICIALES}
                </span>
                <div class="min-w-0">
                    <p class="text-sm text-muted">"Hola,"</p>
                    <h1 class="text-2xl font-bold tracking-tight sm:text-3xl">{demo::NOMBRE}</h1>
                    <p class="mt-1 text-sm text-muted">
                        <span class="whitespace-nowrap">"Cliente N° " {demo::NUMERO_CLIENTE}</span>
                        " · "
                        <span class="whitespace-nowrap">"RUT " {demo::RUT}</span>
                    </p>
                </div>
            </div>

            // Qué plan
            <div class="border-t border-line p-6 sm:p-8 md:border-t-0 md:border-l">
                <div class="flex items-center justify-between gap-3">
                    <p class="text-xs font-bold tracking-[0.14em] text-secondary uppercase">
                        "Tu plan contratado"
                    </p>
                    <Etiqueta texto="Activo" tono=Tono::Exito/>
                </div>

                <div class="mt-3 flex flex-wrap items-end justify-between gap-x-6 gap-y-2">
                    <p class="text-3xl font-bold tracking-tight">{demo::PLAN_NOMBRE}</p>
                    <p class="text-muted">
                        <span class="text-xl font-bold text-ink">{demo::PLAN_PRECIO}</span>
                        " / mes"
                    </p>
                </div>

                <p class="mt-2 text-sm text-muted">
                    {demo::PLAN_BAJADA} " de bajada · " {demo::PLAN_SUBIDA} " de subida"
                </p>
                <p class="mt-1 flex items-center gap-1.5 text-sm text-muted">
                    <Icono glifo=Glifo::Ubicacion class="size-4"/>
                    {demo::DIRECCION}
                </p>

                <div class="mt-5 flex flex-wrap gap-3">
                    <A href="/portal/plan/actual" attr:class="btn btn-primary">
                        "Ver mi plan"
                    </A>
                    <A href="/portal/plan/boletas" attr:class="btn btn-ghost">
                        "Boletas y facturas"
                    </A>
                </div>
            </div>
        </section>

        <div class="mt-4 grid gap-4 md:grid-cols-3">
            <Tarjeta>
                <div class="flex items-center justify-between gap-3">
                    <h2 class="text-sm font-semibold text-muted">"Próximo pago"</h2>
                    <Etiqueta texto="Pendiente" tono=Tono::Aviso/>
                </div>
                <p class="mt-2 text-2xl font-bold tracking-tight">{demo::PROXIMO_PAGO_MONTO}</p>
                <p class="text-sm text-muted">"Vence el " {demo::PROXIMO_PAGO_VENCE}</p>
                <A href="/portal/plan/boletas" attr:class=ENLACE>
                    "Ver detalle"
                    <Icono glifo=Glifo::ChevronDerecha class="size-4"/>
                </A>
            </Tarjeta>

            <Tarjeta>
                <h2 class="text-sm font-semibold text-muted">"Última boleta"</h2>
                <p class="mt-2 text-2xl font-bold tracking-tight">{demo::BOLETAS[0].periodo}</p>
                <p class="text-sm text-muted">
                    "N° " {demo::BOLETAS[0].folio} " · emitida el " {demo::BOLETAS[0].emision}
                </p>
                <A href="/portal/plan/boletas" attr:class=ENLACE>
                    "Descargar"
                    <Icono glifo=Glifo::Descarga class="size-4"/>
                </A>
            </Tarjeta>

            <Tarjeta>
                <div class="flex items-center justify-between gap-3">
                    <h2 class="text-sm font-semibold text-muted">"Tu conexión"</h2>
                    <Etiqueta texto="En línea" tono=Tono::Exito/>
                </div>
                <p class="mt-2 text-2xl font-bold tracking-tight">"Sin problemas"</p>
                <p class="text-sm text-muted">"Router " {demo::ROUTER_MODELO}</p>
                <A href="/portal/autogestion" attr:class=ENLACE>
                    "Autogestión"
                    <Icono glifo=Glifo::ChevronDerecha class="size-4"/>
                </A>
            </Tarjeta>
        </div>

        <p class="mt-6 text-center text-xs text-muted">
            "Información actualizada al " {demo::ACTUALIZADO}
        </p>
    }
}
