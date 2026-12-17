use leptos::prelude::*;
use leptos_router::components::{ParentRoute, Redirect, Route, Router, Routes};
use leptos_router::path;

use crate::paginas::acceso::Login;
use crate::paginas::cuenta::Cuenta;
use crate::paginas::facturacion::Facturacion;
use crate::paginas::inicio::Inicio;
use crate::paginas::pedidos::{DetallePedido, Pedidos};
use crate::paginas::portal::MarcoPortal;
use crate::paginas::suscripcion::Suscripcion;

/// Dos zonas: la entrada a la demo (`/`) y el portal (`/portal/*`), que comparte barra lateral y
/// barra superior a través de `MarcoPortal`.
///
/// `MarcoPortal` verifica la sesión demo asíncronamente contra `GET /api/portal/demo/yo` (mostrando
/// carga mientras resuelve y redirigiendo a `/` si recibe `401`), en lugar de usar un guard
/// síncrono antes del fetch.
#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <Routes fallback=|| view! { <Redirect path="/"/> }>
                <Route path=path!("/") view=Login/>

                <ParentRoute path=path!("/portal") view=MarcoPortal>
                    <Route path=path!("") view=Inicio/>
                    <Route path=path!("pedidos") view=Pedidos/>
                    <Route path=path!("pedidos/:numero") view=DetallePedido/>
                    <Route path=path!("suscripcion") view=Suscripcion/>
                    <Route path=path!("facturacion") view=Facturacion/>
                    <Route path=path!("cuenta") view=Cuenta/>
                </ParentRoute>
            </Routes>
        </Router>
    }
}
