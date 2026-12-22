//! Facturación: boletas filtrables y paginadas, modal de detalle, descarga PDF/CSV,
//! reintento de cobros rechazados y gestión de medios de pago.

use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;
use leptos_router::NavigateOptions;

use crate::api::{
    self,
    tipos::{Boleta, EntradaMetodoPago, MetodoPago, ResumenFacturacion},
    ErrorCliente,
};
use crate::componentes::icono::{Glifo, Icono};
use crate::componentes::ui::{
    Banda, Cargando, ContextoToast, ErrorBloque, EstadoVacio, Fondo, Insignia, Metrica, Modal, Tono,
};
use crate::formato;
use crate::paginas::portal::ContextoSesion;

const LIMITE_INICIAL_BOLETAS: usize = 5;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Filtro {
    Todas,
    Pendientes,
    Pagadas,
}

impl Filtro {
    fn deja_pasar(self, estado: &str) -> bool {
        match self {
            Filtro::Todas => true,
            Filtro::Pendientes => matches!(estado, "pendiente" | "rechazada"),
            Filtro::Pagadas => estado == "pagada",
        }
    }
}

#[component]
pub fn Facturacion() -> impl IntoView {
    let navegar = use_navigate();
    let intento = RwSignal::new(0_u32);
    let datos = RwSignal::new(None::<ResumenFacturacion>);

    let recurso = LocalResource::new(move || {
        let _ = intento.get();
        async move { api::obtener_facturacion(None).await }
    });

    Effect::new(move |_| match recurso.get() {
        Some(Ok(res)) => datos.set(Some(res)),
        Some(Err(ErrorCliente::SinSesion)) => {
            navegar(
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

    view! {
        {move || {
            if datos.get().is_some() {
                return view! { <ContenidoFacturacion datos=datos/> }.into_any();
            }
            match recurso.get() {
                None => view! { <Cargando mensaje="Cargando facturación…"/> }.into_any(),
                Some(Err(ErrorCliente::SinSesion)) => {
                    view! { <Cargando mensaje="Volviendo al acceso…"/> }.into_any()
                }
                Some(Err(err)) => {
                    view! { <ErrorBloque mensaje=err.to_string() al_reintentar=reintentar/> }
                        .into_any()
                }
                Some(Ok(_)) => view! { <Cargando mensaje="Cargando facturación…"/> }.into_any(),
            }
        }}
    }
}

#[component]
fn ContenidoFacturacion(datos: RwSignal<Option<ResumenFacturacion>>) -> impl IntoView {
    let sesion = expect_context::<ContextoSesion>();
    let toasts = expect_context::<ContextoToast>();
    let navegar = use_navigate();

    let (filtro, set_filtro) = signal(Filtro::Todas);
    let ver_todas = RwSignal::new(false);
    let reintentando_id = RwSignal::new(None::<i64>);
    let descargando_id = RwSignal::new(None::<i64>);
    let exportando_csv = RwSignal::new(false);
    let modal_metodos = RwSignal::new(false);
    let boleta_detalle = RwSignal::new(None::<Boleta>);

    let filtradas = Memo::new(move |_| {
        let f = filtro.get();
        datos
            .get()
            .map(|r| {
                r.boletas
                    .into_iter()
                    .filter(|b| f.deja_pasar(&b.estado))
                    .collect::<Vec<Boleta>>()
            })
            .unwrap_or_default()
    });

    let nav_reintentar = navegar.clone();
    let reintentar_pago = Callback::new(move |boleta_id: i64| {
        if reintentando_id.get_untracked().is_some() {
            return;
        }
        reintentando_id.set(Some(boleta_id));
        let nav = nav_reintentar.clone();
        spawn_local(async move {
            let res = api::reintentar_boleta(boleta_id).await;
            reintentando_id.set(None);
            match res {
                Ok(nuevo_resumen) => {
                    // Si la boleta estaba abierta en el modal de detalle, actualizarla también.
                    if let Some(actual) = boleta_detalle.get_untracked() {
                        if actual.id == boleta_id {
                            let actualizada = nuevo_resumen
                                .boletas
                                .iter()
                                .find(|b| b.id == boleta_id)
                                .cloned();
                            boleta_detalle.set(actualizada);
                        }
                    }
                    datos.set(Some(nuevo_resumen));
                    sesion.recargar.run(());
                    toasts.ok("Cobro procesado y boleta marcada como pagada.");
                }
                Err(ErrorCliente::SinSesion) => {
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

    let nav_pdf = navegar.clone();
    let descargar_pdf = Callback::new(move |(boleta_id, folio): (i64, i32)| {
        if descargando_id.get_untracked().is_some() {
            return;
        }
        descargando_id.set(Some(boleta_id));
        let nav = nav_pdf.clone();
        spawn_local(async move {
            let ruta = format!("/api/portal/facturacion/boletas/{boleta_id}/pdf");
            let nombre = format!("boleta-{folio}.pdf");
            let res = api::descargar_archivo(&ruta, &nombre, "application/pdf").await;
            descargando_id.set(None);
            match res {
                Ok(()) => toasts.ok(format!("Boleta #{folio} descargada en PDF.")),
                Err(ErrorCliente::SinSesion) => {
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

    let nav_csv = navegar.clone();
    let exportar_csv = move |_| {
        if exportando_csv.get_untracked() {
            return;
        }
        exportando_csv.set(true);
        let nav = nav_csv.clone();
        spawn_local(async move {
            let res = api::descargar_archivo(
                "/api/portal/facturacion/boletas/exportar.csv",
                "venator-boletas.csv",
                "text/csv;charset=utf-8",
            )
            .await;
            exportando_csv.set(false);
            match res {
                Ok(()) => toasts.ok("Listado de boletas exportado en CSV."),
                Err(ErrorCliente::SinSesion) => {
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
    };

    let actualizar_principal_en_resumen = Callback::new(move |metodos: Vec<MetodoPago>| {
        let principal = metodos
            .iter()
            .find(|m| m.principal)
            .or_else(|| metodos.first())
            .cloned();
        datos.update(|opt| {
            if let Some(r) = opt {
                r.metodo_principal = principal;
            }
        });
    });

    let modal_detalle_abierto = Signal::derive(move || boleta_detalle.get().is_some());
    let cerrar_detalle = Callback::new(move |_| boleta_detalle.set(None));

    view! {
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
                        "Descarga cada boleta en PDF, exporta tu resumen en CSV y elige con qué pagas."
                    </p>
                    <div class="flex flex-wrap gap-2 pt-1">
                        <button
                            type="button"
                            class="btn btn-inverso disabled:opacity-60"
                            disabled=move || exportando_csv.get()
                            on:click=exportar_csv
                        >
                            <Icono glifo=Glifo::Descarga class="size-4"/>
                            {move || if exportando_csv.get() { "Exportando…" } else { "Exportar CSV" }}
                        </button>
                        <button
                            type="button"
                            class="btn btn-claro"
                            on:click=move |_| modal_metodos.set(true)
                        >
                            <Icono glifo=Glifo::Tarjeta class="size-4"/>
                            "Medios de pago"
                        </button>
                    </div>
                </div>
            </Banda>

            {move || {
                datos.get().map(|resumen| {
                    let por_pagar_valor = formato::clp(resumen.por_pagar);
                    let por_pagar_cuando = resumen
                        .proximo_cobro
                        .as_ref()
                        .map(|c| formato::cobro_relativo(&c.fecha));
                    let aviso_rechazadas = (resumen.cantidad_rechazadas > 0).then(|| {
                        if resumen.cantidad_rechazadas == 1 {
                            "1 cobro rechazado".to_string()
                        } else {
                            format!("{} cobros rechazados", resumen.cantidad_rechazadas)
                        }
                    });
                    let pagado_valor = formato::clp(resumen.total_pagado_anio);
                    let pagado_detalle = if resumen.cantidad_boletas_pagadas_anio == 1 {
                        "1 boleta pagada".to_string()
                    } else {
                        format!("{} boletas pagadas", resumen.cantidad_boletas_pagadas_anio)
                    };
                    let (metodo_valor, metodo_detalle) = match &resumen.metodo_principal {
                        Some(m) => (
                            formato::marca_tarjeta(&m.marca, &m.ultimos4),
                            format!("Vence {:02}/{}", m.vence_mes, m.vence_anio),
                        ),
                        None => (
                            "Sin tarjeta".to_string(),
                            "Agrega un medio de pago de prueba".to_string(),
                        ),
                    };

                    view! {
                        <div class="grid gap-4 md:grid-cols-3">
                            <Metrica etiqueta="Por pagar" valor=por_pagar_valor>
                                {match (por_pagar_cuando, aviso_rechazadas) {
                                    (Some(cuando), Some(rech)) => {
                                        view! {
                                            <Insignia texto=rech tono=Tono::Error/>
                                            <span>{cuando}</span>
                                        }
                                        .into_any()
                                    }
                                    (None, Some(rech)) => {
                                        view! { <Insignia texto=rech tono=Tono::Error/> }.into_any()
                                    }
                                    (Some(cuando), None) => {
                                        view! { <Insignia texto=cuando tono=Tono::Aviso/> }
                                            .into_any()
                                    }
                                    (None, None) => {
                                        view! { <span>"Sin cobros pendientes"</span> }.into_any()
                                    }
                                }}
                            </Metrica>
                            <Metrica etiqueta="Pagado (12 meses)" valor=pagado_valor>
                                <span>{pagado_detalle}</span>
                            </Metrica>
                            <Metrica etiqueta="Medio de pago" valor=metodo_valor>
                                <span>{metodo_detalle}</span>
                            </Metrica>
                        </div>
                    }
                })
            }}

            <section class="tarjeta-elevada mx-auto w-full max-w-5xl overflow-hidden">
                <div class="flex flex-wrap items-center justify-between gap-3 border-b border-divisor px-5 py-4">
                    <h2 class="text-base font-semibold">"Boletas"</h2>
                    <div
                        class="flex gap-1 rounded-full bg-n-50 p-[3px]"
                        role="group"
                        aria-label="Filtrar boletas"
                    >
                        {[(Filtro::Todas, "Todas"), (Filtro::Pendientes, "Pendientes"), (Filtro::Pagadas, "Pagadas")]
                            .into_iter()
                            .map(|(opcion, texto)| {
                                view! {
                                    <button
                                        type="button"
                                        class="cursor-pointer rounded-full px-3 py-[5px] text-[12.5px] font-semibold text-debil transition-colors aria-pressed:bg-tarjeta aria-pressed:text-fuerte aria-pressed:shadow-boton"
                                        aria-pressed=move || (filtro.get() == opcion).to_string()
                                        on:click=move |_| {
                                            set_filtro.set(opcion);
                                            ver_todas.set(false);
                                        }
                                    >
                                        {texto}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>

                {move || {
                    let todas_filtradas = filtradas.get();
                    if todas_filtradas.is_empty() {
                        view! {
                            <EstadoVacio
                                titulo="Sin boletas en este filtro"
                                detalle="Prueba con otra categoría para ver el resto de tus documentos."
                                glifo=Glifo::Boleta
                            />
                        }
                        .into_any()
                    } else {
                        let limite = if ver_todas.get() {
                            todas_filtradas.len()
                        } else {
                            LIMITE_INICIAL_BOLETAS
                        };
                        view! {
                            <ul>
                                {todas_filtradas
                                    .into_iter()
                                    .take(limite)
                                    .enumerate()
                                    .map(|(i, boleta)| {
                                        let id = boleta.id;
                                        let folio_opt = boleta.folio;
                                        let es_rechazada = boleta.estado == "rechazada";
                                        let clase_descarga = if i == 0 {
                                            "btn btn-1 btn-sm disabled:opacity-60"
                                        } else {
                                            "btn btn-2 btn-sm disabled:opacity-60"
                                        };
                                        let subtitulo = match boleta.folio {
                                            Some(folio) => format!(
                                                "Folio {folio} · emitida {}",
                                                formato::fecha_corta(&boleta.fecha)
                                            ),
                                            None => format!(
                                                "Por emitir · {}",
                                                formato::fecha_corta(&boleta.fecha)
                                            ),
                                        };
                                        let monto = formato::clp(i64::from(boleta.monto));
                                        let (estado_txt, tono) =
                                            formato::estado_boleta(&boleta.estado, &boleta.fecha);
                                        let boleta_para_modal = boleta.clone();

                                        view! {
                                            <li class="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-5 gap-y-3 border-t border-divisor px-5 py-3.5 first:border-t-0 hover:bg-fondo md:grid-cols-[minmax(0,1.6fr)_minmax(0,1fr)_16rem]">
                                                <div class="grid min-w-0 gap-0.5">
                                                    <span class="text-[14.5px] font-semibold md:truncate">
                                                        {boleta.concepto}
                                                    </span>
                                                    <span class="font-mono text-xs text-debil md:truncate">
                                                        {subtitulo}
                                                    </span>
                                                </div>
                                                <div class="grid justify-items-end gap-1 md:justify-items-start">
                                                    <span class="cifras text-base font-bold">{monto}</span>
                                                    <Insignia texto=estado_txt tono=tono/>
                                                </div>
                                                <div class="col-span-2 flex flex-wrap gap-1.5 md:col-span-1 md:justify-end">
                                                    <button
                                                        type="button"
                                                        class="btn btn-3 btn-sm"
                                                        on:click=move |_| {
                                                            boleta_detalle.set(Some(boleta_para_modal.clone()));
                                                        }
                                                    >
                                                        "Ver detalle"
                                                    </button>
                                                    {if es_rechazada {
                                                        view! {
                                                            <button
                                                                type="button"
                                                                class="btn btn-1 btn-sm disabled:opacity-60"
                                                                disabled=move || reintentando_id.get().is_some()
                                                                on:click=move |_| reintentar_pago.run(id)
                                                            >
                                                                {move || {
                                                                    if reintentando_id.get() == Some(id) {
                                                                        "Reintentando…"
                                                                    } else {
                                                                        "Reintentar pago"
                                                                    }
                                                                }}
                                                            </button>
                                                        }
                                                        .into_any()
                                                    } else {
                                                        folio_opt
                                                            .map(|folio| {
                                                                view! {
                                                                    <button
                                                                        type="button"
                                                                        class=clase_descarga
                                                                        disabled=move || descargando_id.get().is_some()
                                                                        on:click=move |_| descargar_pdf.run((id, folio))
                                                                    >
                                                                        <Icono glifo=Glifo::Descarga class="size-4"/>
                                                                        {move || {
                                                                            if descargando_id.get() == Some(id) {
                                                                                "Generando…"
                                                                            } else {
                                                                                "Descargar"
                                                                            }
                                                                        }}
                                                                    </button>
                                                                }
                                                            })
                                                            .into_any()
                                                    }}
                                                </div>
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                        }
                        .into_any()
                    }
                }}

                <div class="flex flex-wrap items-center justify-between gap-3 border-t border-divisor px-5 py-3 text-[13px] text-debil">
                    <span class="cifras">
                        {move || {
                            let total_filtro = filtradas.get().len();
                            let mostradas = if ver_todas.get() {
                                total_filtro
                            } else {
                                total_filtro.min(LIMITE_INICIAL_BOLETAS)
                            };
                            format!("Mostrando {mostradas} de {total_filtro} boletas")
                        }}
                    </span>
                    {move || {
                        let total_filtro = filtradas.get().len();
                        (total_filtro > LIMITE_INICIAL_BOLETAS).then(|| {
                            view! {
                                <button
                                    type="button"
                                    class="btn btn-3 btn-sm text-marca"
                                    on:click=move |_| ver_todas.update(|v| *v = !*v)
                                >
                                    {move || {
                                        if ver_todas.get() {
                                            "Mostrar menos"
                                        } else {
                                            "Ver todas"
                                        }
                                    }}
                                </button>
                            }
                        })
                    }}
                </div>
            </section>

            <p class="mx-auto max-w-md text-center font-mono text-xs text-debil">
                "Boletas de demostración: no tienen validez tributaria."
            </p>
        </div>

        <Modal abierto=modal_detalle_abierto titulo="Detalle de boleta" al_cerrar=cerrar_detalle>
            {move || {
                boleta_detalle.get().map(|b| {
                    let id = b.id;
                    let folio_opt = b.folio;
                    let es_rechazada = b.estado == "rechazada";
                    let (estado_txt, tono) = formato::estado_boleta(&b.estado, &b.fecha);
                    let folio_txt = match b.folio {
                        Some(f) => format!("#{f}"),
                        None => "Por emitir".to_string(),
                    };
                    let tipo_txt = match b.tipo.as_str() {
                        "pedido" => "Compra en tienda".to_string(),
                        "suscripcion" => "Suscripción mensual".to_string(),
                        otra => otra.to_string(),
                    };
                    let fecha_txt = formato::fecha_corta(&b.fecha);
                    let monto_txt = formato::clp(i64::from(b.monto));

                    view! {
                        <div class="grid gap-4">
                            <div class="flex flex-wrap items-start justify-between gap-3">
                                <div class="grid gap-1">
                                    <span class="etq text-[10.5px]">{tipo_txt}</span>
                                    <p class="text-base font-semibold text-fuerte">{b.concepto}</p>
                                </div>
                                <Insignia texto=estado_txt tono=tono/>
                            </div>

                            <dl class="grid grid-cols-2 gap-3 rounded-2xl border border-borde bg-fondo p-4 text-sm">
                                <div class="grid gap-0.5">
                                    <dt class="etq text-[10px]">"Folio"</dt>
                                    <dd class="cifras font-mono font-semibold text-fuerte">{folio_txt}</dd>
                                </div>
                                <div class="grid gap-0.5">
                                    <dt class="etq text-[10px]">"Fecha"</dt>
                                    <dd class="font-medium text-fuerte">{fecha_txt}</dd>
                                </div>
                                <div class="col-span-2 flex items-baseline justify-between border-t border-divisor pt-3">
                                    <dt class="etq text-[10.5px]">"Monto total"</dt>
                                    <dd class="titulo cifras text-2xl font-bold text-fuerte">
                                        {monto_txt}
                                    </dd>
                                </div>
                            </dl>

                            {b.pedido_numero.map(|num| {
                                let ruta = format!("/portal/pedidos/{num}");
                                view! {
                                    <A
                                        href=ruta
                                        attr:class="btn btn-2 btn-sm justify-self-start"
                                        on:click=move |_| cerrar_detalle.run(())
                                    >
                                        <Icono glifo=Glifo::Caja class="size-4"/>
                                        "Ver pedido " {num}
                                    </A>
                                }
                            })}

                            <p class="font-mono text-[11px] text-debil">
                                "Documento de demostración sin validez tributaria."
                            </p>

                            <div class="flex flex-wrap justify-end gap-2 pt-1">
                                <button
                                    type="button"
                                    class="btn btn-2 btn-sm"
                                    on:click=move |_| cerrar_detalle.run(())
                                >
                                    "Cerrar"
                                </button>
                                {if es_rechazada {
                                    view! {
                                        <button
                                            type="button"
                                            class="btn btn-1 btn-sm disabled:opacity-60"
                                            disabled=move || reintentando_id.get().is_some()
                                            on:click=move |_| reintentar_pago.run(id)
                                        >
                                            {move || {
                                                if reintentando_id.get() == Some(id) {
                                                    "Reintentando…"
                                                } else {
                                                    "Reintentar pago"
                                                }
                                            }}
                                        </button>
                                    }
                                    .into_any()
                                } else {
                                    folio_opt
                                        .map(|folio| {
                                            view! {
                                                <button
                                                    type="button"
                                                    class="btn btn-1 btn-sm disabled:opacity-60"
                                                    disabled=move || descargando_id.get().is_some()
                                                    on:click=move |_| descargar_pdf.run((id, folio))
                                                >
                                                    <Icono glifo=Glifo::Descarga class="size-4"/>
                                                    {move || {
                                                        if descargando_id.get() == Some(id) {
                                                            "Generando…"
                                                        } else {
                                                            "Descargar PDF"
                                                        }
                                                    }}
                                                </button>
                                            }
                                        })
                                        .into_any()
                                }}
                            </div>
                        </div>
                    }
                })
            }}
        </Modal>

        <ModalMediosPago
            abierto=modal_metodos
            al_actualizar=actualizar_principal_en_resumen
        />
    }
}

#[component]
fn ModalMediosPago(
    abierto: RwSignal<bool>,
    al_actualizar: Callback<Vec<MetodoPago>>,
) -> impl IntoView {
    let toasts = expect_context::<ContextoToast>();
    let navegar = use_navigate();

    let metodos = RwSignal::new(Vec::<MetodoPago>::new());
    let cargando = RwSignal::new(false);
    let ocupado = RwSignal::new(false);
    let mostrando_form = RwSignal::new(false);
    let error_modal = RwSignal::new(None::<String>);

    // Campos de tarjeta ficticia de prueba
    let marca = RwSignal::new("visa".to_string());
    let ultimos4 = RwSignal::new(String::new());
    let vence_mes = RwSignal::new("12".to_string());
    let vence_anio = RwSignal::new("2028".to_string());
    let principal = RwSignal::new(false);

    // Cargar lista cada vez que se abre el modal.
    let nav_cargar = navegar.clone();
    Effect::new(move |_| {
        if abierto.get() {
            error_modal.set(None);
            mostrando_form.set(false);
            cargando.set(true);
            let nav = nav_cargar.clone();
            spawn_local(async move {
                let res = api::listar_metodos_pago().await;
                cargando.set(false);
                match res {
                    Ok(lista) => metodos.set(lista),
                    Err(ErrorCliente::SinSesion) => {
                        abierto.set(false);
                        nav(
                            "/",
                            NavigateOptions {
                                replace: true,
                                ..Default::default()
                            },
                        );
                    }
                    Err(err) => error_modal.set(Some(err.to_string())),
                }
            });
        }
    });

    let cerrar = Callback::new(move |_| {
        if !ocupado.get_untracked() {
            abierto.set(false);
        }
    });

    let nav_agregar = navegar.clone();
    let agregar = Callback::new(move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        if ocupado.get_untracked() {
            return;
        }
        error_modal.set(None);
        let Ok(mes) = vence_mes.get_untracked().trim().parse::<i16>() else {
            error_modal.set(Some("Ingresa un mes válido (1 a 12).".into()));
            return;
        };
        let Ok(anio) = vence_anio.get_untracked().trim().parse::<i16>() else {
            error_modal.set(Some("Ingresa un año válido (ej. 2028).".into()));
            return;
        };
        let entrada = EntradaMetodoPago {
            marca: marca.get_untracked(),
            ultimos4: ultimos4.get_untracked(),
            vence_mes: mes,
            vence_anio: anio,
            principal: principal.get_untracked(),
        };
        ocupado.set(true);
        let nav = nav_agregar.clone();
        spawn_local(async move {
            let res = api::agregar_metodo_pago(&entrada).await;
            ocupado.set(false);
            match res {
                Ok(lista) => {
                    metodos.set(lista.clone());
                    al_actualizar.run(lista);
                    ultimos4.set(String::new());
                    principal.set(false);
                    mostrando_form.set(false);
                    toasts.ok("Medio de pago de prueba agregado.");
                }
                Err(ErrorCliente::SinSesion) => {
                    abierto.set(false);
                    nav(
                        "/",
                        NavigateOptions {
                            replace: true,
                            ..Default::default()
                        },
                    );
                }
                Err(err) => error_modal.set(Some(err.to_string())),
            }
        });
    });

    let nav_prin = navegar.clone();
    let hacer_principal = Callback::new(move |id: i64| {
        if ocupado.get_untracked() {
            return;
        }
        error_modal.set(None);
        ocupado.set(true);
        let nav = nav_prin.clone();
        spawn_local(async move {
            let res = api::marcar_metodo_principal(id).await;
            ocupado.set(false);
            match res {
                Ok(lista) => {
                    metodos.set(lista.clone());
                    al_actualizar.run(lista);
                    toasts.ok("Medio de pago principal actualizado.");
                }
                Err(ErrorCliente::SinSesion) => {
                    abierto.set(false);
                    nav(
                        "/",
                        NavigateOptions {
                            replace: true,
                            ..Default::default()
                        },
                    );
                }
                Err(err) => error_modal.set(Some(err.to_string())),
            }
        });
    });

    let nav_elim = navegar.clone();
    let eliminar = Callback::new(move |id: i64| {
        if ocupado.get_untracked() {
            return;
        }
        error_modal.set(None);
        ocupado.set(true);
        let nav = nav_elim.clone();
        spawn_local(async move {
            let res = api::eliminar_metodo_pago(id).await;
            ocupado.set(false);
            match res {
                Ok(lista) => {
                    metodos.set(lista.clone());
                    al_actualizar.run(lista);
                    toasts.ok("Medio de pago eliminado.");
                }
                Err(ErrorCliente::SinSesion) => {
                    abierto.set(false);
                    nav(
                        "/",
                        NavigateOptions {
                            replace: true,
                            ..Default::default()
                        },
                    );
                }
                Err(err) => error_modal.set(Some(err.to_string())),
            }
        });
    });

    let modal_signal = Signal::derive(move || abierto.get());

    view! {
        <Modal abierto=modal_signal titulo="Medios de pago" al_cerrar=cerrar>
            <div class="grid gap-4">
                <p class="text-sm text-debil">
                    "Tarjetas ficticias de demostración (solo marca y últimos 4 dígitos; nunca ingreses datos reales)."
                </p>

                {move || {
                    error_modal.get().map(|msg| {
                        view! {
                            <p
                                role="alert"
                                class="rounded-xl bg-error-fondo px-3.5 py-2.5 text-sm font-medium text-error"
                            >
                                {msg}
                            </p>
                        }
                    })
                }}

                {move || {
                    if cargando.get() {
                        view! { <Cargando mensaje="Cargando tarjetas…"/> }.into_any()
                    } else {
                        let lista = metodos.get();
                        if lista.is_empty() {
                            view! {
                                <EstadoVacio
                                    titulo="Sin medios de pago"
                                    detalle="Agrega una tarjeta de prueba para tus cobros."
                                    glifo=Glifo::Tarjeta
                                />
                            }
                            .into_any()
                        } else {
                            view! {
                                <ul class="grid gap-2.5">
                                    {lista
                                        .into_iter()
                                        .map(|m| {
                                            let id = m.id;
                                            let titulo_t =
                                                formato::marca_tarjeta(&m.marca, &m.ultimos4);
                                            let vence =
                                                format!("Vence {:02}/{}", m.vence_mes, m.vence_anio);
                                            view! {
                                                <li class="flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-borde bg-fondo px-4 py-3">
                                                    <div class="grid gap-0.5">
                                                        <div class="flex flex-wrap items-center gap-2">
                                                            <span class="text-sm font-semibold text-fuerte">
                                                                {titulo_t}
                                                            </span>
                                                            {m.principal.then(|| {
                                                                view! { <Insignia texto="Principal" tono=Tono::Ok/> }
                                                            })}
                                                        </div>
                                                        <span class="font-mono text-xs text-debil">
                                                            {vence}
                                                        </span>
                                                    </div>
                                                    <div class="flex items-center gap-1.5">
                                                        {(!m.principal).then(|| {
                                                            view! {
                                                                <button
                                                                    type="button"
                                                                    class="btn btn-2 btn-sm"
                                                                    disabled=move || ocupado.get()
                                                                    on:click=move |_| hacer_principal.run(id)
                                                                >
                                                                    "Principal"
                                                                </button>
                                                            }
                                                        })}
                                                        <button
                                                            type="button"
                                                            class="btn btn-3 btn-sm text-error hover:bg-error-fondo"
                                                            disabled=move || ocupado.get()
                                                            on:click=move |_| eliminar.run(id)
                                                        >
                                                            "Eliminar"
                                                        </button>
                                                    </div>
                                                </li>
                                            }
                                        })
                                        .collect_view()}
                                </ul>
                            }
                            .into_any()
                        }
                    }
                }}

                {move || {
                    if mostrando_form.get() {
                        view! {
                            <form
                                class="grid gap-3 rounded-2xl border border-borde bg-fondo p-4"
                                on:submit=move |ev| agregar.run(ev)
                            >
                                <span class="etq text-[10.5px]">"Agregar tarjeta de prueba"</span>
                                <div class="grid gap-3 sm:grid-cols-2">
                                    <label class="grid gap-1">
                                        <span class="text-xs font-medium text-debil">"Marca"</span>
                                        <select
                                            class="campo"
                                            prop:value=move || marca.get()
                                            on:change=move |ev| marca.set(event_target_value(&ev))
                                        >
                                            <option value="visa">"Visa"</option>
                                            <option value="mastercard">"Mastercard"</option>
                                            <option value="amex">"Amex"</option>
                                        </select>
                                    </label>
                                    <label class="grid gap-1">
                                        <span class="text-xs font-medium text-debil">
                                            "Últimos 4 dígitos"
                                        </span>
                                        <input
                                            type="text"
                                            class="campo font-mono"
                                            inputmode="numeric"
                                            maxlength="4"
                                            placeholder="1111"
                                            required=true
                                            prop:value=move || ultimos4.get()
                                            on:input=move |ev| ultimos4.set(event_target_value(&ev))
                                        />
                                    </label>
                                </div>
                                <div class="grid gap-3 sm:grid-cols-2">
                                    <label class="grid gap-1">
                                        <span class="text-xs font-medium text-debil">"Mes (1–12)"</span>
                                        <input
                                            type="number"
                                            class="campo font-mono"
                                            min="1"
                                            max="12"
                                            required=true
                                            prop:value=move || vence_mes.get()
                                            on:input=move |ev| vence_mes.set(event_target_value(&ev))
                                        />
                                    </label>
                                    <label class="grid gap-1">
                                        <span class="text-xs font-medium text-debil">"Año"</span>
                                        <input
                                            type="number"
                                            class="campo font-mono"
                                            min="2026"
                                            max="2040"
                                            required=true
                                            prop:value=move || vence_anio.get()
                                            on:input=move |ev| vence_anio.set(event_target_value(&ev))
                                        />
                                    </label>
                                </div>
                                <label class="flex cursor-pointer items-center gap-2 text-sm text-fuerte">
                                    <input
                                        type="checkbox"
                                        class="size-4 accent-marca"
                                        prop:checked=move || principal.get()
                                        on:change=move |ev| principal.set(event_target_checked(&ev))
                                    />
                                    "Usar como medio de pago principal"
                                </label>
                                <div class="flex justify-end gap-2 pt-1">
                                    <button
                                        type="button"
                                        class="btn btn-2 btn-sm"
                                        disabled=move || ocupado.get()
                                        on:click=move |_| mostrando_form.set(false)
                                    >
                                        "Cancelar"
                                    </button>
                                    <button
                                        type="submit"
                                        class="btn btn-1 btn-sm disabled:opacity-60"
                                        disabled=move || ocupado.get()
                                    >
                                        {move || if ocupado.get() { "Guardando…" } else { "Agregar tarjeta" }}
                                    </button>
                                </div>
                            </form>
                        }
                        .into_any()
                    } else {
                        view! {
                            <div class="flex items-center justify-between gap-2 pt-1">
                                <button
                                    type="button"
                                    class="btn btn-2 btn-sm"
                                    disabled=move || metodos.get().len() >= 5
                                    on:click=move |_| {
                                        error_modal.set(None);
                                        mostrando_form.set(true);
                                    }
                                >
                                    "+ Agregar tarjeta de prueba"
                                </button>
                                <button
                                    type="button"
                                    class="btn btn-3 btn-sm"
                                    on:click=move |_| cerrar.run(())
                                >
                                    "Listo"
                                </button>
                            </div>
                        }
                        .into_any()
                    }
                }}
            </div>
        </Modal>
    }
}
