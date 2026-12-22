//! Suscripción: plan actual, comparador de planes y acciones de cambio, cancelación y reactivación.

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;
use leptos_router::NavigateOptions;

use crate::api::{
    self,
    tipos::{PlanCatalogo, ResumenSuscripcion},
    ErrorCliente,
};
use crate::componentes::icono::{Glifo, Icono};
use crate::componentes::ui::{
    Banda, Cargando, ContextoToast, ErrorBloque, Fondo, Insignia, Modal, Tono,
};
use crate::formato;
use crate::paginas::portal::ContextoSesion;

#[derive(Clone, PartialEq)]
enum AccionPlan {
    Cambiar {
        plan_id: String,
        nombre: String,
        precio_mensual: i32,
        diferencia: i64,
    },
    Cancelar {
        nombre: String,
        renueva_el: Option<String>,
    },
    Reactivar {
        nombre: String,
        precio_mensual: i32,
    },
}

#[component]
pub fn Suscripcion() -> impl IntoView {
    let navegar = use_navigate();
    let intento = RwSignal::new(0_u32);
    let datos = RwSignal::new(None::<ResumenSuscripcion>);

    let recurso = LocalResource::new(move || {
        let _ = intento.get();
        async move { api::obtener_suscripcion().await }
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
                return view! { <ContenidoSuscripcion datos=datos/> }.into_any();
            }
            match recurso.get() {
                None => view! { <Cargando mensaje="Cargando tu suscripción…"/> }.into_any(),
                Some(Err(ErrorCliente::SinSesion)) => {
                    view! { <Cargando mensaje="Volviendo al acceso…"/> }.into_any()
                }
                Some(Err(err)) => {
                    view! { <ErrorBloque mensaje=err.to_string() al_reintentar=reintentar/> }
                        .into_any()
                }
                Some(Ok(_)) => view! { <Cargando mensaje="Cargando tu suscripción…"/> }.into_any(),
            }
        }}
    }
}

