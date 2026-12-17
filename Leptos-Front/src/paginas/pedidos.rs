//! Pedidos: historial filtrable (`/portal/pedidos`) y vista de detalle con seguimiento paso a paso
//! (`/portal/pedidos/:numero`).

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map};
use leptos_router::NavigateOptions;

use crate::api::{
    self, ErrorCliente,
    tipos::{PedidoDetalle, PedidoResumen},
};
use crate::componentes::icono::{Glifo, Icono};
use crate::componentes::seguimiento::{EstiloSeguimiento, SeguimientoPedido};
use crate::componentes::ui::{
    Banda, Cargando, ErrorBloque, EstadoVacio, Fondo, Insignia, Metrica, Tono,
};
use crate::formato;

#[derive(Clone, Copy, PartialEq, Eq)]
enum FiltroPedido {
    Todos,
    EnCurso,
    Entregados,
    Otros,
}

impl FiltroPedido {
    fn deja_pasar(self, estado: &str) -> bool {
        match self {
            FiltroPedido::Todos => true,
            FiltroPedido::EnCurso => matches!(estado, "confirmado" | "preparado" | "en_camino"),
            FiltroPedido::Entregados => estado == "entregado",
            FiltroPedido::Otros => matches!(estado, "devuelto" | "cancelado"),
        }
    }
}

#[component]
pub fn Pedidos() -> impl IntoView {
    let navegar = use_navigate();
    let intento = RwSignal::new(0_u32);

    let recurso = LocalResource::new(move || {
        let _ = intento.get();
        async move { api::listar_pedidos(None).await }
    });

    Effect::new(move |_| {
        if matches!(recurso.get(), Some(Err(ErrorCliente::SinSesion))) {
            navegar(
                "/",
                NavigateOptions {
                    replace: true,
                    ..Default::default()
                },
            );
        }
    });

    let reintentar = Callback::new(move |_| intento.update(|n| *n += 1));

    view! {
        {move || match recurso.get() {
            None => view! { <Cargando mensaje="Cargando tus pedidos…"/> }.into_any(),
            Some(Err(ErrorCliente::SinSesion)) => {
                view! { <Cargando mensaje="Volviendo al acceso…"/> }.into_any()
            }
            Some(Err(err)) => {
                view! { <ErrorBloque mensaje=err.to_string() al_reintentar=reintentar/> }.into_any()
            }
            Some(Ok(lista)) => view! { <ContenidoPedidos pedidos=lista/> }.into_any(),
        }}
    }
}

