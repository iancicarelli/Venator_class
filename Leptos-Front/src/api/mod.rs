//! Cliente HTTP del portal contra `/api/portal/*`.
//! Siempre envía `credentials: include` para propagar la cookie `HttpOnly` `venator_sesion`.

pub mod tipos;

use std::fmt;

use gloo_net::http::{Request, Response};
use js_sys::{Array, Uint8Array};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use wasm_bindgen::JsCast;
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, RequestCredentials, Url};

use tipos::{
    CuentaCliente, EntradaDireccion, EntradaMetodoPago, EntradaPerfil, MetodoPago, PedidoDetalle,
    PedidoResumen, PlantillaDemo, PreferenciasAvisos, ResumenFacturacion, ResumenInicio,
    ResumenSuscripcion, UsuarioSesion,
};

#[derive(Debug, Clone, PartialEq)]
pub enum ErrorCliente {
    /// La sesión demo no existe o expiró (`401 sin_sesion`).
    SinSesion,
    /// Error controlado devuelto por la API (`{ codigo, mensaje }`).
    Api { codigo: String, mensaje: String },
    /// Fallo de red o respuesta no interpretable.
    Red(String),
}

impl fmt::Display for ErrorCliente {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SinSesion => write!(f, "Tu sesión de demostración expiró. Vuelve a entrar."),
            Self::Api { mensaje, .. } => write!(f, "{mensaje}"),
            Self::Red(detalle) => write!(f, "{detalle}"),
        }
    }
}

#[derive(Deserialize)]
struct CuerpoError {
    codigo: String,
    mensaje: String,
}

/// Recuerda en el navegador si había una sesión abierta, para distinguir "se te terminó" de "nunca
/// entraste": la cookie es `HttpOnly` y, al vencer, desaparece sin dejar rastro.
mod marca_sesion {
    const CLAVE: &str = "venator_demo";
    const ABIERTA: &str = "abierta";
    const TERMINADA: &str = "terminada";

    fn almacen() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    fn leer() -> Option<String> {
        almacen()?.get_item(CLAVE).ok()?
    }

    fn guardar(valor: &str) {
        if let Some(almacen) = almacen() {
            let _ = almacen.set_item(CLAVE, valor);
        }
    }

    pub fn abrir() {
        guardar(ABIERTA);
    }

    pub fn borrar() {
        if let Some(almacen) = almacen() {
            let _ = almacen.remove_item(CLAVE);
        }
    }

    /// La API respondió que no hay sesión: si la había, es que terminó.
    pub fn terminar() {
        if leer().as_deref() == Some(ABIERTA) {
            guardar(TERMINADA);
        }
    }

    pub fn tomar_terminada() -> bool {
        let terminada = leer().as_deref() == Some(TERMINADA);
        if terminada {
            borrar();
        }
        terminada
    }
}

/// `true` una sola vez después de que una sesión abierta terminó sin que el visitante saliera.
pub fn tomar_aviso_sesion_terminada() -> bool {
    marca_sesion::tomar_terminada()
}

fn sin_sesion() -> ErrorCliente {
    marca_sesion::terminar();
    ErrorCliente::SinSesion
}

async fn interpretar<T: DeserializeOwned>(resp: Response) -> Result<T, ErrorCliente> {
    if resp.status() == 401 {
        return Err(sin_sesion());
    }
    if !resp.ok() {
        return Err(extraer_error(resp).await);
    }
    resp.json::<T>()
        .await
        .map_err(|_| ErrorCliente::Red("No se pudo leer la respuesta del servidor.".into()))
}

