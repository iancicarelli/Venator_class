//! Entrada a la demo. Sin credenciales ni registro: se elige un perfil ficticio (con Martina
//! preseleccionada para entrar en un clic) y el backend clona la plantilla en una sesión aislada.

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_navigate;

use crate::api::{self, tipos::PlantillaDemo};
use crate::componentes::icono::{Glifo, Icono};
use crate::componentes::ui::{Banda, Cargando, ErrorBloque, Fondo, Insignia, Marca, Tono};
use crate::formato;
use crate::navegacion::RUTA_INICIO;

const PUEDES: &[&str] = &[
    "Seguir un pedido en camino y revisar tu historial de compras",
    "Revisar y filtrar tus boletas de compras y suscripción",
    "Probar distintos planes: Gratis, Premium y Ultra",
];

#[component]
pub fn Login() -> impl IntoView {
    let navegar = use_navigate();
    let intento = RwSignal::new(0_u32);
    let seleccionada = RwSignal::new(None::<i64>);
    let entrando = RwSignal::new(false);
    let error_entrar = RwSignal::new(None::<String>);
    let sesion_terminada = api::tomar_aviso_sesion_terminada();

    let plantillas = LocalResource::new(move || {
        let _ = intento.get();
        async move { api::listar_plantillas().await }
    });

    // Preseleccionar la primera plantilla (Martina Fuentes) apenas carga la lista.
    Effect::new(move |_| {
        if seleccionada.get_untracked().is_none() {
            if let Some(Ok(lista)) = plantillas.get() {
                if let Some(primera) = lista.first() {
                    seleccionada.set(Some(primera.id));
                }
            }
        }
    });

    let entrar = move |_| {
        if entrando.get_untracked() {
            return;
        }
        entrando.set(true);
        error_entrar.set(None);
        let id = seleccionada.get_untracked();
        let navegar = navegar.clone();
        spawn_local(async move {
            match api::entrar_demo(id).await {
                Ok(_) => {
                    entrando.set(false);
                    navegar(RUTA_INICIO, Default::default());
                }
                Err(err) => {
                    entrando.set(false);
                    error_entrar.set(Some(err.to_string()));
                }
            }
        });
    };

    let reintentar = Callback::new(move |_| intento.update(|n| *n += 1));

    view! {
        <main class="flex min-h-dvh flex-col items-center justify-center px-4 py-10">
            <div class="grid w-full max-w-[490px] gap-5">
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

                {sesion_terminada
                    .then(|| {
                        view! {
                            <p
                                role="status"
                                class="rounded-2xl bg-aviso-fondo px-4 py-3 text-sm font-medium text-aviso"
                            >
                                "Tu sesión de demo terminó. Cada visita dura un tiempo limitado y sus cambios se borran: vuelve a entrar cuando quieras."
                            </p>
                        }
                    })}

                {move || match plantillas.get() {
                    None => view! { <Cargando mensaje="Cargando perfiles demo…"/> }.into_any(),
                    Some(Err(err)) => {
                        view! {
                            <ErrorBloque mensaje=err.to_string() al_reintentar=reintentar/>
                        }
                        .into_any()
                    }
                    Some(Ok(lista)) => {
                        let lista_boton = lista.clone();
                        view! {
                            <section class="tarjeta-elevada grid gap-5 p-6 sm:p-7">
                                <p class="text-[15px] text-debil">
                                    "Elige un perfil ficticio para recorrer el portal en una sesión aislada. No necesitas cuenta ni clave."
                                </p>

                                <div
                                    class="grid gap-2.5"
                                    role="radiogroup"
                                    aria-label="Perfil de demostración"
                                >
                                    {lista
                                        .into_iter()
                                        .map(|p| view! { <OpcionPerfil plantilla=p seleccionada=seleccionada/> })
                                        .collect_view()}
                                </div>

                                <ul class="grid gap-2 border-y border-divisor py-4 text-[14px] text-debil">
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

                                {move || {
                                    error_entrar.get().map(|msg| {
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

                                <button
                                    type="button"
                                    class="btn btn-1 btn-block py-3 text-[15px] disabled:opacity-60"
                                    disabled=move || entrando.get()
                                    on:click=entrar.clone()
                                >
                                    {move || {
                                        if entrando.get() {
                                            "Preparando sesión…".to_string()
                                        } else {
                                            let elegido = lista_boton
                                                .iter()
                                                .find(|p| Some(p.id) == seleccionada.get())
                                                .or_else(|| lista_boton.first());
                                            match elegido {
                                                Some(p) => format!("Entrar como {}", p.nombre_corto),
                                                None => "Entrar a la demo".to_string(),
                                            }
                                        }
                                    }}
                                    <Icono glifo=Glifo::ChevronDerecha class="size-4"/>
                                </button>
                            </section>
                        }
                        .into_any()
                    }
                }}

                <p class="text-center font-mono text-xs text-debil">
                    "Proyecto de portafolio · todos los datos son ficticios"
                </p>
            </div>
        </main>
    }
}

#[component]
fn OpcionPerfil(plantilla: PlantillaDemo, seleccionada: RwSignal<Option<i64>>) -> impl IntoView {
    let id = plantilla.id;
    let tono_plan = match plantilla.plan_id.as_str() {
        "ultra" => Tono::Ok,
        "premium" => Tono::Aviso,
        _ => Tono::Neutro,
    };
    let precio = if plantilla.plan_precio == 0 {
        "Sin costo".to_string()
    } else {
        format!("{} / mes", formato::clp(i64::from(plantilla.plan_precio)))
    };
    let ini = formato::iniciales(&plantilla.nombre);

    view! {
        <button
            type="button"
            role="radio"
            aria-checked=move || (seleccionada.get() == Some(id)).to_string()
            class="flex w-full cursor-pointer items-center gap-3.5 rounded-2xl border p-3.5 text-left transition-colors"
            class=("border-marca", move || seleccionada.get() == Some(id))
            class=("bg-marca-tinte", move || seleccionada.get() == Some(id))
            class=("border-borde", move || seleccionada.get() != Some(id))
            class=("bg-tarjeta", move || seleccionada.get() != Some(id))
            class=("hover:bg-fondo", move || seleccionada.get() != Some(id))
            on:click=move |_| seleccionada.set(Some(id))
        >
            <span
                class="grid size-10 shrink-0 place-items-center rounded-full bg-tinta text-xs font-bold text-blanco"
                aria-hidden="true"
            >
                {ini}
            </span>
            <div class="grid min-w-0 flex-1 gap-0.5">
                <div class="flex flex-wrap items-center gap-2">
                    <span class="text-[14.5px] font-semibold text-fuerte">{plantilla.nombre}</span>
                    <Insignia texto=plantilla.plan_nombre tono=tono_plan/>
                </div>
                <span class="truncate text-xs text-debil">
                    {precio} " · " {plantilla.plan_gancho}
                </span>
            </div>
        </button>
    }
}