#[component]
fn ContenidoSuscripcion(datos: RwSignal<Option<ResumenSuscripcion>>) -> impl IntoView {
    let sesion = expect_context::<ContextoSesion>();
    let toasts = expect_context::<ContextoToast>();
    let navegar = use_navigate();

    let accion_pendiente = RwSignal::new(None::<AccionPlan>);
    let guardando = RwSignal::new(false);

    let modal_abierto = Signal::derive(move || accion_pendiente.get().is_some());
    let cerrar_modal = Callback::new(move |_| {
        if !guardando.get_untracked() {
            accion_pendiente.set(None);
        }
    });

    let confirmar = Callback::new(move |_: ()| {
        let Some(accion) = accion_pendiente.get_untracked() else {
            return;
        };
        if guardando.get_untracked() {
            return;
        }
        guardando.set(true);
        let navegar = navegar.clone();
        spawn_local(async move {
            let (resultado, mensaje_ok) = match accion {
                AccionPlan::Cambiar {
                    plan_id, nombre, ..
                } => (
                    api::cambiar_plan(&plan_id).await,
                    format!("Cambiaste al plan {nombre}."),
                ),
                AccionPlan::Cancelar { nombre, .. } => (
                    api::cancelar_suscripcion().await,
                    format!("Suscripción {nombre} cancelada."),
                ),
                AccionPlan::Reactivar { nombre, .. } => (
                    api::reactivar_suscripcion().await,
                    format!("Suscripción {nombre} reactivada."),
                ),
            };
            guardando.set(false);
            match resultado {
                Ok(nuevo) => {
                    datos.set(Some(nuevo));
                    accion_pendiente.set(None);
                    sesion.recargar.run(());
                    toasts.ok(mensaje_ok);
                }
                Err(ErrorCliente::SinSesion) => {
                    navegar(
                        "/",
                        NavigateOptions {
                            replace: true,
                            ..Default::default()
                        },
                    );
                }
                Err(err) => {
                    toasts.error(err.to_string());
                }
            }
        });
    });

    view! {
        {move || {
            let Some(resumen) = datos.get() else {
                return view! { <Cargando mensaje="Cargando tu suscripción…"/> }.into_any();
            };
            let actual = resumen.actual;
            let plan_actual_id = actual.plan_id.clone();
            let estado_actual = actual.estado.clone();
            let precio_actual = actual.precio_mensual;
            let nombre_actual = actual.plan_nombre.clone();
            let renueva_actual = actual.renueva_el.clone();

            let (estado_txt, estado_tono) = match actual.estado.as_str() {
                "cancelada" => ("Cancelada", Tono::Aviso),
                _ => ("Activa", Tono::Ok),
            };

            let precio_banda = if actual.precio_mensual == 0 {
                "Sin costo".to_string()
            } else {
                format!("{} / mes", formato::clp(i64::from(actual.precio_mensual)))
            };

            let detalle_renovacion = match (actual.estado.as_str(), actual.renueva_el.as_deref()) {
                ("cancelada", Some(fecha)) => format!(
                    "Mantienes tus beneficios hasta el {} ({}).",
                    formato::fecha_corta(fecha),
                    formato::cobro_relativo(fecha)
                ),
                (_, Some(fecha)) => format!(
                    "Próxima renovación el {} ({}).",
                    formato::fecha_corta(fecha),
                    formato::cobro_relativo(fecha)
                ),
                _ => "Sin cobros mensuales ni renovaciones automáticas.".to_string(),
            };

            let desde_txt = formato::fecha_corta(&actual.desde);
            let es_pago = actual.plan_id != "gratis";
            let esta_cancelada = actual.estado == "cancelada";

            view! {
                <div class="grid gap-7">
                    <Banda fondo=Fondo::Profundo class="px-6 py-8 sm:px-10">
                        <div class="flex flex-wrap items-end justify-between gap-6">
                            <div class="grid max-w-2xl gap-3">
                                <span class="font-mono text-[11.5px] tracking-[0.16em] text-lavanda-clara uppercase">
                                    "Mi compra · Suscripción"
                                </span>
                                <div class="flex flex-wrap items-center gap-3">
                                    <h1 class="titulo text-[34px] leading-[1.1] sm:text-[42px]">
                                        "Plan " {nombre_actual.clone()}
                                    </h1>
                                    <Insignia texto=estado_txt tono=estado_tono/>
                                </div>
                                <p class="text-[15px] text-lavanda-clara">{detalle_renovacion}</p>
                                <p class="font-mono text-xs text-lavanda-clara/85">
                                    "Miembro desde " {desde_txt}
                                </p>
                            </div>
                            <div class="grid justify-items-start gap-2 sm:justify-items-end">
                                <span class="font-mono text-[11px] tracking-[0.14em] text-lavanda-clara uppercase">
                                    "Tarifa actual"
                                </span>
                                <span class="titulo cifras text-[30px] leading-none">
                                    {precio_banda}
                                </span>
                                <div class="mt-1 flex flex-wrap gap-2">
                                    {es_pago.then(|| {
                                        let nombre_btn = nombre_actual.clone();
                                        let renueva_btn = renueva_actual.clone();
                                        if esta_cancelada {
                                            view! {
                                                <button
                                                    type="button"
                                                    class="btn btn-inverso btn-sm"
                                                    on:click=move |_| {
                                                        accion_pendiente.set(Some(
                                                            AccionPlan::Reactivar {
                                                                nombre: nombre_btn.clone(),
                                                                precio_mensual: precio_actual,
                                                            },
                                                        ));
                                                    }
                                                >
                                                    "Reactivar suscripción"
                                                </button>
                                            }
                                            .into_any()
                                        } else {
                                            view! {
                                                <button
                                                    type="button"
                                                    class="btn btn-claro btn-sm"
                                                    on:click=move |_| {
                                                        accion_pendiente.set(Some(
                                                            AccionPlan::Cancelar {
                                                                nombre: nombre_btn.clone(),
                                                                renueva_el: renueva_btn.clone(),
                                                            },
                                                        ));
                                                    }
                                                >
                                                    "Cancelar suscripción"
                                                </button>
                                            }
                                            .into_any()
                                        }
                                    })}
                                    <A href="/portal/facturacion" attr:class="btn btn-claro btn-sm">
                                        <Icono glifo=Glifo::Boleta class="size-4"/>
                                        "Ver cobros"
                                    </A>
                                </div>
                            </div>
                        </div>
                    </Banda>

                    <section class="grid gap-4">
                        <div class="grid gap-1 text-center">
                            <span class="etq">"Comparar planes"</span>
                            <h2 class="titulo text-[28px] leading-tight">
                                "Elige el nivel de beneficios que mejor te calza"
                            </h2>
                        </div>

                        <div class="grid gap-4 lg:grid-cols-3">
                            {resumen
                                .planes
                                .into_iter()
                                .map(|plan| {
                                    let es_actual = plan.id == plan_actual_id;
                                    let es_actual_activo = es_actual && estado_actual == "activa";
                                    view! {
                                        <TarjetaPlan
                                            plan=plan
                                            es_actual=es_actual
                                            es_actual_activo=es_actual_activo
                                            precio_actual=precio_actual
                                            al_elegir=Callback::new(move |acc| {
                                                accion_pendiente.set(Some(acc));
                                            })
                                        />
                                    }
                                })
                                .collect_view()}
                        </div>
                    </section>

                    <p class="mx-auto max-w-lg text-center font-mono text-xs text-debil">
                        "Planes de demostración · los cambios persisten en tu sesión sin generar cobros reales."
                    </p>
                </div>
            }
            .into_any()
        }}

        <Modal
            abierto=modal_abierto
            titulo="Confirmar cambio de suscripción"
            al_cerrar=cerrar_modal
        >
            {move || {
                accion_pendiente.get().map(|accion| {
                    let (descripcion, detalle, etiqueta_btn) = match accion {
                        AccionPlan::Cambiar {
                            ref nombre,
                            precio_mensual,
                            diferencia,
                            ..
                        } => {
                            let desc = if precio_mensual == 0 {
                                format!("Pasarás al plan {nombre} sin cobro mensual.")
                            } else {
                                format!(
                                    "Tu suscripción pasará al plan {nombre} por {} / mes.",
                                    formato::clp(i64::from(precio_mensual))
                                )
                            };
                            let det = if precio_mensual == 0 {
                                "Se eliminará el próximo cobro pendiente de suscripción."
                                    .to_string()
                            } else if diferencia > 0 {
                                format!(
                                    "Diferencia mensual: +{} respecto a tu plan actual. Se actualizará tu próximo cobro en Facturación.",
                                    formato::clp(diferencia)
                                )
                            } else {
                                format!(
                                    "Ahorrarás {} al mes. Se actualizará tu próximo cobro en Facturación.",
                                    formato::clp(-diferencia)
                                )
                            };
                            (desc, det, format!("Cambiar a {nombre}"))
                        }
                        AccionPlan::Cancelar {
                            ref nombre,
                            ref renueva_el,
                        } => {
                            let desc = format!("¿Quieres cancelar tu suscripción {nombre}?");
                            let det = match renueva_el.as_deref() {
                                Some(f) => format!(
                                    "Conservarás tus beneficios hasta el {} y no se programará el próximo cobro.",
                                    formato::fecha_corta(f)
                                ),
                                None => "No se programarán nuevos cobros mensuales.".to_string(),
                            };
                            (desc, det, "Confirmar cancelación".to_string())
                        }
                        AccionPlan::Reactivar {
                            ref nombre,
                            precio_mensual,
                        } => (
                            format!("¿Reactivar tu suscripción {nombre}?"),
                            format!(
                                "Se volverá a programar tu renovación mensual de {} / mes.",
                                formato::clp(i64::from(precio_mensual))
                            ),
                            "Reactivar plan".to_string(),
                        ),
                    };

                    view! {
                        <div class="grid gap-4">
                            <p class="text-[15px] font-semibold text-fuerte">{descripcion}</p>
                            <p class="text-sm text-debil">{detalle}</p>
                            <div class="flex flex-wrap justify-end gap-2 pt-2">
                                <button
                                    type="button"
                                    class="btn btn-2 btn-sm"
                                    disabled=move || guardando.get()
                                    on:click=move |_| cerrar_modal.run(())
                                >
                                    "Volver"
                                </button>
                                <button
                                    type="button"
                                    class="btn btn-1 btn-sm disabled:opacity-60"
                                    disabled=move || guardando.get()
                                    on:click=move |_| confirmar.run(())
                                >
                                    {move || {
                                        if guardando.get() {
                                            "Guardando…".to_string()
                                        } else {
                                            etiqueta_btn.clone()
                                        }
                                    }}
                                </button>
                            </div>
                        </div>
                    }
                })
            }}
        </Modal>
    }
}

