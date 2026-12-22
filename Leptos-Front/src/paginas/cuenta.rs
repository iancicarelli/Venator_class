//! Mi cuenta: edición de datos personales, libreta de direcciones y switches de preferencias.

use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_navigate;
use leptos_router::NavigateOptions;

use crate::api::{
    self,
    tipos::{CuentaCliente, EntradaDireccion, EntradaPerfil, PreferenciasAvisos},
    ErrorCliente,
};
use crate::componentes::icono::{Glifo, Icono};
use crate::componentes::ui::{
    Banda, Cargando, ContextoToast, ErrorBloque, EstadoVacio, Fondo, Insignia, Modal, Tono,
};
use crate::formato;
use crate::paginas::portal::ContextoSesion;

#[component]
pub fn Cuenta() -> impl IntoView {
    let navegar = use_navigate();
    let intento = RwSignal::new(0_u32);
    let datos = RwSignal::new(None::<CuentaCliente>);

    let recurso = LocalResource::new(move || {
        let _ = intento.get();
        async move { api::obtener_cuenta().await }
    });

    Effect::new(move |_| match recurso.get() {
        Some(Ok(c)) => datos.set(Some(c)),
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
                return view! { <ContenidoCuenta datos=datos/> }.into_any();
            }
            match recurso.get() {
                None => view! { <Cargando mensaje="Cargando tu cuenta…"/> }.into_any(),
                Some(Err(ErrorCliente::SinSesion)) => {
                    view! { <Cargando mensaje="Volviendo al acceso…"/> }.into_any()
                }
                Some(Err(err)) => {
                    view! { <ErrorBloque mensaje=err.to_string() al_reintentar=reintentar/> }
                        .into_any()
                }
                Some(Ok(_)) => view! { <Cargando mensaje="Cargando tu cuenta…"/> }.into_any(),
            }
        }}
    }
}

#[component]
fn ContenidoCuenta(datos: RwSignal<Option<CuentaCliente>>) -> impl IntoView {
    view! {
        <div class="grid gap-7">
            {move || {
                datos.get().map(|cuenta| {
                    let ini = formato::iniciales(&cuenta.perfil.nombre);
                    let nombre = cuenta.perfil.nombre;
                    let correo = cuenta.perfil.correo;
                    view! {
                        <Banda fondo=Fondo::Profundo class="px-6 py-8 sm:px-10">
                            <div class="flex flex-wrap items-center gap-5">
                                <span
                                    aria-hidden="true"
                                    class="grid size-16 shrink-0 place-items-center rounded-2xl border border-brillo bg-brillo font-titulo text-2xl font-semibold text-blanco"
                                >
                                    {ini}
                                </span>
                                <div class="grid min-w-0 gap-1.5">
                                    <span class="font-mono text-[11.5px] tracking-[0.16em] text-lavanda-clara uppercase">
                                        "Cuenta · Mi cuenta"
                                    </span>
                                    <h1 class="titulo text-[32px] leading-[1.1] sm:text-[40px]">
                                        {nombre}
                                    </h1>
                                    <p class="text-[15px] text-lavanda-clara">{correo}</p>
                                </div>
                            </div>
                        </Banda>
                    }
                })
            }}

            <div class="mx-auto grid w-full max-w-4xl gap-5">
                <TarjetaPerfil datos=datos/>
                <TarjetaDirecciones datos=datos/>
                <TarjetaPreferencias datos=datos/>
            </div>

            <p class="mx-auto max-w-md text-center font-mono text-xs text-debil">
                "Los cambios se guardan solo en tu copia de sesión de demostración."
            </p>
        </div>
    }
}

