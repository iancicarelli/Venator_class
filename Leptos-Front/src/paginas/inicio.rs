use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;
use leptos_router::NavigateOptions;

use crate::api::{
    self,
    tipos::{PedidoDetalle, PedidoResumen, PlanCatalogo, ResumenInicio, SuscripcionActual},
    ErrorCliente,
};
use crate::componentes::icono::{Glifo, Icono};
use crate::componentes::seguimiento::{EstiloSeguimiento, SeguimientoPedido};
use crate::componentes::ui::{
    Banda, Cargando, ErrorBloque, EstadoVacio, Fondo, Insignia, Metrica, Tono,
};
use crate::formato;
use crate::paginas::portal::ContextoAyuda;

/// Distribución en embudo ("triángulo invertido"): arriba lo más grande y ancho, y cada bloque
/// siguiente un poco más angosto y centrado, hasta terminar en una sola acción al centro.
#[component]
pub fn Inicio() -> impl IntoView {
    let navegar = use_navigate();
    let intento = RwSignal::new(0_u32);

    let recurso = LocalResource::new(move || {
        let _ = intento.get();
        async move { api::obtener_resumen().await }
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
            None => view! { <Cargando mensaje="Cargando resumen…"/> }.into_any(),
            Some(Err(ErrorCliente::SinSesion)) => {
                view! { <Cargando mensaje="Volviendo al acceso…"/> }.into_any()
            }
            Some(Err(err)) => {
                view! { <ErrorBloque mensaje=err.to_string() al_reintentar=reintentar/> }.into_any()
            }
            Some(Ok(resumen)) => view! { <ContenidoInicio resumen=resumen/> }.into_any(),
        }}
    }
}

#[component]
fn ContenidoInicio(resumen: ResumenInicio) -> impl IntoView {
    let ContextoAyuda(ayuda_abierta) = expect_context::<ContextoAyuda>();
    let metodo_texto = resumen
        .metodo_principal
        .as_ref()
        .map(|m| formato::marca_tarjeta(&m.marca, &m.ultimos4))
        .unwrap_or_else(|| "Sin medio de pago".to_string());

    let (proximo_valor, proximo_cuando) = match &resumen.proximo_cobro {
        Some(c) => (
            formato::clp(i64::from(c.monto)),
            Some(formato::cobro_relativo(&c.fecha)),
        ),
        None => ("$0".to_string(), None),
    };

    let compras_valor = formato::clp(resumen.comprado_anio);
    let pedidos_etiqueta = if resumen.pedidos_anio == 1 {
        "1 pedido".to_string()
    } else {
        format!("{} pedidos", resumen.pedidos_anio)
    };

    let es_gratis = resumen.suscripcion.plan_id == "gratis";
    let ahorro_etiqueta = if es_gratis {
        "Ahorro con tu plan".to_string()
    } else {
        format!("Ahorro con {}", resumen.suscripcion.plan_nombre)
    };
    let ahorro_valor = formato::clp(resumen.ahorro_estimado);
    let ahorro_detalle = if es_gratis {
        "Sube a Premium para sumar despachos gratis".to_string()
    } else {
        "Descuentos y despachos gratis".to_string()
    };

    view! {
        <div class="grid gap-7">
            <Bienvenida
                nombre_corto=resumen.usuario.nombre_corto.clone()
                plan_id=resumen.suscripcion.plan_id.clone()
                plan_nombre=resumen.suscripcion.plan_nombre.clone()
                pedido_activo=resumen.pedido_activo.clone()
            />

            <div class="grid gap-4 md:grid-cols-3">
                <Metrica etiqueta="Próximo cobro" valor=proximo_valor>
                    {match proximo_cuando {
                        Some(cuando) => {
                            view! {
                                <Insignia texto=cuando tono=Tono::Aviso/>
                                <span>{metodo_texto.clone()}</span>
                            }
                            .into_any()
                        }
                        None => view! { <span>"Sin cobros programados"</span> }.into_any(),
                    }}
                </Metrica>
                <Metrica etiqueta="Compras (12 meses)" valor=compras_valor>
                    <span>{pedidos_etiqueta}</span>
                </Metrica>
                <Metrica etiqueta=ahorro_etiqueta valor=ahorro_valor>
                    <span>{ahorro_detalle}</span>
                </Metrica>
            </div>

            <div class="mx-auto grid w-full max-w-5xl gap-4 lg:grid-cols-[minmax(0,1.35fr)_minmax(0,1fr)]">
                <ComprasRecientes pedidos=resumen.pedidos_recientes/>
                <TuPlan suscripcion=resumen.suscripcion/>
            </div>

            {resumen.plan_siguiente.map(|siguiente| {
                view! {
                    <div class="mx-auto w-full max-w-3xl">
                        <PromoPlan plan=siguiente/>
                    </div>
                }
            })}

            <div class="mx-auto grid max-w-md justify-items-center gap-3 pt-2 text-center">
                <span class="etq">"¿Algo no cuadra?"</span>
                <p class="text-[15px] text-debil">
                    "Si un pedido o una boleta no está como esperabas, te ayudamos a revisarlo."
                </p>
                <button
                    type="button"
                    class="btn btn-2 btn-sm"
                    on:click=move |_| ayuda_abierta.set(true)
                >
                    <Icono glifo=Glifo::Ayuda class="size-4"/>
                    "Centro de ayuda"
                </button>
            </div>
        </div>
    }
}