async fn extraer_error(resp: Response) -> ErrorCliente {
    let estado = resp.status();
    if let Ok(cuerpo) = resp.json::<CuerpoError>().await {
        if cuerpo.codigo == "sin_sesion" {
            return sin_sesion();
        }
        return ErrorCliente::Api {
            codigo: cuerpo.codigo,
            mensaje: cuerpo.mensaje,
        };
    }
    // Sin el JSON de la API, la respuesta la dio algo intermedio (el proxy) o el servidor está caído.
    ErrorCliente::Red(match estado {
        429 => {
            "Hiciste demasiadas solicitudes seguidas. Espera un momento y vuelve a intentar.".into()
        }
        502..=504 => {
            "La demo no está disponible en este momento. Vuelve a intentar en unos minutos.".into()
        }
        _ => format!("El servidor respondió con estado {estado}."),
    })
}

pub async fn get_json<T: DeserializeOwned>(ruta: &str) -> Result<T, ErrorCliente> {
    let resp = Request::get(ruta)
        .credentials(RequestCredentials::Include)
        .send()
        .await
        .map_err(|_| {
            ErrorCliente::Red(
                "No se pudo conectar con el servidor. Revisa que el backend esté arriba.".into(),
            )
        })?;
    interpretar(resp).await
}

pub async fn post_json<B: Serialize, T: DeserializeOwned>(
    ruta: &str,
    cuerpo: &B,
) -> Result<T, ErrorCliente> {
    let req = Request::post(ruta)
        .credentials(RequestCredentials::Include)
        .json(cuerpo)
        .map_err(|_| ErrorCliente::Red("No se pudo preparar la solicitud.".into()))?;
    let resp = req.send().await.map_err(|_| {
        ErrorCliente::Red(
            "No se pudo conectar con el servidor. Revisa que el backend esté arriba.".into(),
        )
    })?;
    interpretar(resp).await
}

pub async fn post_vacio(ruta: &str) -> Result<(), ErrorCliente> {
    let resp = Request::post(ruta)
        .credentials(RequestCredentials::Include)
        .send()
        .await
        .map_err(|_| ErrorCliente::Red("No se pudo conectar con el servidor.".into()))?;
    if resp.status() == 401 {
        return Err(sin_sesion());
    }
    if !resp.ok() {
        return Err(extraer_error(resp).await);
    }
    Ok(())
}

pub async fn post_sin_cuerpo<T: DeserializeOwned>(ruta: &str) -> Result<T, ErrorCliente> {
    let resp = Request::post(ruta)
        .credentials(RequestCredentials::Include)
        .send()
        .await
        .map_err(|_| ErrorCliente::Red("No se pudo conectar con el servidor.".into()))?;
    interpretar(resp).await
}

pub async fn patch_json<B: Serialize, T: DeserializeOwned>(
    ruta: &str,
    cuerpo: &B,
) -> Result<T, ErrorCliente> {
    let req = Request::patch(ruta)
        .credentials(RequestCredentials::Include)
        .json(cuerpo)
        .map_err(|_| ErrorCliente::Red("No se pudo preparar la solicitud.".into()))?;
    let resp = req
        .send()
        .await
        .map_err(|_| ErrorCliente::Red("No se pudo conectar con el servidor.".into()))?;
    interpretar(resp).await
}

pub async fn patch_sin_cuerpo<T: DeserializeOwned>(ruta: &str) -> Result<T, ErrorCliente> {
    let resp = Request::patch(ruta)
        .credentials(RequestCredentials::Include)
        .send()
        .await
        .map_err(|_| ErrorCliente::Red("No se pudo conectar con el servidor.".into()))?;
    interpretar(resp).await
}

pub async fn delete_json<T: DeserializeOwned>(ruta: &str) -> Result<T, ErrorCliente> {
    let resp = Request::delete(ruta)
        .credentials(RequestCredentials::Include)
        .send()
        .await
        .map_err(|_| ErrorCliente::Red("No se pudo conectar con el servidor.".into()))?;
    interpretar(resp).await
}

// ── Endpoints de Fase 3 ──────────────────────────────────────────────────────────────────────────

pub async fn listar_plantillas() -> Result<Vec<PlantillaDemo>, ErrorCliente> {
    get_json("/api/portal/demo/plantillas").await
}

