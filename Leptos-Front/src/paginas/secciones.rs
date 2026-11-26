//! Secciones con diseño definido pero sin construir todavía (etapa de funcionalidades).

use leptos::prelude::*;

use crate::componentes::icono::Glifo;
use crate::componentes::ui::Proximamente;

#[component]
pub fn Pedidos() -> impl IntoView {
    view! {
        <Proximamente
            titulo="Pedidos"
            detalle="Todo lo que has comprado en Venator."
            glifo=Glifo::Caja
            incluye=&[
                "Historial de compras con filtros por fecha y estado",
                "Detalle de cada pedido con sus productos y totales",
                "Seguimiento del envío paso a paso",
            ]
        />
    }
}

#[component]
pub fn Suscripcion() -> impl IntoView {
    view! {
        <Proximamente
            titulo="Suscripción"
            detalle="Tu plan y sus beneficios."
            glifo=Glifo::Estrella
            incluye=&[
                "Comparar los planes Gratis, Premium y Ultra",
                "Cambiar de plan viendo la diferencia de precio",
                "Cancelar o reactivar la suscripción",
            ]
        />
    }
}

#[component]
pub fn Cuenta() -> impl IntoView {
    view! {
        <Proximamente
            titulo="Mi cuenta"
            detalle="Tus datos y preferencias."
            glifo=Glifo::Usuario
            incluye=&[
                "Editar tus datos personales",
                "Agregar y elegir direcciones de despacho",
                "Elegir qué avisos quieres recibir",
            ]
        />
    }
}
