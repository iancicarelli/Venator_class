//! Mini kit del portal: las piezas que se repiten en más de una pantalla. Las que se aplican igual
//! a `<a>` y `<button>` (botones, `.etq`, `.tarjeta`) son clases en `style/main.css`.

use std::time::Duration;

use leptos::ev;
use leptos::prelude::*;

use crate::componentes::icono::{Glifo, Icono};

/// Monograma + nombre de la tienda. `claro` es para usarla sobre una banda de color.
#[component]
pub fn Marca(#[prop(optional)] claro: bool) -> impl IntoView {
    let (caja, texto) = if claro {
        ("bg-blanco text-tinta", "text-blanco")
    } else {
        ("bg-tinta text-blanco", "text-fuerte")
    };
    view! {
        <span class=format!("flex items-center gap-2.5 {texto}")>
            <span
                aria-hidden="true"
                class=format!("grid size-7 place-items-center rounded-lg text-[15px] font-bold {caja}")
            >
                "V"
            </span>
            <span class="font-titulo text-[19px] font-semibold tracking-[-0.01em]">"venator"</span>
        </span>
    }
}

/// Tono de un estado. Cada uno lleva texto + punto: el color refuerza, nunca reemplaza al texto.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tono {
    Ok,
    Aviso,
    Error,
    Neutro,
}

#[component]
pub fn Insignia(#[prop(into)] texto: String, tono: Tono) -> impl IntoView {
    let (color, punto) = match tono {
        Tono::Ok => ("bg-ok-fondo text-ok", "bg-ok-punto"),
        Tono::Aviso => ("bg-aviso-fondo text-aviso", "bg-aviso-punto"),
        Tono::Error => ("bg-error-fondo text-error", "bg-error-punto"),
        Tono::Neutro => ("bg-n-50 text-debil", "bg-n-500"),
    };
    view! {
        <span class=format!(
            "inline-flex items-center gap-1.5 justify-self-start rounded-full py-0.5 pr-2.5 pl-2 text-xs font-semibold whitespace-nowrap {color}",
        )>
            <span class=format!("size-[7px] rounded-full {punto}") aria-hidden="true"></span>
            {texto}
        </span>
    }
}

/// Tarjeta de métrica: rótulo, cifra grande y una línea de contexto.
#[component]
pub fn Metrica(
    #[prop(into)] etiqueta: String,
    #[prop(into)] valor: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="tarjeta-elevada grid content-start gap-2 px-5 py-5">
            <span class="etq">{etiqueta}</span>
            <b class="titulo cifras text-[32px] leading-none">{valor}</b>
            <div class="flex flex-wrap items-center gap-2 text-[13px] text-debil">{children()}</div>
        </div>
    }
}

#[derive(Clone, Copy)]
pub enum Fondo {
    /// Azul profundo (tinta): banners principales.
    Profundo,
    /// Azul medio (marca): banners secundarios y promociones.
    Medio,
}

/// Banda de color de marca con formas decorativas detrás del contenido. Es lo único "ruidoso"
/// de cada pantalla: el resto queda en neutros. El texto encima va siempre en blanco.
#[component]
pub fn Banda(
    fondo: Fondo,
    #[prop(optional)] class: &'static str,
    children: Children,
) -> impl IntoView {
    let (base, forma_a, forma_b) = match fondo {
        Fondo::Profundo => ("bg-tinta", "bg-marca", "bg-lavanda"),
        Fondo::Medio => ("bg-marca", "bg-tinta", "bg-lavanda"),
    };
    view! {
        <section class=format!(
            "relative isolate overflow-hidden rounded-3xl text-blanco shadow-alta {base} {class}",
        )>
            // Decoración: dos círculos grandes y un anillo, recortados por el borde de la banda.
            <span
                aria-hidden="true"
                class=format!(
                    "pointer-events-none absolute -top-24 -right-16 -z-10 size-72 rounded-full opacity-90 {forma_a}",
                )
            ></span>
            <span
                aria-hidden="true"
                class=format!(
                    "pointer-events-none absolute -right-6 -bottom-28 -z-10 size-56 rounded-full opacity-60 {forma_b}",
                )
            ></span>
            <span
                aria-hidden="true"
                class="pointer-events-none absolute top-10 right-52 -z-10 hidden size-24 rounded-full border-[10px] border-brillo md:block"
            ></span>
            {children()}
        </section>
    }
}