#[derive(Serialize)]
struct EntradaDemo {
    plantilla_id: Option<i64>,
}

pub async fn entrar_demo(plantilla_id: Option<i64>) -> Result<UsuarioSesion, ErrorCliente> {
    let usuario = post_json("/api/portal/demo/entrar", &EntradaDemo { plantilla_id }).await?;
    marca_sesion::abrir();
    Ok(usuario)
}

pub async fn salir_demo() -> Result<(), ErrorCliente> {
    marca_sesion::borrar();
    post_vacio("/api/portal/demo/salir").await
}

pub async fn obtener_yo() -> Result<UsuarioSesion, ErrorCliente> {
    get_json("/api/portal/demo/yo").await
}

pub async fn obtener_resumen() -> Result<ResumenInicio, ErrorCliente> {
    get_json("/api/portal/resumen").await
}

pub async fn obtener_facturacion(filtro: Option<&str>) -> Result<ResumenFacturacion, ErrorCliente> {
    let ruta = match filtro {
        Some(f) if !f.is_empty() && f != "todas" => {
            format!("/api/portal/facturacion/boletas?filtro={f}")
        }
        _ => "/api/portal/facturacion/boletas".to_string(),
    };
    get_json(&ruta).await
}

pub async fn listar_pedidos(estado: Option<&str>) -> Result<Vec<PedidoResumen>, ErrorCliente> {
    let ruta = match estado {
        Some(e) if !e.is_empty() && e != "todos" => format!("/api/portal/pedidos?estado={e}"),
        _ => "/api/portal/pedidos".to_string(),
    };
    get_json(&ruta).await
}

pub async fn obtener_pedido(numero: &str) -> Result<PedidoDetalle, ErrorCliente> {
    get_json(&format!("/api/portal/pedidos/{numero}")).await
}

pub async fn obtener_suscripcion() -> Result<ResumenSuscripcion, ErrorCliente> {
    get_json("/api/portal/suscripcion").await
}

pub async fn obtener_cuenta() -> Result<CuentaCliente, ErrorCliente> {
    get_json("/api/portal/cuenta").await
}

// ── Escrituras (Fase 5) ──────────────────────────────────────────────────────────────────────────

#[derive(Serialize)]
struct EntradaPlan {
    plan_id: String,
}

pub async fn cambiar_plan(plan_id: &str) -> Result<ResumenSuscripcion, ErrorCliente> {
    post_json(
        "/api/portal/suscripcion/cambiar",
        &EntradaPlan {
            plan_id: plan_id.to_string(),
        },
    )
    .await
}

pub async fn cancelar_suscripcion() -> Result<ResumenSuscripcion, ErrorCliente> {
    post_sin_cuerpo("/api/portal/suscripcion/cancelar").await
}

pub async fn reactivar_suscripcion() -> Result<ResumenSuscripcion, ErrorCliente> {
    post_sin_cuerpo("/api/portal/suscripcion/reactivar").await
}

pub async fn actualizar_perfil(entrada: &EntradaPerfil) -> Result<CuentaCliente, ErrorCliente> {
    patch_json("/api/portal/cuenta/perfil", entrada).await
}

pub async fn actualizar_preferencias(
    preferencias: &PreferenciasAvisos,
) -> Result<PreferenciasAvisos, ErrorCliente> {
    patch_json("/api/portal/cuenta/preferencias", preferencias).await
}

pub async fn crear_direccion(entrada: &EntradaDireccion) -> Result<CuentaCliente, ErrorCliente> {
    post_json("/api/portal/cuenta/direcciones", entrada).await
}

pub async fn marcar_direccion_principal(id: i64) -> Result<CuentaCliente, ErrorCliente> {
    patch_sin_cuerpo(&format!("/api/portal/cuenta/direcciones/{id}/principal")).await
}

