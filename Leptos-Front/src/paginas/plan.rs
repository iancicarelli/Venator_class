//! Sección "Plan": todo lo que el cliente consulta. Solo lectura.

use leptos::prelude::*;

use crate::componentes::icono::{Glifo, Icono};
use crate::componentes::ui::{Aviso, Dato, Encabezado, Etiqueta, IndiceSeccion, Tarjeta, Tono};
use crate::demo;
use crate::navegacion::PLAN;

#[component]
pub fn PlanIndice() -> impl IntoView {
    view! { <IndiceSeccion seccion=&PLAN detalle="Tu plan, tus servicios y tus documentos."/> }
}

#[component]
pub fn Boletas() -> impl IntoView {
    view! {
        <Encabezado
            titulo="Boletas y facturas"
            detalle="Tus documentos de los últimos meses."
            volver=&PLAN
        />

        <section class="rounded-2xl border border-line bg-raised">
            <ul class="divide-y divide-line">
                {demo::BOLETAS
                    .iter()
                    .map(|boleta| {
                        view! {
                            <li class="flex items-center gap-4 px-5 py-4 sm:px-6">
                                <span class="hidden size-10 shrink-0 items-center justify-center rounded-xl bg-secondary/15 text-secondary sm:flex">
                                    <Icono glifo=Glifo::Boleta/>
                                </span>
                                <div class="min-w-0 flex-1">
                                    <p class="font-semibold">{boleta.periodo}</p>
                                    <p class="text-sm text-muted">
                                        "Boleta N° " {boleta.folio} " · " {boleta.emision}
                                    </p>
                                </div>
                                <div class="flex flex-col items-end gap-1 sm:flex-row sm:items-center sm:gap-4">
                                    <p class="font-semibold tabular-nums">{boleta.monto}</p>
                                    {if boleta.pagada {
                                        view! { <Etiqueta texto="Pagada" tono=Tono::Exito/> }
                                    } else {
                                        view! { <Etiqueta texto="Pendiente" tono=Tono::Aviso/> }
                                    }}
                                </div>
                                <button type="button" class="btn btn-ghost px-3">
                                    <Icono glifo=Glifo::Descarga class="size-4"/>
                                    <span class="hidden sm:inline">"PDF"</span>
                                    <span class="sr-only">
                                        "Descargar boleta de " {boleta.periodo}
                                    </span>
                                </button>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </section>

        <div class="mt-4">
            <Aviso>
                "Los pagos pueden tardar hasta 48 horas hábiles en verse reflejados."
            </Aviso>
        </div>
    }
}

#[component]
pub fn Servicios() -> impl IntoView {
    view! {
        <Encabezado
            titulo="Servicios"
            detalle="Lo que tienes contratado con nosotros."
            volver=&PLAN
        />

        <div class="grid gap-4">
            {demo::SERVICIOS
                .iter()
                .map(|servicio| {
                    let glifo = if servicio.es_tv { Glifo::Tele } else { Glifo::Wifi };
                    view! {
                        <Tarjeta>
                            <div class="flex items-start gap-4">
                                <span class="flex size-11 shrink-0 items-center justify-center rounded-xl bg-secondary/15 text-secondary">
                                    <Icono glifo=glifo/>
                                </span>
                                <div class="min-w-0 flex-1">
                                    <div class="flex flex-wrap items-center gap-x-3 gap-y-1">
                                        <h2 class="text-lg font-bold">{servicio.nombre}</h2>
                                        <Etiqueta texto="Activo" tono=Tono::Exito/>
                                    </div>
                                    <p class="text-sm text-muted">{servicio.detalle}</p>
                                    <dl class="mt-4 grid gap-4 sm:grid-cols-3">
                                        <Dato etiqueta="Valor mensual" valor=servicio.precio/>
                                        <Dato etiqueta="Contratado el" valor=servicio.desde/>
                                        <Dato etiqueta="Dirección" valor=demo::DIRECCION/>
                                    </dl>
                                </div>
                            </div>
                        </Tarjeta>
                    }
                })
                .collect_view()}
        </div>
    }
}

#[component]
pub fn PlanActual() -> impl IntoView {
    view! {
        <Encabezado
            titulo="Plan actual"
            detalle="Velocidad, precio y condiciones de tu plan."
            volver=&PLAN
        />

        <div class="grid gap-4 md:grid-cols-[1.4fr_1fr]">
            <Tarjeta>
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <h2 class="text-3xl font-bold tracking-tight">{demo::PLAN_NOMBRE}</h2>
                    <Etiqueta texto="Activo" tono=Tono::Exito/>
                </div>

                <div class="mt-5 grid grid-cols-2 gap-3">
                    <div class="rounded-xl border border-line bg-surface p-4">
                        <p class="text-xs font-semibold tracking-wide text-muted uppercase">
                            "Bajada"
                        </p>
                        <p class="mt-1 text-2xl font-bold tabular-nums">{demo::PLAN_BAJADA}</p>
                    </div>
                    <div class="rounded-xl border border-line bg-surface p-4">
                        <p class="text-xs font-semibold tracking-wide text-muted uppercase">
                            "Subida"
                        </p>
                        <p class="mt-1 text-2xl font-bold tabular-nums">{demo::PLAN_SUBIDA}</p>
                    </div>
                </div>

                <h3 class="mt-6 text-sm font-semibold text-muted">"Tu plan incluye"</h3>
                <ul class="mt-3 grid gap-2.5">
                    {demo::PLAN_INCLUYE
                        .iter()
                        .map(|item| {
                            view! {
                                <li class="flex items-center gap-2.5">
                                    <Icono glifo=Glifo::Check class="size-4 text-success"/>
                                    {*item}
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </Tarjeta>

            <Tarjeta>
                <p class="text-sm font-semibold text-muted">"Valor mensual"</p>
                <p class="mt-1 text-3xl font-bold tracking-tight tabular-nums">
                    {demo::PLAN_PRECIO}
                </p>
                <dl class="mt-5 grid gap-4 border-t border-line pt-5">
                    <Dato etiqueta="Contratado el" valor=demo::PLAN_DESDE/>
                    <Dato etiqueta="Dirección de instalación" valor=demo::DIRECCION/>
                    <Dato etiqueta="N° de cliente" valor=demo::NUMERO_CLIENTE/>
                </dl>
            </Tarjeta>
        </div>
    }
}

#[component]
pub fn Consumo() -> impl IntoView {
    // Cada barra se dibuja contra el mes de mayor tráfico, no contra un tope: el plan no tiene
    // límite de datos.
    let maximo = demo::CONSUMO_MESES.iter().map(|m| m.gigas).max().unwrap_or(1);

    view! {
        <Encabezado
            titulo="Consumo"
            detalle="Cuánto has navegado con tu conexión."
            volver=&PLAN
        />

        <div class="grid gap-4 md:grid-cols-2">
            <Tarjeta>
                <p class="text-sm font-semibold text-muted">"Descarga este mes"</p>
                <p class="mt-1 text-3xl font-bold tracking-tight tabular-nums">
                    {demo::CONSUMO_BAJADA}
                </p>
            </Tarjeta>
            <Tarjeta>
                <p class="text-sm font-semibold text-muted">"Subida este mes"</p>
                <p class="mt-1 text-3xl font-bold tracking-tight tabular-nums">
                    {demo::CONSUMO_SUBIDA}
                </p>
            </Tarjeta>
        </div>

        <div class="mt-4">
            <Tarjeta>
                <h2 class="font-bold">"Últimos 6 meses"</h2>
                <ul class="mt-4 grid gap-4">
                    {demo::CONSUMO_MESES
                        .iter()
                        .map(|mes| {
                            let ancho = format!("{}%", mes.gigas * 100 / maximo);
                            view! {
                                <li>
                                    <div class="flex items-baseline justify-between gap-3 text-sm">
                                        <span class="font-medium">{mes.mes}</span>
                                        <span class="text-muted tabular-nums">
                                            {mes.gigas} " GB"
                                        </span>
                                    </div>
                                    <div class="mt-1.5 h-2 rounded-full bg-track">
                                        <div
                                            class="h-full rounded-full bg-secondary"
                                            style:width=ancho
                                        ></div>
                                    </div>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </Tarjeta>
        </div>

        <div class="mt-4">
            <Aviso>"Tu plan no tiene límite de datos: el consumo es solo informativo."</Aviso>
        </div>
    }
}