/// Indicador de carga limpio y centrado para peticiones asíncronas.
#[component]
pub fn Cargando(
    #[prop(into, default = "Cargando…".to_string())] mensaje: String
) -> impl IntoView {
    view! {
        <div
            role="status"
            aria-live="polite"
            class="tarjeta mx-auto grid max-w-md justify-items-center gap-3 px-6 py-10 text-center"
        >
            <span
                aria-hidden="true"
                class="size-7 animate-spin rounded-full border-2 border-borde border-t-marca"
            ></span>
            <p class="font-mono text-xs tracking-[0.12em] text-debil uppercase">{mensaje}</p>
        </div>
    }
}

/// Bloque de error recuperable con acción de reintento opcional.
#[component]
pub fn ErrorBloque(
    #[prop(into)] mensaje: String,
    #[prop(optional)] al_reintentar: Option<Callback<()>>,
) -> impl IntoView {
    view! {
        <section
            role="alert"
            class="tarjeta mx-auto grid max-w-lg justify-items-start gap-3 p-6"
        >
            <Insignia texto="No se pudo cargar" tono=Tono::Error/>
            <p class="text-[15px] text-fuerte">{mensaje}</p>
            {al_reintentar.map(|cb| {
                view! {
                    <button
                        type="button"
                        class="btn btn-2 btn-sm"
                        on:click=move |_| cb.run(())
                    >
                        "Reintentar"
                    </button>
                }
            })}
        </section>
    }
}

/// Bloque para listados vacíos (sin pedidos, sin boletas en un filtro, etc.).
#[component]
pub fn EstadoVacio(
    #[prop(into)] titulo: String,
    #[prop(into)] detalle: String,
    #[prop(optional)] glifo: Option<Glifo>,
) -> impl IntoView {
    view! {
        <div class="grid justify-items-center gap-2 px-6 py-10 text-center">
            {glifo.map(|g| {
                view! {
                    <span class="grid size-11 place-items-center rounded-xl bg-n-50 text-debil">
                        <Icono glifo=g/>
                    </span>
                }
            })}
            <p class="text-[15px] font-semibold text-fuerte">{titulo}</p>
            <p class="max-w-sm text-sm text-debil">{detalle}</p>
        </div>
    }
}

/// Modal de diálogo accesible: velo semitransparente, cierre con `Escape`, clic fuera o botón X.
#[component]
pub fn Modal(
    abierto: Signal<bool>,
    #[prop(into)] titulo: String,
    al_cerrar: Callback<()>,
    children: ChildrenFn,
) -> impl IntoView {
    let titulo = StoredValue::new(titulo);
    let children = StoredValue::new(children);

    let escape = window_event_listener(ev::keydown, move |tecla| {
        if abierto.get_untracked() && tecla.key() == "Escape" {
            al_cerrar.run(());
        }
    });
    on_cleanup(move || escape.remove());

    view! {
        <Show when=move || abierto.get()>
            {move || {
                view! {
                    <div
                        class="fixed inset-0 z-50 flex items-center justify-center p-4"
                        role="dialog"
                        aria-modal="true"
                        aria-label=titulo.get_value()
                    >
                        <div
                            class="fixed inset-0 bg-velo backdrop-blur-[1px]"
                            aria-hidden="true"
                            on:click=move |_| al_cerrar.run(())
                        ></div>
                        <div class="tarjeta-elevada relative z-10 grid max-h-[90dvh] w-full max-w-lg gap-5 overflow-y-auto p-6">
                            <div class="flex items-start justify-between gap-4">
                                <h2 class="titulo text-[24px] leading-snug text-fuerte">
                                    {titulo.get_value()}
                                </h2>
                                <button
                                    type="button"
                                    class="grid size-8 shrink-0 cursor-pointer place-items-center rounded-full text-debil hover:bg-n-50 hover:text-fuerte"
                                    aria-label="Cerrar diálogo"
                                    on:click=move |_| al_cerrar.run(())
                                >
                                    <Icono glifo=Glifo::Cerrar class="size-4"/>
                                </button>
                            </div>
                            {children.with_value(|c| c())}
                        </div>
                    </div>
                }
            }}
        </Show>
    }
}