pub async fn eliminar_direccion(id: i64) -> Result<CuentaCliente, ErrorCliente> {
    delete_json(&format!("/api/portal/cuenta/direcciones/{id}")).await
}

pub async fn listar_metodos_pago() -> Result<Vec<MetodoPago>, ErrorCliente> {
    get_json("/api/portal/facturacion/metodos").await
}

pub async fn agregar_metodo_pago(
    entrada: &EntradaMetodoPago,
) -> Result<Vec<MetodoPago>, ErrorCliente> {
    post_json("/api/portal/facturacion/metodos", entrada).await
}

pub async fn marcar_metodo_principal(id: i64) -> Result<Vec<MetodoPago>, ErrorCliente> {
    patch_sin_cuerpo(&format!("/api/portal/facturacion/metodos/{id}/principal")).await
}

pub async fn eliminar_metodo_pago(id: i64) -> Result<Vec<MetodoPago>, ErrorCliente> {
    delete_json(&format!("/api/portal/facturacion/metodos/{id}")).await
}

pub async fn reintentar_boleta(id: i64) -> Result<ResumenFacturacion, ErrorCliente> {
    post_sin_cuerpo(&format!("/api/portal/facturacion/boletas/{id}/reintentar")).await
}

// ── Descargas y reinicio de demo (Fase 6) ────────────────────────────────────────────────────────

pub async fn reiniciar_demo() -> Result<UsuarioSesion, ErrorCliente> {
    post_sin_cuerpo("/api/portal/demo/reiniciar").await
}

/// Descarga un archivo binario (`PDF` o `CSV`) vía `fetch` + `Blob` URL para interceptar `401`
/// o errores JSON antes de disparar la descarga en el navegador.
pub async fn descargar_archivo(
    ruta: &str,
    nombre_por_defecto: &str,
    tipo_mime: &str,
) -> Result<(), ErrorCliente> {
    let resp = Request::get(ruta)
        .credentials(RequestCredentials::Include)
        .send()
        .await
        .map_err(|_| ErrorCliente::Red("No se pudo conectar con el servidor.".into()))?;

    if resp.status() == 401 {
        return Err(sin_sesion());
    }
    if !resp.ok() {
        return Err(extraer_error(resp).await);
    }

    let nombre = resp
        .headers()
        .get("content-disposition")
        .and_then(|hdr| {
            hdr.split("filename=")
                .nth(1)
                .map(|s| s.trim().trim_matches('"').to_string())
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| nombre_por_defecto.to_string());

    let bytes = resp
        .binary()
        .await
        .map_err(|_| ErrorCliente::Red("No se pudo leer el archivo descargado.".into()))?;

    let arreglo = Uint8Array::from(bytes.as_slice());
    let partes = Array::new();
    partes.push(&arreglo.buffer());

    let opciones = BlobPropertyBag::new();
    opciones.set_type(tipo_mime);

    let blob = Blob::new_with_u8_array_sequence_and_options(&partes, &opciones)
        .map_err(|_| ErrorCliente::Red("No se pudo preparar la descarga.".into()))?;

    let url = Url::create_object_url_with_blob(&blob)
        .map_err(|_| ErrorCliente::Red("No se pudo crear el enlace de descarga.".into()))?;

    let ventana = web_sys::window()
        .ok_or_else(|| ErrorCliente::Red("No se encontró el contexto del navegador.".into()))?;
    let documento = ventana
        .document()
        .ok_or_else(|| ErrorCliente::Red("No se encontró el documento del navegador.".into()))?;
    let enlace: HtmlAnchorElement = documento
        .create_element("a")
        .map_err(|_| ErrorCliente::Red("No se pudo iniciar la descarga.".into()))?
        .dyn_into()
        .map_err(|_| ErrorCliente::Red("No se pudo iniciar la descarga.".into()))?;

    enlace.set_href(&url);
    enlace.set_download(&nombre);
    enlace.click();
    let _ = Url::revoke_object_url(&url);

    Ok(())
}
