//! Stepper vertical reutilizable de seguimiento de envío.
//! Soporta los 6 estados del dominio: `confirmado`, `preparado`, `en_camino`, `entregado`,
//! `devuelto` y `cancelado`, sobre una banda de color o sobre tarjeta blanca.

use leptos::prelude::*;

use crate::api::tipos::EventoPedido;
use crate::formato;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EstiloSeguimiento {
    /// Panel translúcido sobre una `Banda` oscura (usado en Inicio).
    SobreBanda,
    /// Sobre superficie clara (usado en el detalle del pedido).
    SobreTarjeta,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EstadoPaso {
    Hecho,
    Actual,
    Pendiente,
    Cancelado,
    Devuelto,
}

struct PasoVisual {
    titulo: &'static str,
    fecha: String,
    estado: EstadoPaso,
}

fn construir_pasos(
    estado_pedido: &str,
    eventos: &[EventoPedido],
    entrega_estimada: Option<&str>,
) -> Vec<PasoVisual> {
    if matches!(estado_pedido, "cancelado" | "devuelto") {
        let total = eventos.len();
        return eventos
            .iter()
            .enumerate()
            .map(|(i, ev)| {
                let ultimo = i + 1 == total;
                let estado = if ultimo && ev.paso == "cancelado" {
                    EstadoPaso::Cancelado
                } else if ultimo && ev.paso == "devuelto" {
                    EstadoPaso::Devuelto
                } else {
                    EstadoPaso::Hecho
                };
                PasoVisual {
                    titulo: formato::titulo_paso_pedido(&ev.paso),
                    fecha: formato::fecha_hora_corta(&ev.ocurrido_en),
                    estado,
                }
            })
            .collect();
    }

    const FLUJO: [&str; 4] = ["confirmado", "preparado", "en_camino", "entregado"];
    let mut pasos: Vec<PasoVisual> = FLUJO
        .into_iter()
        .map(|paso| {
            if let Some(ev) = eventos.iter().find(|e| e.paso == paso) {
                PasoVisual {
                    titulo: formato::titulo_paso_pedido(paso),
                    fecha: formato::fecha_hora_corta(&ev.ocurrido_en),
                    estado: EstadoPaso::Hecho,
                }
            } else {
                let fecha = if paso == "entregado" {
                    entrega_estimada
                        .map(|f| format!("Estimado {}", formato::fecha_dia_mes(f)))
                        .unwrap_or_else(|| "Pendiente".to_string())
                } else {
                    "Próximamente".to_string()
                };
                PasoVisual {
                    titulo: formato::titulo_paso_pedido(paso),
                    fecha,
                    estado: EstadoPaso::Pendiente,
                }
            }
        })
        .collect();

    if let Some(idx) = pasos.iter().rposition(|p| p.estado == EstadoPaso::Hecho) {
        pasos[idx].estado = EstadoPaso::Actual;
    }
    pasos
}

#[component]
pub fn SeguimientoPedido(
    estado: String,
    eventos: Vec<EventoPedido>,
    entrega_estimada: Option<String>,
    estilo: EstiloSeguimiento,
) -> impl IntoView {
    let pasos = construir_pasos(
        &estado,
        &eventos,
        entrega_estimada.as_deref().filter(|s| !s.is_empty()),
    );
    let total = pasos.len();

    let clase_lista = match estilo {
        EstiloSeguimiento::SobreBanda => {
            "grid gap-0 rounded-2xl border border-brillo bg-brillo p-5 backdrop-blur-sm"
        }
        EstiloSeguimiento::SobreTarjeta => "grid gap-0",
    };

    view! {
        <ol class=clase_lista>
            {pasos
                .into_iter()
                .enumerate()
                .map(|(i, paso)| {
                    let ultimo = i + 1 == total;
                    let completado = !matches!(paso.estado, EstadoPaso::Pendiente);

                    let clase_linea = match (estilo, completado) {
                        (EstiloSeguimiento::SobreBanda, true) => "bg-blanco",
                        (EstiloSeguimiento::SobreBanda, false) => "bg-brillo",
                        (EstiloSeguimiento::SobreTarjeta, true) => "bg-marca",
                        (EstiloSeguimiento::SobreTarjeta, false) => "bg-divisor",
                    };

                    let clase_punto = match (estilo, paso.estado) {
                        (EstiloSeguimiento::SobreBanda, EstadoPaso::Hecho) => {
                            "border-blanco bg-blanco"
                        }
                        (EstiloSeguimiento::SobreBanda, EstadoPaso::Actual) => {
                            "border-blanco bg-blanco ring-4 ring-lavanda"
                        }
                        (EstiloSeguimiento::SobreBanda, EstadoPaso::Pendiente) => {
                            "border-lavanda-clara bg-transparent"
                        }
                        (EstiloSeguimiento::SobreBanda, EstadoPaso::Cancelado) => {
                            "border-rosa bg-rosa ring-4 ring-brillo"
                        }
                        (EstiloSeguimiento::SobreBanda, EstadoPaso::Devuelto) => {
                            "border-lavanda-clara bg-lavanda-clara"
                        }
                        (EstiloSeguimiento::SobreTarjeta, EstadoPaso::Hecho) => {
                            "border-marca bg-marca"
                        }
                        (EstiloSeguimiento::SobreTarjeta, EstadoPaso::Actual) => {
                            "border-marca bg-marca ring-4 ring-marca-tinte"
                        }
                        (EstiloSeguimiento::SobreTarjeta, EstadoPaso::Pendiente) => {
                            "border-n-300 bg-tarjeta"
                        }
                        (EstiloSeguimiento::SobreTarjeta, EstadoPaso::Cancelado) => {
                            "border-error-punto bg-error-punto ring-4 ring-error-fondo"
                        }
                        (EstiloSeguimiento::SobreTarjeta, EstadoPaso::Devuelto) => {
                            "border-n-500 bg-n-500 ring-4 ring-n-50"
                        }
                    };

                    let clase_titulo = match (estilo, paso.estado) {
                        (EstiloSeguimiento::SobreBanda, EstadoPaso::Pendiente) => {
                            "text-sm text-lavanda-clara"
                        }
                        (EstiloSeguimiento::SobreBanda, _) => "text-sm font-semibold text-blanco",
                        (EstiloSeguimiento::SobreTarjeta, EstadoPaso::Pendiente) => {
                            "text-sm text-debil"
                        }
                        (EstiloSeguimiento::SobreTarjeta, EstadoPaso::Cancelado) => {
                            "text-sm font-semibold text-error"
                        }
                        (EstiloSeguimiento::SobreTarjeta, _) => {
                            "text-sm font-semibold text-fuerte"
                        }
                    };

                    let clase_fecha = match estilo {
                        EstiloSeguimiento::SobreBanda => "font-mono text-[11px] text-lavanda-clara",
                        EstiloSeguimiento::SobreTarjeta => "font-mono text-[11px] text-debil",
                    };

                    view! {
                        <li class="relative grid grid-cols-[20px_minmax(0,1fr)_auto] items-start gap-3 pb-4 last:pb-0">
                            {(!ultimo).then(|| {
                                view! {
                                    <span
                                        aria-hidden="true"
                                        class=format!("absolute top-4 bottom-0 left-[9px] w-0.5 {clase_linea}")
                                    ></span>
                                }
                            })}
                            <span
                                aria-hidden="true"
                                class=format!("relative mt-0.5 size-[14px] justify-self-center rounded-full border-2 {clase_punto}")
                            ></span>
                            <span class=clase_titulo>{paso.titulo}</span>
                            <span class=clase_fecha>{paso.fecha}</span>
                        </li>
                    }
                })
                .collect_view()}
        </ol>
    }
}