/// La banda principal: saludo, el pedido que viene en camino (si hay) y su seguimiento.
#[component]
fn Bienvenida(
    nombre_corto: String,
    plan_id: String,
    plan_nombre: String,
    pedido_activo: Option<PedidoDetalle>,
) -> impl IntoView {
    let mostrar_sticker = plan_id != "gratis";

    view! {
        <Banda fondo=Fondo::Profundo class="px-6 py-8 sm:px-10 sm:py-10">
            {mostrar_sticker.then(|| {
                view! {
                    <span
                        aria-hidden="true"
                        class="absolute top-5 right-5 hidden size-20 rotate-12 place-items-center rounded-full bg-rosa text-center font-mono text-[10px] leading-tight font-semibold tracking-[0.12em] text-blanco uppercase shadow-media sm:grid"
                    >
                        "Cliente" <br/> {plan_nombre.clone()}
                    </span>
                }
            })}

            {match pedido_activo {
                Some(pedido) => {
                    let (etiqueta_estado, _) = formato::estado_pedido(&pedido.estado);
                    let titulo_estado = match pedido.entrega_estimada.as_deref() {
                        Some(fecha) => format!(
                            "Hola, {nombre_corto}. Tu pedido llega el {}.",
                            formato::fecha_dia_mes(fecha)
                        ),
                        None => format!("Hola, {nombre_corto}. Tu pedido está en curso."),
                    };
                    let productos: Vec<String> =
                        pedido.items.iter().map(|i| i.producto.clone()).collect();
                    let linea_productos = format!(
                        "{} — {}",
                        productos.join(" · "),
                        formato::clp(i64::from(pedido.total))
                    );
                    let ruta_detalle = format!("/portal/pedidos/{}", pedido.numero);

                    view! {
                        <div class="grid gap-8 lg:grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)] lg:items-end">
                            <div class="grid content-start gap-4">
                                <span class="font-mono text-[11.5px] tracking-[0.16em] text-lavanda-clara uppercase">
                                    "Pedido " {pedido.numero} " · " {etiqueta_estado}
                                </span>
                                <h1 class="titulo text-[34px] leading-[1.1] sm:text-[44px]">
                                    {titulo_estado}
                                </h1>
                                <p class="max-w-[52ch] text-[15px] text-lavanda-clara">
                                    {linea_productos}
                                </p>
                                <div class="flex flex-wrap gap-2 pt-1">
                                    <A href=ruta_detalle attr:class="btn btn-inverso">
                                        <Icono glifo=Glifo::Camion class="size-4"/>
                                        "Ver seguimiento"
                                    </A>
                                    <A href="/portal/pedidos" attr:class="btn btn-claro">
                                        "Mis pedidos"
                                    </A>
                                </div>
                            </div>

                            <SeguimientoPedido
                                estado=pedido.estado
                                eventos=pedido.eventos
                                entrega_estimada=pedido.entrega_estimada
                                estilo=EstiloSeguimiento::SobreBanda
                            />
                        </div>
                    }
                    .into_any()
                }
                None => {
                    view! {
                        <div class="grid max-w-2xl content-start gap-4">
                            <span class="font-mono text-[11.5px] tracking-[0.16em] text-lavanda-clara uppercase">
                                "Portal de clientes · Plan " {plan_nombre}
                            </span>
                            <h1 class="titulo text-[34px] leading-[1.1] sm:text-[44px]">
                                "Hola, " {nombre_corto} ". Todo al día en tu cuenta."
                            </h1>
                            <p class="max-w-[52ch] text-[15px] text-lavanda-clara">
                                "No tienes pedidos en camino en este momento. Puedes revisar tu historial de compras o tus boletas emitidas."
                            </p>
                            <div class="flex flex-wrap gap-2 pt-1">
                                <A href="/portal/pedidos" attr:class="btn btn-inverso">
                                    <Icono glifo=Glifo::Caja class="size-4"/>
                                    "Mis pedidos"
                                </A>
                                <A href="/portal/facturacion" attr:class="btn btn-claro">
                                    "Ver boletas"
                                </A>
                            </div>
                        </div>
                    }
                    .into_any()
                }
            }}
        </Banda>
    }
}

