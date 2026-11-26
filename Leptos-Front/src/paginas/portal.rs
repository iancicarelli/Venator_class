use leptos::prelude::*;
use leptos_router::components::Outlet;

use crate::componentes::marco::{BarraLateral, BarraSuperior, MenuAbierto};

/// Marco de todas las páginas del portal. Las barras se montan una vez y no se destruyen al
/// navegar: solo cambia lo que entra por `<Outlet/>`.
#[component]
pub fn MarcoPortal() -> impl IntoView {
    provide_context(MenuAbierto(RwSignal::new(false)));

    view! {
        <BarraSuperior/>
        <BarraLateral/>
        <main class="mx-auto w-full max-w-6xl px-4 pt-6 pb-16 sm:px-7 lg:pt-8">
            <Outlet/>
        </main>
    }
}
