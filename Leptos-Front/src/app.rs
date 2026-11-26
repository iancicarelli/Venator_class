use leptos::prelude::*;
use leptos_router::components::{Outlet, ParentRoute, Redirect, Route, Router, Routes};
use leptos_router::path;

use crate::paginas::acceso::{Activar, Login, Recuperar};
use crate::paginas::autogestion::{
    AutogestionIndice, ClavePortal, MiWifi, MisDatos, ReiniciarRouter,
};
use crate::paginas::plan::{Boletas, Consumo, PlanActual, PlanIndice, Servicios};
use crate::paginas::portal::MarcoPortal;
use crate::paginas::resumen::Resumen;

/// Dos zonas: el acceso (login, activar, recuperar) y el portal, que comparte encabezado y barra
/// de navegación a través de `MarcoPortal`.
///
/// Todavía no hay sesión: `/portal` se puede abrir directo. Cuando exista la API, el
/// `ParentRoute` de `/portal` pasa a ser un `ProtectedParentRoute`.
#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <Routes fallback=|| view! { <Redirect path="/"/> }>
                <Route path=path!("/") view=Login/>
                <Route path=path!("/activar") view=Activar/>
                <Route path=path!("/recuperar") view=Recuperar/>

                <ParentRoute path=path!("/portal") view=MarcoPortal>
                    <Route path=path!("") view=Resumen/>

                    <ParentRoute path=path!("plan") view=Outlet>
                        <Route path=path!("") view=PlanIndice/>
                        <Route path=path!("boletas") view=Boletas/>
                        <Route path=path!("servicios") view=Servicios/>
                        <Route path=path!("actual") view=PlanActual/>
                        <Route path=path!("consumo") view=Consumo/>
                    </ParentRoute>

                    <ParentRoute path=path!("autogestion") view=Outlet>
                        <Route path=path!("") view=AutogestionIndice/>
                        <Route path=path!("wifi") view=MiWifi/>
                        <Route path=path!("router") view=ReiniciarRouter/>
                        <Route path=path!("datos") view=MisDatos/>
                        <Route path=path!("clave") view=ClavePortal/>
                    </ParentRoute>
                </ParentRoute>
            </Routes>
        </Router>
    }
}
