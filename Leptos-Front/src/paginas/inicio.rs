use leptos::prelude::*;
use leptos_router::components::A;

use crate::componentes::icono::{Glifo, Icono};
use crate::componentes::ui::{Banda, Fondo, Insignia, Metrica, Tono};
use crate::demo;

/// Distribución en embudo ("triángulo invertido"): arriba lo más grande y ancho, y cada bloque
/// siguiente un poco más angosto y centrado, hasta terminar en una sola acción al centro. El ojo
/// baja por el medio de la pantalla.
#[component]
pub fn Inicio() -> impl IntoView {
    view! {
        <div class="grid gap-7">
            <Bienvenida/>

            <div class="grid gap-4 md:grid-cols-3">
                <Metrica etiqueta="Próximo cobro" valor=demo::POR_PAGAR>
                    <Insignia texto="12 dic" tono=Tono::Aviso/>
                    <span>{demo::MEDIO_DE_PAGO}</span>
                </Metrica>
                <Metrica etiqueta="Compras 2026" valor=demo::COMPRADO_ANUAL>
                    <span>{demo::PEDIDOS_ANUALES}</span>
                </Metrica>
                <Metrica etiqueta="Ahorro con Premium" valor=demo::AHORRO_ANUAL>
                    <span>"Descuentos y despachos gratis"</span>
                </Metrica>
            </div>

            <div class="mx-auto grid w-full max-w-5xl gap-4 lg:grid-cols-[minmax(0,1.35fr)_minmax(0,1fr)]">
                <ComprasRecientes/>
                <TuPlan/>
            </div>

            <div class="mx-auto w-full max-w-3xl">
                <PromoUltra/>
            </div>

            <div class="mx-auto grid max-w-md justify-items-center gap-3 pt-2 text-center">
                <span class="etq">"¿Algo no cuadra?"</span>
                <p class="text-[15px] text-debil">
                    "Si un pedido o una boleta no está como esperabas, te ayudamos a revisarlo."
                </p>
                <button type="button" class="btn btn-2 btn-sm">
                    <Icono glifo=Glifo::Ayuda class="size-4"/>
                    "Centro de ayuda"
                </button>
            </div>
        </div>
    }
}

/// La banda principal: saludo, el pedido que viene en camino y su seguimiento.
#[component]
fn Bienvenida() -> impl IntoView {
    view! {
        <Banda fondo=Fondo::Profundo class="px-6 py-8 sm:px-10 sm:py-10">
            // Sticker decorativo, al estilo de las etiquetas de Blank Inside.
            <span
                aria-hidden="true"
                class="absolute top-5 right-5 hidden size-20 rotate-12 place-items-center rounded-full bg-rosa text-center font-mono text-[10px] leading-tight font-semibold tracking-[0.12em] text-blanco uppercase shadow-media sm:grid"
            >
                "Cliente" <br/> "Premium"
            </span>

            <div class="grid gap-8 lg:grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)] lg:items-end">
                <div class="grid content-start gap-4">
                    <span class="font-mono text-[11.5px] tracking-[0.16em] text-lavanda-clara uppercase">
                        "Pedido " {demo::EN_CAMINO_NUMERO} " · en camino"
                    </span>
                    <h1 class="titulo text-[34px] leading-[1.1] sm:text-[44px]">
                        "Hola, " {demo::NOMBRE_CORTO} ". Tu pedido llega el " {demo::EN_CAMINO_LLEGA} "."
                    </h1>
                    <p class="max-w-[52ch] text-[15px] text-lavanda-clara">
                        {demo::EN_CAMINO_PRODUCTOS.join(" · ")} " — " {demo::EN_CAMINO_TOTAL}
                    </p>
                    <div class="flex flex-wrap gap-2 pt-1">
                        <A href="/portal/pedidos" attr:class="btn btn-inverso">
                            <Icono glifo=Glifo::Camion class="size-4"/>
                            "Ver seguimiento"
                        </A>
                        <A href="/portal/pedidos" attr:class="btn btn-claro">
                            "Mis pedidos"
                        </A>
                    </div>
                </div>

                // Seguimiento en vertical sobre un panel translúcido.
                <ol class="grid gap-0 rounded-2xl border border-brillo bg-brillo p-5 backdrop-blur-sm">
                    {demo::EN_CAMINO_PASOS
                        .iter()
                        .enumerate()
                        .map(|(i, paso)| {
                            let actual = paso.hecho
                                && demo::EN_CAMINO_PASOS.get(i + 1).is_none_or(|sig| !sig.hecho);
                            let ultimo = i + 1 == demo::EN_CAMINO_PASOS.len();
                            view! {
                                <li class="relative grid grid-cols-[20px_minmax(0,1fr)_auto] items-start gap-3 pb-4 last:pb-0">
                                    {(!ultimo)
                                        .then(|| {
                                            view! {
                                                <span
                                                    aria-hidden="true"
                                                    class="absolute top-4 bottom-0 left-[9px] w-0.5"
                                                    class=("bg-blanco", paso.hecho)
                                                    class=("bg-brillo", !paso.hecho)
                                                ></span>
                                            }
                                        })}
                                    <span
                                        aria-hidden="true"
                                        class="relative mt-0.5 size-[14px] justify-self-center rounded-full border-2"
                                        class=("border-blanco", paso.hecho)
                                        class=("bg-blanco", paso.hecho)
                                        class=("border-lavanda-clara", !paso.hecho)
                                        class=("ring-4", actual)
                                        class=("ring-lavanda", actual)
                                    ></span>
                                    <span
                                        class="text-sm"
                                        class=("font-semibold", paso.hecho)
                                        class=("text-lavanda-clara", !paso.hecho)
                                    >
                                        {paso.titulo}
                                    </span>
                                    <span class="font-mono text-[11px] text-lavanda-clara">
                                        {paso.fecha}
                                    </span>
                                </li>
                            }
                        })
                        .collect_view()}
                </ol>
            </div>
        </Banda>
    }
}