#[component]
fn TuPlan(suscripcion: SuscripcionActual) -> impl IntoView {
    let precio_texto = if suscripcion.precio_mensual == 0 {
        "Sin costo".to_string()
    } else {
        formato::clp(i64::from(suscripcion.precio_mensual))
    };
    let es_pago = suscripcion.precio_mensual > 0;
    let detalle_renovacion = match (
        suscripcion.estado.as_str(),
        suscripcion.renueva_el.as_deref(),
    ) {
        ("cancelada", Some(fecha)) => format!(
            "Cancelada · activa hasta el {}",
            formato::fecha_corta(fecha)
        ),
        (_, Some(fecha)) => format!("Se renueva el {}", formato::fecha_corta(fecha)),
        _ => "Sin vencimiento ni cobros mensuales".to_string(),
    };

    view! {
        <section class="tarjeta elevable grid content-start gap-4 p-5 sm:p-6">
            <div class="grid gap-1">
                <span class="etq">"Tu suscripción"</span>
                <div class="flex items-baseline justify-between gap-3">
                    <h2 class="titulo text-[30px]">{suscripcion.plan_nombre}</h2>
                    <span class="cifras text-sm text-debil">
                        <b class="text-fuerte">{precio_texto}</b>
                        {es_pago.then_some(" / mes")}
                    </span>
                </div>
                <p class="text-[13px] text-debil">{detalle_renovacion}</p>
            </div>
            <ul class="grid gap-2 text-sm">
                {suscripcion
                    .beneficios
                    .into_iter()
                    .map(|beneficio| {
                        view! {
                            <li class="flex items-start gap-2.5">
                                <Icono glifo=Glifo::Check class="mt-0.5 size-4 text-ok"/>
                                {beneficio}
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
/// Cada fila abre directamente el detalle del pedido.
#[component]
fn ComprasRecientes(pedidos: Vec<PedidoResumen>) -> impl IntoView {
    view! {
        <section class="tarjeta-elevada overflow-hidden">
            <div class="flex items-center justify-between gap-3 border-b border-divisor px-5 py-4">
                <h2 class="text-base font-semibold">"Compras recientes"</h2>
                <A href="/portal/pedidos" attr:class="btn btn-3 btn-sm text-marca">
                    "Ver todos"
                    <Icono glifo=Glifo::ChevronDerecha class="size-4"/>
                </A>
            </div>
            {if pedidos.is_empty() {
                view! {
                    <EstadoVacio
                        titulo="Sin compras anteriores"
                        detalle="Aquí aparecerá el historial de tus pedidos anteriores."
                        glifo=Glifo::Caja
                    />
                }
                .into_any()
            } else {
                view! {
                    <ul>
                        {pedidos
                            .into_iter()
                            .map(|pedido| {
                                let (etiqueta, tono) = formato::estado_pedido(&pedido.estado);
                                let fecha = formato::fecha_corta(&pedido.creado_en);
                                let total = formato::clp(i64::from(pedido.total));
                                let ruta = format!("/portal/pedidos/{}", pedido.numero);
                                view! {
                                    <li class="border-t border-divisor first:border-t-0">
                                        <A
                                            href=ruta
                                            attr:class="group grid grid-cols-[minmax(0,1fr)_auto] items-center gap-5 px-5 py-3.5 text-fuerte no-underline transition-colors hover:bg-fondo"
                                        >
                                            <div class="grid min-w-0 gap-0.5">
                                                <span class="truncate text-[14.5px] font-semibold group-hover:text-marca">
                                                    {pedido.resumen_productos}
                                                </span>
                                                <span class="truncate font-mono text-xs text-debil">
                                                    {pedido.numero} " · " {fecha}
                                                </span>
                                            </div>
                                            <div class="flex items-center gap-3">
                                                <div class="grid justify-items-end gap-1">
                                                    <span class="cifras text-base font-bold">{total}</span>
                                                    <Insignia texto=etiqueta tono=tono/>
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
            }}
        </section>
    }
}

/// Banner promocional del siguiente plan superior. Se oculta para clientes que ya están en Ultra.
#[component]
fn PromoPlan(plan: PlanCatalogo) -> impl IntoView {
    let (visible, set_visible) = signal(true);
    let plan = StoredValue::new(plan);

    view! {
        <Show when=move || visible.get()>
            {move || {
                let p = plan.get_value();
                let precio = formato::clp(i64::from(p.precio_mensual));
                view! {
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
                                    "Plan " {p.nombre.clone()} " · " {precio} " / mes"
                                </span>
                                <p class="titulo text-[22px] leading-snug">{p.gancho}</p>
                            </div>
                            <A href="/portal/suscripcion" attr:class="btn btn-inverso">
                                "Conocer " {p.nombre}
                            </A>
                        </div>
                    </Banda>
                }
            }}
        </Show>
    }
}