#[derive(Clone, PartialEq)]
pub struct AvisoToast {
    pub id: u32,
    pub texto: String,
    pub tono: Tono,
}

/// Canal global de avisos breves (Toast), provisto en `MarcoPortal`.
#[derive(Clone, Copy)]
pub struct ContextoToast {
    lista: RwSignal<Vec<AvisoToast>>,
    siguiente_id: RwSignal<u32>,
}

impl ContextoToast {
    pub fn nuevo() -> Self {
        Self {
            lista: RwSignal::new(Vec::new()),
            siguiente_id: RwSignal::new(1),
        }
    }

    pub fn mostrar(&self, texto: impl Into<String>, tono: Tono) {
        let id = self.siguiente_id.get_untracked();
        self.siguiente_id.set(id.wrapping_add(1));
        self.lista.update(|v| {
            v.push(AvisoToast {
                id,
                texto: texto.into(),
                tono,
            });
            if v.len() > 4 {
                v.remove(0);
            }
        });
        let lista = self.lista;
        set_timeout(
            move || {
                lista.update(|v| v.retain(|item| item.id != id));
            },
            Duration::from_secs(4),
        );
    }

    pub fn ok(&self, texto: impl Into<String>) {
        self.mostrar(texto, Tono::Ok);
    }

    pub fn error(&self, texto: impl Into<String>) {
        self.mostrar(texto, Tono::Error);
    }

    pub fn cerrar(&self, id: u32) {
        self.lista.update(|v| v.retain(|item| item.id != id));
    }
}

/// Pila flotante de avisos toast en la esquina inferior derecha.
#[component]
pub fn ContenedorToasts() -> impl IntoView {
    let toasts = expect_context::<ContextoToast>();

    view! {
        <div
            aria-live="polite"
            class="pointer-events-none fixed right-4 bottom-4 z-50 grid w-[calc(100vw-2rem)] max-w-sm gap-2.5 sm:right-6 sm:bottom-6"
        >
            <For
                each=move || toasts.lista.get()
                key=|t| t.id
                let:toast
            >
                {
                    let id = toast.id;
                    let (borde, punto) = match toast.tono {
                        Tono::Ok => ("border-ok-punto/40 bg-tarjeta text-fuerte", "bg-ok-punto"),
                        Tono::Aviso => ("border-aviso-punto/40 bg-tarjeta text-fuerte", "bg-aviso-punto"),
                        Tono::Error => ("border-error-punto/40 bg-error-fondo text-error", "bg-error-punto"),
                        Tono::Neutro => ("border-borde bg-tarjeta text-fuerte", "bg-n-500"),
                    };
                    view! {
                        <div
                            role="status"
                            class=format!(
                                "pointer-events-auto flex items-center gap-3 rounded-2xl border px-4 py-3 text-sm font-medium shadow-alta {borde}"
                            )
                        >
                            <span
                                aria-hidden="true"
                                class=format!("size-2 shrink-0 rounded-full {punto}")
                            ></span>
                            <span class="min-w-0 flex-1">{toast.texto}</span>
                            <button
                                type="button"
                                class="grid size-7 shrink-0 cursor-pointer place-items-center rounded-full text-debil hover:bg-n-50 hover:text-fuerte"
                                aria-label="Cerrar aviso"
                                on:click=move |_| toasts.cerrar(id)
                            >
                                <Icono glifo=Glifo::Cerrar class="size-3.5"/>
                            </button>
                        </div>
                    }
                }
            </For>
        </div>
    }
}
