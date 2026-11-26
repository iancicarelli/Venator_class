use leptos::prelude::*;
use leptos_router::components::{ParentRoute, Redirect, Route, Router, Routes};
use leptos_router::path;

use crate::paginas::acceso::Login;
use crate::paginas::facturacion::Facturacion;
use crate::paginas::inicio::Inicio;
use crate::paginas::portal::MarcoPortal;
use crate::paginas::secciones::{Cuenta, Pedidos, Suscripcion};

/// Dos zonas: la entrada a la demo y el portal, que comparte barra lateral, barra superior y
/// navegación del celular a través de `MarcoPortal`.
///
/// No hay sesión: `/portal` se puede abrir directo. Cuando exista la API, el `ParentRoute` de
/// `/portal` pasa a ser un `ProtectedParentRoute` contra la sesión demo.
#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <Routes fallback=|| view! { <Redirect path="/"/> }>
                <Route path=path!("/") view=Login/>

                <ParentRoute path=path!("/portal") view=MarcoPortal>
                    <Route path=path!("") view=Inicio/>
                    <Route path=path!("pedidos") view=Pedidos/>
                    <Route path=path!("suscripcion") view=Suscripcion/>
                    <Route path=path!("facturacion") view=Facturacion/>
                    <Route path=path!("cuenta") view=Cuenta/>
                </ParentRoute>
            </Routes>
        </Router>
    }
}