#[component]
fn TarjetaPerfil(datos: RwSignal<Option<CuentaCliente>>) -> impl IntoView {
    let sesion = expect_context::<ContextoSesion>();
    let toasts = expect_context::<ContextoToast>();
    let navegar = use_navigate();

    let inicial = datos.get_untracked().map(|c| c.perfil);
    let nombre = RwSignal::new(
        inicial
            .as_ref()
            .map(|p| p.nombre.clone())
            .unwrap_or_default(),
    );
    let nombre_corto = RwSignal::new(
        inicial
            .as_ref()
            .map(|p| p.nombre_corto.clone())
            .unwrap_or_default(),
    );
    let correo = RwSignal::new(
        inicial
            .as_ref()
            .map(|p| p.correo.clone())
            .unwrap_or_default(),
    );
    let telefono = RwSignal::new(
        inicial
            .as_ref()
            .and_then(|p| p.telefono.clone())
            .unwrap_or_default(),
    );

    let guardando = RwSignal::new(false);
    let error_form = RwSignal::new(None::<String>);

    let guardar = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        if guardando.get_untracked() {
            return;
        }
        error_form.set(None);
        let entrada = EntradaPerfil {
            nombre: nombre.get_untracked(),
            nombre_corto: nombre_corto.get_untracked(),
            correo: correo.get_untracked(),
            telefono: {
                let t = telefono.get_untracked();
                if t.trim().is_empty() {
                    None
                } else {
                    Some(t)
                }
            },
        };
        guardando.set(true);
        let navegar = navegar.clone();
        spawn_local(async move {
            let res = api::actualizar_perfil(&entrada).await;
            guardando.set(false);
            match res {
                Ok(actualizada) => {
                    nombre.set(actualizada.perfil.nombre.clone());
                    nombre_corto.set(actualizada.perfil.nombre_corto.clone());
                    correo.set(actualizada.perfil.correo.clone());
                    telefono.set(actualizada.perfil.telefono.clone().unwrap_or_default());
                    datos.set(Some(actualizada));
                    sesion.recargar.run(());
                    toasts.ok("Datos personales guardados.");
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
                    error_form.set(Some(err.to_string()));
                }
            }
        });
    };

    view! {
        <section class="tarjeta-elevada overflow-hidden">
            <div class="border-b border-divisor px-5 py-4 sm:px-6">
                <span class="etq">"Datos personales"</span>
                <h2 class="text-base font-semibold">"Información de contacto"</h2>
            </div>

            <form class="grid gap-4 p-5 sm:p-6" on:submit=guardar>
                <div class="grid gap-4 sm:grid-cols-2">
                    <label class="grid gap-1.5">
                        <span class="etq text-[10.5px]">"Nombre completo"</span>
                        <input
                            type="text"
                            class="campo"
                            maxlength="80"
                            required=true
                            prop:value=move || nombre.get()
                            on:input=move |ev| nombre.set(event_target_value(&ev))
                        />
                    </label>
                    <label class="grid gap-1.5">
                        <span class="etq text-[10.5px]">"Cómo te saludamos"</span>
                        <input
                            type="text"
                            class="campo"
                            maxlength="40"
                            required=true
                            prop:value=move || nombre_corto.get()
                            on:input=move |ev| nombre_corto.set(event_target_value(&ev))
                        />
                    </label>
                    <label class="grid gap-1.5">
                        <span class="etq text-[10.5px]">"Correo electrónico"</span>
                        <input
                            type="email"
                            class="campo font-mono"
                            maxlength="120"
                            required=true
                            prop:value=move || correo.get()
                            on:input=move |ev| correo.set(event_target_value(&ev))
                        />
                    </label>
                    <label class="grid gap-1.5">
                        <span class="etq text-[10.5px]">"Teléfono (opcional)"</span>
                        <input
                            type="tel"
                            class="campo font-mono"
                            maxlength="20"
                            placeholder="+56 9 0000 0000"
                            prop:value=move || telefono.get()
                            on:input=move |ev| telefono.set(event_target_value(&ev))
                        />
                    </label>
                </div>

                {move || {
                    error_form.get().map(|msg| {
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

                <div class="flex justify-end pt-1">
                    <button
                        type="submit"
                        class="btn btn-1 btn-sm disabled:opacity-60"
                        disabled=move || guardando.get()
                    >
                        {move || if guardando.get() { "Guardando…" } else { "Guardar cambios" }}
                    </button>
                </div>
            </form>
        </section>
    }
}

#[component]
fn TarjetaDirecciones(datos: RwSignal<Option<CuentaCliente>>) -> impl IntoView {
    let toasts = expect_context::<ContextoToast>();
    let navegar = use_navigate();

    let modal_nueva = RwSignal::new(false);
    let confirmar_eliminar = RwSignal::new(None::<(i64, String)>);
    let ocupado = RwSignal::new(false);
    let error_modal = RwSignal::new(None::<String>);

    // Campos del modal "Agregar dirección"
    let etiqueta = RwSignal::new(String::new());
    let calle = RwSignal::new(String::new());
    let numero = RwSignal::new(String::new());
    let depto = RwSignal::new(String::new());
    let comuna = RwSignal::new(String::new());
    let region = RwSignal::new("Metropolitana".to_string());
    let principal = RwSignal::new(false);

    let abrir_nueva = move |_| {
        etiqueta.set(String::new());
        calle.set(String::new());
        numero.set(String::new());
        depto.set(String::new());
        comuna.set(String::new());
        region.set("Metropolitana".to_string());
        principal.set(false);
        error_modal.set(None);
        modal_nueva.set(true);
    };

    let cerrar_nueva = Callback::new(move |_| {
        if !ocupado.get_untracked() {
            modal_nueva.set(false);
        }
    });

    let cerrar_eliminar = Callback::new(move |_| {
        if !ocupado.get_untracked() {
            confirmar_eliminar.set(None);
        }
    });

    let navegar_crear = navegar.clone();
    let guardar_nueva = Callback::new(move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        if ocupado.get_untracked() {
            return;
        }
        error_modal.set(None);
        let entrada = EntradaDireccion {
            etiqueta: etiqueta.get_untracked(),
            calle: calle.get_untracked(),
            numero: numero.get_untracked(),
            depto: {
                let d = depto.get_untracked();
                if d.trim().is_empty() {
                    None
                } else {
                    Some(d)
                }
            },
            comuna: comuna.get_untracked(),
            region: region.get_untracked(),
            principal: principal.get_untracked(),
        };
        ocupado.set(true);
        let nav = navegar_crear.clone();
        spawn_local(async move {
            let res = api::crear_direccion(&entrada).await;
            ocupado.set(false);
            match res {
                Ok(actualizada) => {
                    datos.set(Some(actualizada));
                    modal_nueva.set(false);
                    toasts.ok("Dirección agregada.");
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
                Err(err) => error_modal.set(Some(err.to_string())),
            }
        });
    });

    let navegar_prin = navegar.clone();
    let hacer_principal = Callback::new(move |id: i64| {
        if ocupado.get_untracked() {
            return;
        }
        ocupado.set(true);
        let nav = navegar_prin.clone();
        spawn_local(async move {
            let res = api::marcar_direccion_principal(id).await;
            ocupado.set(false);
            match res {
                Ok(actualizada) => {
                    datos.set(Some(actualizada));
                    toasts.ok("Dirección principal actualizada.");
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

    let navegar_elim = navegar.clone();
    let ejecutar_eliminar = Callback::new(move |_: ()| {
        let Some((id, _)) = confirmar_eliminar.get_untracked() else {
            return;
        };
        if ocupado.get_untracked() {
            return;
        }
        ocupado.set(true);
        let nav = navegar_elim.clone();
        spawn_local(async move {
            let res = api::eliminar_direccion(id).await;
            ocupado.set(false);
            match res {
                Ok(actualizada) => {
                    datos.set(Some(actualizada));
                    confirmar_eliminar.set(None);
                    toasts.ok("Dirección eliminada.");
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
                Err(err) => {
                    confirmar_eliminar.set(None);
                    toasts.error(err.to_string());
                }
            }
        });
    });

    let abierto_nueva = Signal::derive(move || modal_nueva.get());
    let abierto_elim = Signal::derive(move || confirmar_eliminar.get().is_some());

    view! {
        <section class="tarjeta-elevada overflow-hidden">
            <div class="flex flex-wrap items-center justify-between gap-3 border-b border-divisor px-5 py-4 sm:px-6">
                <div class="grid gap-0.5">
                    <span class="etq">"Despacho"</span>
                    <h2 class="text-base font-semibold">"Direcciones guardadas"</h2>
                </div>
                <button
                    type="button"
                    class="btn btn-2 btn-sm"
                    disabled=move || {
                        datos
                            .get()
                            .is_some_and(|c| c.direcciones.len() >= 5)
                    }
                    on:click=abrir_nueva
                >
                    "+ Agregar dirección"
                </button>
            </div>

            {move || {
                let direcciones = datos
                    .get()
                    .map(|c| c.direcciones)
                    .unwrap_or_default();
                let total = direcciones.len();
                if direcciones.is_empty() {
                    view! {
                        <EstadoVacio
                            titulo="Sin direcciones registradas"
                            detalle="Agrega una dirección de despacho para tus pedidos."
                            glifo=Glifo::Pin
                        />
                    }
                    .into_any()
                } else {
                    view! {
                        <ul>
                            {direcciones
                                .into_iter()
                                .map(|dir| {
                                    let id = dir.id;
                                    let etq = dir.etiqueta.clone();
                                    let linea_calle = match dir.depto.as_deref() {
                                        Some(d) if !d.trim().is_empty() => {
                                            format!("{} {}, {}", dir.calle, dir.numero, d)
                                        }
                                        _ => format!("{} {}", dir.calle, dir.numero),
                                    };
                                    view! {
                                        <li class="flex flex-wrap items-start gap-3.5 border-t border-divisor px-5 py-4 first:border-t-0 sm:px-6">
                                            <span class="mt-0.5 grid size-9 shrink-0 place-items-center rounded-xl bg-n-50 text-marca">
                                                <Icono glifo=Glifo::Pin class="size-4"/>
                                            </span>
                                            <div class="grid min-w-0 flex-1 gap-1">
                                                <div class="flex flex-wrap items-center gap-2">
                                                    <span class="text-[15px] font-semibold text-fuerte">
                                                        {dir.etiqueta}
                                                    </span>
                                                    {dir.principal.then(|| {
                                                        view! { <Insignia texto="Principal" tono=Tono::Ok/> }
                                                    })}
                                                </div>
                                                <span class="text-sm text-fuerte">{linea_calle}</span>
                                                <span class="text-xs text-debil">
                                                    {dir.comuna} ", " {dir.region}
                                                </span>
                                            </div>
                                            <div class="flex flex-wrap items-center gap-1.5">
                                                {(!dir.principal).then(|| {
                                                    view! {
                                                        <button
                                                            type="button"
                                                            class="btn btn-2 btn-sm"
                                                            disabled=move || ocupado.get()
                                                            on:click=move |_| hacer_principal.run(id)
                                                        >
                                                            "Hacer principal"
                                                        </button>
                                                    }
                                                })}
                                                {(total > 1).then(|| {
                                                    let etq_elim = etq.clone();
                                                    view! {
                                                        <button
                                                            type="button"
                                                            class="btn btn-3 btn-sm text-error hover:bg-error-fondo"
                                                            disabled=move || ocupado.get()
                                                            on:click=move |_| {
                                                                confirmar_eliminar.set(Some((id, etq_elim.clone())));
                                                            }
                                                        >
                                                            "Eliminar"
                                                        </button>
                                                    }
                                                })}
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
        </section>

        <Modal abierto=abierto_nueva titulo="Nueva dirección de despacho" al_cerrar=cerrar_nueva>
            <form class="grid gap-3.5" on:submit=move |ev| guardar_nueva.run(ev)>
                <label class="grid gap-1">
                    <span class="etq text-[10.5px]">"Etiqueta"</span>
                    <input
                        type="text"
                        class="campo"
                        placeholder="Casa, Trabajo, Departamento…"
                        maxlength="30"
                        required=true
                        prop:value=move || etiqueta.get()
                        on:input=move |ev| etiqueta.set(event_target_value(&ev))
                    />
                </label>
                <div class="grid gap-3 sm:grid-cols-[minmax(0,1fr)_7.5rem]">
                    <label class="grid gap-1">
                        <span class="etq text-[10.5px]">"Calle o avenida"</span>
                        <input
                            type="text"
                            class="campo"
                            maxlength="80"
                            required=true
                            prop:value=move || calle.get()
                            on:input=move |ev| calle.set(event_target_value(&ev))
                        />
                    </label>
                    <label class="grid gap-1">
                        <span class="etq text-[10.5px]">"Número"</span>
                        <input
                            type="text"
                            class="campo font-mono"
                            maxlength="10"
                            required=true
                            prop:value=move || numero.get()
                            on:input=move |ev| numero.set(event_target_value(&ev))
                        />
                    </label>
                </div>
                <div class="grid gap-3 sm:grid-cols-2">
                    <label class="grid gap-1">
                        <span class="etq text-[10.5px]">"Depto / oficina (opcional)"</span>
                        <input
                            type="text"
                            class="campo"
                            maxlength="20"
                            prop:value=move || depto.get()
                            on:input=move |ev| depto.set(event_target_value(&ev))
                        />
                    </label>
                    <label class="grid gap-1">
                        <span class="etq text-[10.5px]">"Comuna"</span>
                        <input
                            type="text"
                            class="campo"
                            maxlength="40"
                            required=true
                            prop:value=move || comuna.get()
                            on:input=move |ev| comuna.set(event_target_value(&ev))
                        />
                    </label>
                </div>
                <label class="grid gap-1">
                    <span class="etq text-[10.5px]">"Región"</span>
                    <input
                        type="text"
                        class="campo"
                        maxlength="40"
                        required=true
                        prop:value=move || region.get()
                        on:input=move |ev| region.set(event_target_value(&ev))
                    />
                </label>
                <label class="flex cursor-pointer items-center gap-2.5 pt-1 text-sm text-fuerte">
                    <input
                        type="checkbox"
                        class="size-4 accent-marca"
                        prop:checked=move || principal.get()
                        on:change=move |ev| principal.set(event_target_checked(&ev))
                    />
                    "Marcar como dirección principal"
                </label>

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

                <div class="flex justify-end gap-2 pt-2">
                    <button
                        type="button"
                        class="btn btn-2 btn-sm"
                        disabled=move || ocupado.get()
                        on:click=move |_| cerrar_nueva.run(())
                    >
                        "Cancelar"
                    </button>
                    <button
                        type="submit"
                        class="btn btn-1 btn-sm disabled:opacity-60"
                        disabled=move || ocupado.get()
                    >
                        {move || if ocupado.get() { "Guardando…" } else { "Guardar dirección" }}
                    </button>
                </div>
            </form>
        </Modal>

        <Modal abierto=abierto_elim titulo="Eliminar dirección" al_cerrar=cerrar_eliminar>
            {move || {
                confirmar_eliminar.get().map(|(_, nombre_dir)| {
                    view! {
                        <div class="grid gap-4">
                            <p class="text-[15px] text-fuerte">
                                "¿Seguro que quieres eliminar la dirección "
                                <b class="font-semibold">{nombre_dir}</b> "?"
                            </p>
                            <p class="text-sm text-debil">
                                "Los pedidos anteriores conservan la dirección registrada al momento de comprar."
                            </p>
                            <div class="flex justify-end gap-2 pt-1">
                                <button
                                    type="button"
                                    class="btn btn-2 btn-sm"
                                    disabled=move || ocupado.get()
                                    on:click=move |_| cerrar_eliminar.run(())
                                >
                                    "Cancelar"
                                </button>
                                <button
                                    type="button"
                                    class="btn btn-1 btn-sm disabled:opacity-60"
                                    disabled=move || ocupado.get()
                                    on:click=move |_| ejecutar_eliminar.run(())
                                >
                                    {move || if ocupado.get() { "Eliminando…" } else { "Sí, eliminar" }}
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
fn TarjetaPreferencias(datos: RwSignal<Option<CuentaCliente>>) -> impl IntoView {
    let toasts = expect_context::<ContextoToast>();
    let navegar = use_navigate();
    let guardando = RwSignal::new(false);

    let alternar = Callback::new(move |campo: &'static str| {
        if guardando.get_untracked() {
            return;
        }
        let Some(cuenta_actual) = datos.get_untracked() else {
            return;
        };
        let mut nuevas: PreferenciasAvisos = cuenta_actual.preferencias.clone();
        match campo {
            "pedidos" => nuevas.aviso_pedidos = !nuevas.aviso_pedidos,
            "facturacion" => nuevas.aviso_facturacion = !nuevas.aviso_facturacion,
            "ofertas" => nuevas.aviso_ofertas = !nuevas.aviso_ofertas,
            _ => return,
        }
        guardando.set(true);
        let navegar = navegar.clone();
        spawn_local(async move {
            let res = api::actualizar_preferencias(&nuevas).await;
            guardando.set(false);
            match res {
                Ok(guardadas) => {
                    datos.update(|opt| {
                        if let Some(c) = opt {
                            c.preferencias = guardadas;
                        }
                    });
                    toasts.ok("Preferencias de avisos actualizadas.");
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
                Err(err) => toasts.error(err.to_string()),
            }
        });
    });

    view! {
        <section class="tarjeta-elevada overflow-hidden">
            <div class="border-b border-divisor px-5 py-4 sm:px-6">
                <span class="etq">"Notificaciones"</span>
                <h2 class="text-base font-semibold">"Preferencias de avisos"</h2>
            </div>
            <ul>
                <FilaSwitch
                    titulo="Pedidos y despachos"
                    detalle="Confirmación de compra, preparación y aviso cuando tu envío va en camino."
                    activo=Signal::derive(move || {
                        datos.get().is_some_and(|c| c.preferencias.aviso_pedidos)
                    })
                    deshabilitado=Signal::derive(move || guardando.get())
                    al_cambiar=Callback::new(move |_| alternar.run("pedidos"))
                />
                <FilaSwitch
                    titulo="Boletas y facturación"
                    detalle="Emisión de nuevas boletas, recordatorio de renovación y alertas de cobro."
                    activo=Signal::derive(move || {
                        datos.get().is_some_and(|c| c.preferencias.aviso_facturacion)
                    })
                    deshabilitado=Signal::derive(move || guardando.get())
                    al_cambiar=Callback::new(move |_| alternar.run("facturacion"))
                />
                <FilaSwitch
                    titulo="Ofertas y novedades"
                    detalle="Eventos de venta, descuentos anticipados y beneficios de tu plan."
                    activo=Signal::derive(move || {
                        datos.get().is_some_and(|c| c.preferencias.aviso_ofertas)
                    })
                    deshabilitado=Signal::derive(move || guardando.get())
                    al_cambiar=Callback::new(move |_| alternar.run("ofertas"))
                />
            </ul>
        </section>
    }
}

#[component]
fn FilaSwitch(
    titulo: &'static str,
    detalle: &'static str,
    activo: Signal<bool>,
    deshabilitado: Signal<bool>,
    al_cambiar: Callback<()>,
) -> impl IntoView {
    view! {
        <li class="flex items-center justify-between gap-4 border-t border-divisor px-5 py-4 first:border-t-0 sm:px-6">
            <div class="grid min-w-0 flex-1 gap-0.5">
                <span class="text-[14.5px] font-semibold text-fuerte">{titulo}</span>
                <span class="text-sm text-debil">{detalle}</span>
            </div>
            <button
                type="button"
                role="switch"
                aria-label=titulo
                aria-checked=move || activo.get().to_string()
                disabled=move || deshabilitado.get()
                class="relative inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full transition-colors disabled:opacity-60"
                class=("bg-marca", move || activo.get())
                class=("bg-n-300", move || !activo.get())
                on:click=move |_| al_cambiar.run(())
            >
                <span
                    aria-hidden="true"
                    class="inline-block size-5 rounded-full bg-blanco shadow-boton transition-transform"
                    class=("translate-x-[22px]", move || activo.get())
                    class=("translate-x-0.5", move || !activo.get())
                ></span>
            </button>
        </li>
    }
}
