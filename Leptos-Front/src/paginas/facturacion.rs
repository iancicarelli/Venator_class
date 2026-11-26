use leptos::prelude::*;

use crate::componentes::icono::{Glifo, Icono};
use crate::componentes::ui::{Banda, Fondo, Insignia, Metrica, Tono};
use crate::demo;

#[derive(Clone, Copy, PartialEq)]
enum Filtro {
    Todas,
    Pendientes,
    Pagadas,
}

impl Filtro {
    fn deja_pasar(self, tono: Tono) -> bool {
        match self {
            Filtro::Todas => true,
            Filtro::Pendientes => matches!(tono, Tono::Aviso | Tono::Error),
            Filtro::Pagadas => matches!(tono, Tono::Ok),
        }
    }
}

/// Boletas, cobros de la suscripción y medios de pago. La descarga todavía no genera el PDF: llega
/// en la etapa de funcionalidades.
#[component]
pub fn Facturacion() -> impl IntoView {
    let (filtro, set_filtro) = signal(Filtro::Todas);

    view! {
        // Embudo: banda ancha → métricas → lista centrada → nota al centro.
        <div class="grid gap-7">
            <Banda fondo=Fondo::Profundo class="px-6 py-8 sm:px-10">
                <div class="grid max-w-2xl gap-3">
                    <span class="font-mono text-[11.5px] tracking-[0.16em] text-lavanda-clara uppercase">
                        "Mi compra · Facturación"
                    </span>
                    <h1 class="titulo text-[34px] leading-[1.1] sm:text-[42px]">
                        "Tus boletas, siempre a mano"
                    </h1>
                    <p class="text-[15px] text-lavanda-clara">
                        "Descarga cada boleta, revisa los cobros de tu suscripción y elige con qué pagas."
                    </p>
                    <div class="flex flex-wrap gap-2 pt-1">
                        <button type="button" class="btn btn-inverso">
                            <Icono glifo=Glifo::Descarga class="size-4"/>
                            "Descargar boletas 2026"
                        </button>
                        <button type="button" class="btn btn-claro">
                            <Icono glifo=Glifo::Tarjeta class="size-4"/>
                            "Medios de pago"
                        </button>
                    </div>
                </div>
            </Banda>

            <div class="grid gap-4 md:grid-cols-3">
                <Metrica etiqueta="Por pagar" valor=demo::POR_PAGAR>
                    <Insignia texto=demo::POR_PAGAR_CUANDO tono=Tono::Aviso/>
                </Metrica>
                <Metrica etiqueta="Comprado en 2026" valor=demo::COMPRADO_ANUAL>
                    <span>{demo::PEDIDOS_ANUALES} " · todo pagado"</span>
                </Metrica>
                <Metrica etiqueta="Medio de pago" valor=demo::MEDIO_DE_PAGO>
                    <span>"Predeterminado para la suscripción"</span>
                </Metrica>
            </div>

            <section class="tarjeta-elevada mx-auto w-full max-w-5xl overflow-hidden">
                <div class="flex flex-wrap items-center justify-between gap-3 border-b border-divisor px-5 py-4">
                    <h2 class="text-base font-semibold">"Boletas"</h2>
                    <div class="flex gap-1 rounded-full bg-n-50 p-[3px]" role="group" aria-label="Filtrar boletas">
                        {[(Filtro::Todas, "Todas"), (Filtro::Pendientes, "Pendientes"), (Filtro::Pagadas, "Pagadas")]
                            .into_iter()
                            .map(|(opcion, texto)| {
                                view! {
                                    <button
                                        type="button"
                                        class="cursor-pointer rounded-full px-3 py-[5px] text-[12.5px] font-semibold text-debil transition-colors aria-pressed:bg-tarjeta aria-pressed:text-fuerte aria-pressed:shadow-boton"
                                        aria-pressed=move || (filtro.get() == opcion).to_string()
                                        on:click=move |_| set_filtro.set(opcion)
                                    >
                                        {texto}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>

                <ul>
                    {demo::BOLETAS
                        .iter()
                        .enumerate()
                        .map(|(i, boleta)| {
                            // Un solo primario: la boleta más reciente. El resto, secundario.
                            let clase_descarga = if i == 0 { "btn btn-1 btn-sm" } else { "btn btn-2 btn-sm" };
                            let emitida = boleta.folio.chars().all(|c| c.is_ascii_digit());
                            view! {
                                <li
                                    class="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-5 gap-y-3 border-t border-divisor px-5 py-3.5 first:border-t-0 hover:bg-fondo md:grid-cols-[minmax(0,1.6fr)_minmax(0,1fr)_14rem]"
                                    class:hidden=move || !filtro.get().deja_pasar(boleta.tono)
                                >
                                    <div class="grid min-w-0 gap-0.5">
                                        <span class="text-[14.5px] font-semibold md:truncate">
                                            {boleta.concepto}
                                        </span>
                                        <span class="font-mono text-xs text-debil md:truncate">
                                            {if emitida {
                                                format!("Folio {} · emitida {}", boleta.folio, boleta.emision)
                                            } else {
                                                format!("{} · {}", boleta.folio, boleta.emision)
                                            }}
                                        </span>
                                    </div>
                                    <div class="grid justify-items-end gap-1 md:justify-items-start">
                                        <span class="cifras text-base font-bold">{boleta.monto}</span>
                                        <Insignia texto=boleta.estado tono=boleta.tono/>
                                    </div>
                                    <div class="col-span-2 flex gap-1 md:col-span-1 md:justify-end">
                                        <button type="button" class="btn btn-3 btn-sm">
                                            "Ver detalle"
                                        </button>
                                        {emitida
                                            .then(|| {
                                                view! {
                                                    <button type="button" class=clase_descarga>
                                                        <Icono glifo=Glifo::Descarga class="size-4"/>
                                                        "Descargar"
                                                    </button>
                                                }
                                            })}
                                    </div>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>

                <div class="flex flex-wrap items-center justify-between gap-3 border-t border-divisor px-5 py-3 text-[13px] text-debil">
                    <span class="cifras">
                        {format!("Mostrando {} de {} boletas", demo::BOLETAS.len(), demo::TOTAL_BOLETAS)}
                    </span>
                    <button type="button" class="btn btn-3 btn-sm">
                        "Ver todas"
                    </button>
                </div>
            </section>

            <p class="mx-auto max-w-md text-center font-mono text-xs text-debil">
                "Boletas de demostración: no tienen validez tributaria."
            </p>
        </div>
    }
}
