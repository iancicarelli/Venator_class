use leptos::prelude::*;
use leptos_router::components::Outlet;

use crate::componentes::barra::{BarraInferior, BarraSuperior};

/// Marco de todas las páginas con sesión. Las barras se montan una vez y no se destruyen al
/// navegar: solo cambia lo que entra por `<Outlet/>`.
#[component]
pub fn MarcoPortal() -> impl IntoView {
    view! {
        <BarraSuperior/>
        // El `pb-28` deja libre el espacio que tapa la barra inferior en el celular.
        <main class="mx-auto max-w-5xl px-4 pt-6 pb-28 sm:pt-8 md:pb-12">
            <Outlet/>
        </main>
        <BarraInferior/>
    }
}