#[component]
fn ContenidoPedidos(pedidos: Vec<PedidoResumen>) -> impl IntoView {
    let (filtro, set_filtro) = signal(FiltroPedido::Todos);
    let total_pedidos = pedidos.len();
    let en_curso = pedidos
        .iter()
        .filter(|p| FiltroPedido::EnCurso.deja_pasar(&p.estado))
        .count();
    let entregados = pedidos
        .iter()
        .filter(|p| p.estado == "entregado")
        .count();
    let activo_numero = pedidos
        .iter()
        .find(|p| FiltroPedido::EnCurso.deja_pasar(&p.estado))
        .map(|p| p.numero.clone());
    let ultima_compra = pedidos.first().map(|p| {
        (
            formato::clp(i64::from(p.total)),
            formato::fecha_corta(&p.creado_en),
        )
    });

    let lista_guardada = StoredValue::new(pedidos);
    let filtrados = Memo::new(move |_| {
        let f = filtro.get();
        lista_guardada.with_value(|lista| {
            lista
                .iter()
                .filter(|p| f.deja_pasar(&p.estado))
                .cloned()
                .collect::<Vec<PedidoResumen>>()
        })
    });

    let bajada = if en_curso > 0 {
        format!(
            "Tienes {} {} en curso. Abre cualquiera para ver sus productos y el seguimiento del envío.",
            en_curso,
            if en_curso == 1 { "pedido" } else { "pedidos" }
        )
    } else {
        "Revisa el historial de tus compras, el detalle de productos y la boleta de cada pedido."
            .to_string()
    };

    view! {
        <div class="grid gap-7">
            <Banda fondo=Fondo::Profundo class="px-6 py-8 sm:px-10">
                <div class="grid max-w-2xl gap-3">
                    <span class="font-mono text-[11.5px] tracking-[0.16em] text-lavanda-clara uppercase">
                        "Mi compra · Pedidos"
                    </span>
                    <h1 class="titulo text-[34px] leading-[1.1] sm:text-[42px]">
                        "Todo lo que has comprado"
                    </h1>
                    <p class="text-[15px] text-lavanda-clara">{bajada}</p>
                    {activo_numero.map(|num| {
                        let ruta = format!("/portal/pedidos/{num}");
                        view! {
                            <div class="flex flex-wrap gap-2 pt-1">
                                <A href=ruta attr:class="btn btn-inverso">
                                    <Icono glifo=Glifo::Camion class="size-4"/>
                                    "Seguir pedido " {num}
                                </A>
                            </div>
                        }
                    })}
                </div>
            </Banda>

            <div class="grid gap-4 md:grid-cols-3">
                <Metrica etiqueta="Total pedidos" valor=total_pedidos.to_string()>
                    <span>
                        {entregados}
                        {if entregados == 1 { " entregado" } else { " entregados" }}
                    </span>
                </Metrica>
                <Metrica etiqueta="En curso" valor=en_curso.to_string()>
                    {if en_curso > 0 {
                        view! { <Insignia texto="Con seguimiento activo" tono=Tono::Aviso/> }
                            .into_any()
                    } else {
                        view! { <span>"Sin envíos pendientes"</span> }.into_any()
                    }}
                </Metrica>
                {match ultima_compra {
                    Some((monto, fecha)) => {
                        view! {
                            <Metrica etiqueta="Última compra" valor=monto>
                                <span>{fecha}</span>
                            </Metrica>
                        }
                        .into_any()
                    }
                    None => {
                        view! {
                            <Metrica etiqueta="Última compra" valor="—">
                                <span>"Sin compras registradas"</span>
                            </Metrica>
                        }
                        .into_any()
                    }
                }}
            </div>

            <section class="tarjeta-elevada mx-auto w-full max-w-5xl overflow-hidden">
                <div class="flex flex-wrap items-center justify-between gap-3 border-b border-divisor px-5 py-4">
                    <h2 class="text-base font-semibold">"Historial de compras"</h2>
                    <div
                        class="flex flex-wrap gap-1 rounded-full bg-n-50 p-[3px]"
                        role="group"
                        aria-label="Filtrar pedidos"
                    >
                        {[
                            (FiltroPedido::Todos, "Todos"),
                            (FiltroPedido::EnCurso, "En curso"),
                            (FiltroPedido::Entregados, "Entregados"),
                            (FiltroPedido::Otros, "Otros"),
                        ]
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

                {move || {
                    let visibles = filtrados.get();
                    if visibles.is_empty() {
                        view! {
                            <EstadoVacio
                                titulo="Sin pedidos en este filtro"
                                detalle="Cambia de categoría para ver el resto de tu historial."
                                glifo=Glifo::Caja
                            />
                        }
                        .into_any()
                    } else {
                        view! {
                            <ul>
                                {visibles
                                    .into_iter()
                                    .map(|pedido| {
                                        let (estado_txt, tono) = formato::estado_pedido(&pedido.estado);
                                        let fecha = formato::fecha_corta(&pedido.creado_en);
                                        let total = formato::clp(i64::from(pedido.total));
                                        let items_txt = if pedido.cantidad_items == 1 {
                                            "1 producto".to_string()
                                        } else {
                                            format!("{} productos", pedido.cantidad_items)
                                        };
                                        let llegada = pedido
                                            .entrega_estimada
                                            .as_deref()
                                            .filter(|_| {
                                                FiltroPedido::EnCurso.deja_pasar(&pedido.estado)
                                            })
                                            .map(|f| format!(" · llega el {}", formato::fecha_dia_mes(f)))
                                            .unwrap_or_default();
                                        let ruta = format!("/portal/pedidos/{}", pedido.numero);

                                        view! {
                                            <li class="border-t border-divisor first:border-t-0">
                                                <A
                                                    href=ruta
                                                    attr:class="group grid grid-cols-[minmax(0,1fr)_auto] items-center gap-4 px-5 py-4 text-fuerte no-underline transition-colors hover:bg-fondo"
                                                >
                                                    <div class="grid min-w-0 gap-0.5">
                                                        <span class="truncate text-[15px] font-semibold group-hover:text-marca">
                                                            {pedido.resumen_productos}
                                                        </span>
                                                        <span class="truncate font-mono text-xs text-debil">
                                                            {pedido.numero} " · " {fecha} " · " {items_txt} {llegada}
                                                        </span>
                                                    </div>
                                                    <div class="flex items-center gap-3">
                                                        <div class="grid justify-items-end gap-1">
                                                            <span class="cifras text-base font-bold">{total}</span>
                                                            <Insignia texto=estado_txt tono=tono/>
                                                        </div>
                                                        <Icono
                                                            glifo=Glifo::ChevronDerecha
                                                            class="size-4 text-tenue transition-transform group-hover:translate-x-0.5 group-hover:text-marca"
                                                        />
                                                    </div>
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

                <div class="flex flex-wrap items-center justify-between gap-3 border-t border-divisor px-5 py-3 text-[13px] text-debil">
                    <span class="cifras">
                        {move || {
                            let visibles = filtrados.get().len();
                            format!("Mostrando {visibles} de {total_pedidos} pedidos")
                        }}
                    </span>
                </div>
            </section>
        </div>
    }
}

#[component]
pub fn DetallePedido() -> impl IntoView {
    let params = use_params_map();
    let navegar = use_navigate();
    let intento = RwSignal::new(0_u32);

    let numero = Memo::new(move |_| params.read().get("numero").unwrap_or_default());

    let recurso = LocalResource::new(move || {
        let num = numero.get();
        let _ = intento.get();
        async move { api::obtener_pedido(&num).await }
    });

    Effect::new(move |_| {
        if matches!(recurso.get(), Some(Err(ErrorCliente::SinSesion))) {
            navegar(
                "/",
                NavigateOptions {
                    replace: true,
                    ..Default::default()
                },
            );
        }
    });

    let reintentar = Callback::new(move |_| intento.update(|n| *n += 1));

    view! {
        <div class="grid gap-6">
            <div>
                <A href="/portal/pedidos" attr:class="btn btn-3 btn-sm pl-1 text-debil hover:text-fuerte">
                    <Icono glifo=Glifo::ChevronIzquierda class="size-4"/>
                    "Volver a pedidos"
                </A>
            </div>

            {move || match recurso.get() {
                None => view! { <Cargando mensaje="Cargando detalle del pedido…"/> }.into_any(),
                Some(Err(ErrorCliente::SinSesion)) => {
                    view! { <Cargando mensaje="Volviendo al acceso…"/> }.into_any()
                }
                Some(Err(err)) => {
                    view! {
                        <ErrorBloque mensaje=err.to_string() al_reintentar=reintentar/>
                    }
                    .into_any()
                }
                Some(Ok(pedido)) => view! { <ContenidoDetallePedido pedido=pedido/> }.into_any(),
            }}
        </div>
    }
}

#[component]
fn ContenidoDetallePedido(pedido: PedidoDetalle) -> impl IntoView {
    let (estado_txt, tono) = formato::estado_pedido(&pedido.estado);
    let fecha_compra = formato::fecha_corta(&pedido.creado_en);
    let subtitulo = match (&pedido.estado[..], pedido.entrega_estimada.as_deref()) {
        ("confirmado" | "preparado" | "en_camino", Some(fecha)) => {
            format!(
                "Comprado el {fecha_compra} · llegada estimada el {}",
                formato::fecha_dia_mes(fecha)
            )
        }
        _ => format!("Comprado el {fecha_compra}"),
    };

    let subtotal_txt = formato::clp(i64::from(pedido.subtotal));
    let descuento = pedido.descuento;
    let descuento_txt = format!("-{}", formato::clp(i64::from(descuento)));
    let despacho = pedido.despacho;
    let despacho_txt = if despacho == 0 {
        "Gratis".to_string()
    } else {
        formato::clp(i64::from(despacho))
    };
    let total_txt = formato::clp(i64::from(pedido.total));
    let total_banda = total_txt.clone();

    view! {
        <div class="grid gap-7">
            <Banda fondo=Fondo::Profundo class="px-6 py-8 sm:px-10">
                <div class="flex flex-wrap items-end justify-between gap-4">
                    <div class="grid gap-2.5">
                        <span class="font-mono text-[11.5px] tracking-[0.16em] text-lavanda-clara uppercase">
                            "Mi compra · Detalle de pedido"
                        </span>
                        <h1 class="titulo text-[34px] leading-[1.1] sm:text-[42px]">
                            "Pedido " {pedido.numero}
                        </h1>
                        <p class="text-[15px] text-lavanda-clara">{subtitulo}</p>
                    </div>
                    <div class="grid justify-items-start gap-2 sm:justify-items-end">
                        <Insignia texto=estado_txt tono=tono/>
                        <span class="titulo cifras text-[30px] leading-none">{total_banda}</span>
                    </div>
                </div>
            </Banda>

            <div class="mx-auto grid w-full max-w-5xl items-start gap-5 lg:grid-cols-[minmax(0,1.35fr)_minmax(0,1fr)]">
                // Columna izquierda: productos, totales y boleta asociada
                <div class="grid gap-5">
                    <section class="tarjeta-elevada overflow-hidden">
                        <div class="border-b border-divisor px-5 py-4">
                            <h2 class="text-base font-semibold">"Productos"</h2>
                        </div>
                        <ul>
                            {pedido
                                .items
                                .into_iter()
                                .map(|item| {
                                    let unitario = formato::clp(i64::from(item.precio_unitario));
                                    let sub = formato::clp(i64::from(item.subtotal));
                                    view! {
                                        <li class="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-4 border-t border-divisor px-5 py-3.5 first:border-t-0">
                                            <div class="grid min-w-0 gap-0.5">
                                                <span class="text-[14.5px] font-semibold text-fuerte">
                                                    {item.producto}
                                                </span>
                                                <span class="cifras font-mono text-xs text-debil">
                                                    {item.cantidad} " × " {unitario}
                                                </span>
                                            </div>
                                            <span class="cifras text-[15px] font-semibold text-fuerte">
                                                {sub}
                                            </span>
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                        <dl class="grid gap-2 border-t border-divisor bg-fondo px-5 py-4 text-sm">
                            <div class="flex items-center justify-between gap-4">
                                <dt class="text-debil">"Subtotal"</dt>
                                <dd class="cifras font-medium text-fuerte">{subtotal_txt}</dd>
                            </div>
                            {(descuento > 0).then(|| {
                                view! {
                                    <div class="flex items-center justify-between gap-4">
                                        <dt class="text-debil">"Descuento plan"</dt>
                                        <dd class="cifras font-semibold text-ok">{descuento_txt}</dd>
                                    </div>
                                }
                            })}
                            <div class="flex items-center justify-between gap-4">
                                <dt class="text-debil">"Despacho"</dt>
                                <dd
                                    class="cifras font-medium"
                                    class=("text-ok", despacho == 0)
                                    class=("text-fuerte", despacho > 0)
                                >
                                    {despacho_txt}
                                </dd>
                            </div>
                            <div class="mt-1 flex items-center justify-between gap-4 border-t border-divisor pt-3 text-base">
                                <dt class="font-semibold text-fuerte">"Total"</dt>
                                <dd class="cifras font-bold text-fuerte">{total_txt}</dd>
                            </div>
                        </dl>
                    </section>

                    <section class="tarjeta grid gap-3 p-5">
                        <span class="etq">"Boleta asociada"</span>
                        {match pedido.boleta {
                            Some(b) => {
                                let titulo_folio = match b.folio {
                                    Some(f) => format!("Boleta folio #{f}"),
                                    None => "Boleta por emitir".to_string(),
                                };
                                let monto = formato::clp(i64::from(b.monto));
                                let (est_txt, est_tono) = formato::estado_boleta(&b.estado, "");
                                view! {
                                    <div class="flex flex-wrap items-center justify-between gap-3">
                                        <div class="grid gap-1">
                                            <span class="text-[15px] font-semibold text-fuerte">
                                                {titulo_folio}
                                            </span>
                                            <div class="flex items-center gap-2">
                                                <span class="cifras text-sm font-semibold text-debil">
                                                    {monto}
                                                </span>
                                                <Insignia texto=est_txt tono=est_tono/>
                                            </div>
                                        </div>
                                        <A href="/portal/facturacion" attr:class="btn btn-2 btn-sm">
                                            <Icono glifo=Glifo::Boleta class="size-4"/>
                                            "Ver en facturación"
                                        </A>
                                    </div>
                                }
                                .into_any()
                            }
                            None => {
                                view! {
                                    <p class="text-sm text-debil">
                                        "Este pedido no tiene boleta asociada (se canceló antes de emitirse)."
                                    </p>
                                }
                                .into_any()
                            }
                        }}
                    </section>
                </div>

                // Columna derecha: seguimiento y dirección histórica
                <div class="grid gap-5">
                    <section class="tarjeta-elevada grid gap-4 p-5 sm:p-6">
                        <span class="etq">"Seguimiento del envío"</span>
                        <SeguimientoPedido
                            estado=pedido.estado
                            eventos=pedido.eventos
                            entrega_estimada=pedido.entrega_estimada
                            estilo=EstiloSeguimiento::SobreTarjeta
                        />
                    </section>

                    <section class="tarjeta grid gap-2.5 p-5">
                        <span class="etq">"Dirección de entrega"</span>
                        <div class="flex items-start gap-2.5 text-[14.5px] text-fuerte">
                            <Icono glifo=Glifo::Pin class="mt-0.5 size-4 text-marca"/>
                            <span>{pedido.direccion_entrega}</span>
                        </div>
                        <p class="text-xs text-debil">
                            "Dirección registrada al momento de la compra."
                        </p>
                    </section>
                </div>
            </div>
        </div>
    }
}