#[component]
fn TarjetaPlan(
    plan: PlanCatalogo,
    es_actual: bool,
    es_actual_activo: bool,
    precio_actual: i32,
    al_elegir: Callback<AccionPlan>,
) -> impl IntoView {
    let diferencia = i64::from(plan.precio_mensual) - i64::from(precio_actual);
    let precio_txt = if plan.precio_mensual == 0 {
        "$0".to_string()
    } else {
        formato::clp(i64::from(plan.precio_mensual))
    };

    let (badge_diff, tono_diff) = if es_actual {
        ("Tu plan actual".to_string(), Tono::Ok)
    } else if diferencia > 0 {
        (format!("+{} / mes", formato::clp(diferencia)), Tono::Aviso)
    } else {
        (
            format!("Ahorras {} / mes", formato::clp(-diferencia)),
            Tono::Neutro,
        )
    };

    let clase_tarjeta = if es_actual {
        "tarjeta-elevada grid content-between gap-5 border-2 border-marca p-6"
    } else {
        "tarjeta elevable grid content-between gap-5 p-6"
    };

    let plan_id = plan.id.clone();
    let plan_nombre = plan.nombre.clone();
    let precio_mensual = plan.precio_mensual;
    let clase_boton = if diferencia > 0 {
        "btn btn-1 btn-block"
    } else {
        "btn btn-2 btn-block"
    };

    view! {
        <article class=clase_tarjeta>
            <div class="grid gap-4">
                <div class="flex items-start justify-between gap-3">
                    <div class="grid gap-1">
                        <span class="etq">{plan.id}</span>
                        <h3 class="titulo text-[28px] leading-none">{plan.nombre}</h3>
                    </div>
                    <Insignia texto=badge_diff tono=tono_diff/>
                </div>

                <div class="flex items-baseline gap-1.5 border-b border-divisor pb-4">
                    <b class="titulo cifras text-[34px] leading-none">{precio_txt}</b>
                    <span class="text-sm text-debil">"/ mes"</span>
                </div>

                <p class="text-sm text-debil">{plan.gancho}</p>

                <ul class="grid gap-2.5 text-sm">
                    {plan
                        .beneficios
                        .into_iter()
                        .map(|b| {
                            view! {
                                <li class="flex items-start gap-2.5">
                                    <Icono glifo=Glifo::Check class="mt-0.5 size-4 text-ok"/>
                                    <span>{b}</span>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </div>

            <div class="border-t border-divisor pt-4">
                {if es_actual_activo {
                    view! {
                        <button
                            type="button"
                            class="btn btn-2 btn-block cursor-default opacity-60"
                            disabled=true
                        >
                            "Plan vigente"
                        </button>
                    }
                    .into_any()
                } else if es_actual {
                    let nombre_r = plan_nombre.clone();
                    view! {
                        <button
                            type="button"
                            class="btn btn-1 btn-block"
                            on:click=move |_| {
                                al_elegir.run(AccionPlan::Reactivar {
                                    nombre: nombre_r.clone(),
                                    precio_mensual,
                                });
                            }
                        >
                            "Reactivar " {plan_nombre.clone()}
                        </button>
                    }
                    .into_any()
                } else {
                    let pid = plan_id.clone();
                    let pnom = plan_nombre.clone();
                    view! {
                        <button
                            type="button"
                            class=clase_boton
                            on:click=move |_| {
                                al_elegir.run(AccionPlan::Cambiar {
                                    plan_id: pid.clone(),
                                    nombre: pnom.clone(),
                                    precio_mensual,
                                    diferencia,
                                });
                            }
                        >
                            "Cambiar a " {plan_nombre.clone()}
                        </button>
                    }
                    .into_any()
                }}
            </div>
        </article>
    }
}