#[component]
fn TuPlan() -> impl IntoView {
    view! {
        <section class="tarjeta elevable grid content-start gap-4 p-5 sm:p-6">
            <div class="grid gap-1">
                <span class="etq">"Tu suscripción"</span>
                <div class="flex items-baseline justify-between gap-3">
                    <h2 class="titulo text-[30px]">{demo::PLAN}</h2>
                    <span class="cifras text-sm text-debil">
                        <b class="text-fuerte">{demo::PLAN_PRECIO}</b>
                        " / mes"
                    </span>
                </div>
                <p class="text-[13px] text-debil">"Se renueva el " {demo::PLAN_RENUEVA}</p>
            </div>
            <ul class="grid gap-2 text-sm">
                {demo::PLAN_BENEFICIOS
                    .iter()
                    .map(|beneficio| {
                        view! {
                            <li class="flex items-start gap-2.5">
                                <Icono glifo=Glifo::Check class="mt-0.5 size-4 text-ok"/>
                                {*beneficio}
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
            <A href="/portal/suscripcion" attr:class="btn btn-2 btn-sm justify-self-start">
                "Comparar planes"
            </A>
        </section>
    }
}

/// Lista con celdas combinadas: producto + número + fecha en una; total + estado en otra.
#[component]
fn ComprasRecientes() -> impl IntoView {
    view! {
        <section class="tarjeta-elevada overflow-hidden">
            <div class="flex items-center justify-between gap-3 border-b border-divisor px-5 py-4">
                <h2 class="text-base font-semibold">"Compras recientes"</h2>
                <A href="/portal/pedidos" attr:class="btn btn-3 btn-sm text-marca">
                    "Ver todos"
                    <Icono glifo=Glifo::ChevronDerecha class="size-4"/>
                </A>
            </div>
            <ul>
                {demo::PEDIDOS_RECIENTES
                    .iter()
                    .map(|pedido| {
                        view! {
                            <li class="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-5 border-t border-divisor px-5 py-3.5 first:border-t-0 hover:bg-fondo">
                                <div class="grid min-w-0 gap-0.5">
                                    <span class="truncate text-[14.5px] font-semibold">
                                        {pedido.resumen}
                                    </span>
                                    <span class="truncate font-mono text-xs text-debil">
                                        {pedido.numero} " · " {pedido.fecha}
                                    </span>
                                </div>
                                <div class="grid justify-items-end gap-1">
                                    <span class="cifras text-base font-bold">{pedido.total}</span>
                                    <Insignia texto=pedido.estado tono=pedido.tono/>
                                </div>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </section>
    }
}

/// Banner promocional de la banda media. Se puede cerrar; vuelve al recargar la página.
#[component]
fn PromoUltra() -> impl IntoView {
    let (visible, set_visible) = signal(true);

    view! {
        <Show when=move || visible.get()>
            <Banda fondo=Fondo::Medio class="px-6 py-6 sm:px-8">
                <button
                    type="button"
                    class="absolute top-3 right-3 grid size-8 cursor-pointer place-items-center rounded-full text-blanco/80 hover:bg-brillo hover:text-blanco"
                    aria-label="Cerrar promoción"
                    on:click=move |_| set_visible.set(false)
                >
                    <Icono glifo=Glifo::Cerrar class="size-4"/>
                </button>
                <div class="flex flex-col items-start gap-4 pr-8 sm:flex-row sm:items-center sm:gap-5">
                    <span class="grid size-12 shrink-0 place-items-center rounded-2xl bg-brillo">
                        <Icono glifo=Glifo::Chispa class="size-6"/>
                    </span>
                    <div class="grid min-w-0 gap-1 sm:flex-1">
                        <span class="font-mono text-[11px] tracking-[0.16em] uppercase opacity-85">
                            "Plan " {demo::PLAN_SIGUIENTE} " · " {demo::PLAN_SIGUIENTE_PRECIO} " / mes"
                        </span>
                        <p class="titulo text-[22px] leading-snug">{demo::PLAN_SIGUIENTE_GANCHO}</p>
                    </div>
                    <A href="/portal/suscripcion" attr:class="btn btn-inverso">
                        "Conocer " {demo::PLAN_SIGUIENTE}
                    </A>
                </div>
            </Banda>
        </Show>
    }
}
