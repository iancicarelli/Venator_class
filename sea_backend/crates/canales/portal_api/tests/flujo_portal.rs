//! Pruebas de integración HTTP del canal `portal_api` con `tower::ServiceExt::oneshot` contra
//! PostgreSQL real en una BD desechable (`venator_api_prueba_*`). Si `DATABASE_URL` no está
//! definida, las pruebas se saltan avisando (mismo patrón que `migracion/tests/semilla.rs`).

use std::{net::SocketAddr, time::Duration};

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use portal_api::{ConfigProteccion, ConfigSesion, EstadoApp};
use sea_orm::{ConnectionTrait, Database, DatabaseConnection, DbErr, Statement};
use serde_json::{Value, json};
use tower::ServiceExt;

/// `caso` distingue las BD de las pruebas, que corren en paralelo dentro del mismo proceso.
async fn preparar_bd_desechable(
    caso: &str,
) -> Result<Option<(DatabaseConnection, DatabaseConnection, String)>, DbErr> {
    let _ = dotenvy::from_filename("../../../.env");
    let Ok(url) = std::env::var("DATABASE_URL") else {
        eprintln!("DATABASE_URL no definida: se salta la prueba HTTP de integración");
        return Ok(None);
    };

    let (base, _) = url.rsplit_once('/').expect("DATABASE_URL sin nombre de BD");
    let nombre = format!("venator_api_prueba_{caso}_{}", std::process::id());
    let admin = Database::connect(&url).await?;
    admin
        .execute_unprepared(&format!("DROP DATABASE IF EXISTS {nombre} WITH (FORCE)"))
        .await?;
    admin
        .execute_unprepared(&format!("CREATE DATABASE {nombre}"))
        .await?;

    let bd = Database::connect(format!("{base}/{nombre}")).await?;
    migracion::preparar(&bd).await?;
    Ok(Some((admin, bd, nombre)))
}

async fn contar(bd: &DatabaseConnection, sql: &str) -> i64 {
    bd.query_one_raw(Statement::from_string(bd.get_database_backend(), sql))
        .await
        .unwrap()
        .unwrap()
        .try_get_by_index(0)
        .unwrap()
}

async fn leer_texto(bd: &DatabaseConnection, sql: &str) -> String {
    bd.query_one_raw(Statement::from_string(bd.get_database_backend(), sql))
        .await
        .unwrap()
        .unwrap()
        .try_get_by_index(0)
        .unwrap()
}

fn extraer_cookie(resp: &axum::http::Response<Body>) -> String {
    let set_cookie = resp
        .headers()
        .get(header::SET_COOKIE)
        .expect("falta cabecera Set-Cookie")
        .to_str()
        .unwrap();
    set_cookie
        .split(';')
        .next()
        .expect("Set-Cookie vacía")
        .to_string()
}

async fn enviar(
    app: &Router,
    metodo: Method,
    ruta: &str,
    cookie: Option<&str>,
    cuerpo: Option<Value>,
) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    let mut builder = Request::builder().method(metodo).uri(ruta);
    if let Some(c) = cookie {
        builder = builder.header(header::COOKIE, c);
    }
    let body = match cuerpo {
        Some(v) => {
            builder = builder.header(header::CONTENT_TYPE, "application/json");
            Body::from(v.to_string())
        }
        None => Body::empty(),
    };
    let resp = app
        .clone()
        .oneshot(builder.body(body).unwrap())
        .await
        .unwrap();
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = resp
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes()
        .to_vec();
    (status, headers, bytes)
}

#[tokio::test]
async fn flujo_completo_portal_api() -> Result<(), DbErr> {
    let Some((admin, bd, nombre_bd)) = preparar_bd_desechable("flujo").await? else {
        return Ok(());
    };

    let app = Router::new().nest(
        "/api",
        portal_api::router(EstadoApp::new(
            bd.clone(),
            ConfigSesion::default(),
            ConfigProteccion::default(),
        )),
    );

    let resultado = async {
        // 0. Salud y OpenAPI públicos.
        let (st, _, body) = enviar(&app, Method::GET, "/api/salud", None, None).await;
        assert_eq!(st, StatusCode::OK);
        let salud: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(salud["estado"], "ok");

        let (st, _, body) = enviar(&app, Method::GET, "/api/openapi.json", None, None).await;
        assert_eq!(st, StatusCode::OK);
        let openapi: Value = serde_json::from_slice(&body).unwrap();
        assert!(openapi["paths"]["/api/portal/resumen"].is_object());

        // 1. Petición a /api/portal/resumen sin cookie -> 401 sin_sesion.
        let (st, _, body) = enviar(&app, Method::GET, "/api/portal/resumen", None, None).await;
        assert_eq!(st, StatusCode::UNAUTHORIZED);
        let err: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(err["codigo"], "sin_sesion");

        // JSON mal formado en /demo/entrar -> 400 JSON (nunca texto plano).
        let req_roto = Request::builder()
            .method(Method::POST)
            .uri("/api/portal/demo/entrar")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from("{mal_formado"))
            .unwrap();
        let resp_roto = app.clone().oneshot(req_roto).await.unwrap();
        assert_eq!(resp_roto.status(), StatusCode::BAD_REQUEST);
        let err_roto: Value =
            serde_json::from_slice(&resp_roto.into_body().collect().await.unwrap().to_bytes())
                .unwrap();
        assert_eq!(err_roto["codigo"], "solicitud_invalida");

        // 2. Entrar como Martina (plantilla 1) -> leer resumen/pedidos/boletas -> editar perfil,
        //    cambiar plan y crear dirección -> confirmar persistencia y aislamiento de plantilla.
        let req_entrar = Request::builder()
            .method(Method::POST)
            .uri("/api/portal/demo/entrar")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json!({ "plantilla_id": 1 }).to_string()))
            .unwrap();
        let resp_entrar = app.clone().oneshot(req_entrar).await.unwrap();
        assert_eq!(resp_entrar.status(), StatusCode::OK);
        let cookie = extraer_cookie(&resp_entrar);
        assert!(cookie.starts_with("venator_sesion="));

        let (st, _, body) = enviar(
            &app,
            Method::GET,
            "/api/portal/resumen",
            Some(&cookie),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let resumen: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(resumen["usuario"]["nombre"], "Martina Fuentes");
        assert!(resumen["pedido_activo"].is_object());

        let (st, _, body) = enviar(
            &app,
            Method::GET,
            "/api/portal/pedidos",
            Some(&cookie),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let pedidos: Vec<Value> = serde_json::from_slice(&body).unwrap();
        assert_eq!(pedidos.len(), 7);

        let (st, _, body) = enviar(
            &app,
            Method::GET,
            "/api/portal/facturacion/boletas",
            Some(&cookie),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let fact: Value = serde_json::from_slice(&body).unwrap();
        let boletas = fact["boletas"].as_array().unwrap();
        assert_eq!(boletas.len(), 12);
        let emitida_id = boletas.iter().find(|b| !b["folio"].is_null()).unwrap()["id"]
            .as_i64()
            .unwrap();
        let pendiente_id = boletas.iter().find(|b| b["folio"].is_null()).unwrap()["id"]
            .as_i64()
            .unwrap();

        // 4. Descargar PDF de boleta emitida (200, empieza con %PDF-) vs pendiente (422).
        let (st, hdrs, pdf_bytes) = enviar(
            &app,
            Method::GET,
            &format!("/api/portal/facturacion/boletas/{emitida_id}/pdf"),
            Some(&cookie),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(hdrs.get(header::CONTENT_TYPE).unwrap(), "application/pdf");
        assert!(pdf_bytes.starts_with(b"%PDF-"));

        let (st, _, body) = enviar(
            &app,
            Method::GET,
            &format!("/api/portal/facturacion/boletas/{pendiente_id}/pdf"),
            Some(&cookie),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
        let err_pdf: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(err_pdf["codigo"], "validacion");

        // Exportación CSV
        let (st, _, csv_bytes) = enviar(
            &app,
            Method::GET,
            "/api/portal/facturacion/boletas/exportar.csv",
            Some(&cookie),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let csv_txt = String::from_utf8(csv_bytes).unwrap();
        assert!(csv_txt.contains("folio,fecha,tipo,concepto,monto_clp,estado"));

        // Editar perfil, cambiar plan a Ultra y crear una nueva dirección principal.
        let (st, _, body) = enviar(
            &app,
            Method::PATCH,
            "/api/portal/cuenta/perfil",
            Some(&cookie),
            Some(json!({
                "nombre": "Martina Prueba",
                "nombre_corto": "Marti",
                "correo": "marti.prueba@example.com",
                "telefono": "+56 9 0000 1234"
            })),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let cuenta: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(cuenta["perfil"]["nombre"], "Martina Prueba");

        let (st, _, body) = enviar(
            &app,
            Method::POST,
            "/api/portal/suscripcion/cambiar",
            Some(&cookie),
            Some(json!({ "plan_id": "ultra" })),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let sus: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(sus["actual"]["plan_id"], "ultra");

        let (st, _, body) = enviar(
            &app,
            Method::POST,
            "/api/portal/cuenta/direcciones",
            Some(&cookie),
            Some(json!({
                "etiqueta": "Taller",
                "calle": "Av. Prueba",
                "numero": "42",
                "depto": null,
                "comuna": "Providencia",
                "region": "Metropolitana",
                "principal": true
            })),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let cuenta_dir: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(cuenta_dir["direcciones"].as_array().unwrap().len(), 3);

        // Confirmar persistencia al volver a leer /demo/yo.
        let (st, _, body) = enviar(
            &app,
            Method::GET,
            "/api/portal/demo/yo",
            Some(&cookie),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let yo: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(yo["nombre"], "Martina Prueba");
        assert_eq!(yo["plan_id"], "ultra");

        // Confirmar que el cliente plantilla (plantilla_id IS NULL) NO se modificó.
        let nombre_plantilla = leer_texto(
            &bd,
            "SELECT nombre FROM clientes WHERE id = 1 AND plantilla_id IS NULL",
        )
        .await;
        assert_eq!(nombre_plantilla, "Martina Fuentes");
        let plan_plantilla = leer_texto(
            &bd,
            "SELECT plan_id FROM suscripciones WHERE cliente_id = 1",
        )
        .await;
        assert_eq!(plan_plantilla, "premium");

        // Probar /demo/reiniciar con la misma cookie.
        let (st, _, body) = enviar(
            &app,
            Method::POST,
            "/api/portal/demo/reiniciar",
            Some(&cookie),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let reiniciada: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(reiniciada["nombre"], "Martina Fuentes");
        assert_eq!(reiniciada["plan_id"], "premium");
        assert_eq!(
            contar(
                &bd,
                "SELECT count(*) FROM clientes WHERE plantilla_id IS NOT NULL"
            )
            .await,
            1
        );

        // 3. Salir -> borrado en cascada y la cookie ya no sirve (401).
        let (st, hdrs, _) = enviar(
            &app,
            Method::POST,
            "/api/portal/demo/salir",
            Some(&cookie),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::NO_CONTENT);
        assert!(
            hdrs.get(header::SET_COOKIE)
                .unwrap()
                .to_str()
                .unwrap()
                .contains("Max-Age=0")
        );

        let (st, _, _) = enviar(
            &app,
            Method::GET,
            "/api/portal/demo/yo",
            Some(&cookie),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::UNAUTHORIZED);

        assert_eq!(
            contar(
                &bd,
                "SELECT count(*) FROM clientes WHERE plantilla_id IS NOT NULL"
            )
            .await,
            0
        );
        assert_eq!(contar(&bd, "SELECT count(*) FROM sesiones_demo").await, 0);
        assert_eq!(
            contar(
                &bd,
                "SELECT count(*) FROM clientes WHERE plantilla_id IS NULL"
            )
            .await,
            3
        );

        Ok::<(), DbErr>(())
    }
    .await;

    bd.close().await?;
    admin
        .execute_unprepared(&format!("DROP DATABASE IF EXISTS {nombre_bd} WITH (FORCE)"))
        .await?;
    resultado
}

/// PostgreSQL no acepta `\0` en `text`: debe rechazarse antes de llegar a la BD, nunca con un 500.
#[tokio::test]
async fn rechaza_caracteres_de_control() -> Result<(), DbErr> {
    let Some((admin, bd, nombre_bd)) = preparar_bd_desechable("control").await? else {
        return Ok(());
    };
    let app = Router::new().nest(
        "/api",
        portal_api::router(EstadoApp::new(
            bd.clone(),
            ConfigSesion::default(),
            ConfigProteccion::default(),
        )),
    );

    // Se juntan los fallos en vez de cortar en el primero: así la BD desechable siempre se borra.
    let mut fallos: Vec<String> = Vec::new();
    let (_, hdrs, _) = enviar(&app, Method::POST, "/api/portal/demo/entrar", None, None).await;
    let cookie = hdrs[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();

    let perfil = json!({
        "nombre": "Martina", "nombre_corto": "Marti",
        "correo": "marti@example.com", "telefono": "+56 9 0000 1234"
    });
    let direccion = json!({
        "etiqueta": "Taller", "calle": "Av. Prueba", "numero": "42", "depto": "3B",
        "comuna": "Providencia", "region": "Metropolitana", "principal": false
    });
    let formularios = [
        (Method::PATCH, "/api/portal/cuenta/perfil", perfil),
        (Method::POST, "/api/portal/cuenta/direcciones", direccion),
    ];

    let mut casos: Vec<(Method, String, Option<Value>, StatusCode)> = Vec::new();
    for (metodo, ruta, base) in &formularios {
        // Cada campo de texto por separado, con nulo y con salto de línea en medio.
        for (campo, valor) in base.as_object().unwrap() {
            let Some(texto) = valor.as_str() else {
                continue;
            };
            for control in ['\0', '\n'] {
                let mut cuerpo = base.clone();
                let (inicio, fin) = texto.split_at(1);
                cuerpo[campo] = json!(format!("{inicio}{control}{fin}"));
                casos.push((
                    metodo.clone(),
                    ruta.to_string(),
                    Some(cuerpo),
                    StatusCode::UNPROCESSABLE_ENTITY,
                ));
            }
        }
        // Sin caracteres de control, el mismo formulario se acepta.
        casos.push((
            metodo.clone(),
            ruta.to_string(),
            Some(base.clone()),
            StatusCode::OK,
        ));
    }
    for numero in ["VN-1%00", "%00", "VN%0A1"] {
        casos.push((
            Method::GET,
            format!("/api/portal/pedidos/{numero}"),
            None,
            StatusCode::NOT_FOUND,
        ));
    }
    casos.push((
        Method::POST,
        "/api/portal/suscripcion/cambiar".to_string(),
        Some(json!({ "plan_id": "ul\0tra" })),
        StatusCode::UNPROCESSABLE_ENTITY,
    ));
    casos.push((
        Method::POST,
        "/api/portal/facturacion/metodos".to_string(),
        Some(json!({ "marca": "vi\0sa", "ultimos4": "1234", "vence_mes": 1, "vence_anio": 2030 })),
        StatusCode::UNPROCESSABLE_ENTITY,
    ));

    for (metodo, ruta, cuerpo, esperado) in casos {
        let detalle = format!("{metodo} {ruta} {cuerpo:?}");
        let (estado, _, _) = enviar(&app, metodo, &ruta, Some(&cookie), cuerpo).await;
        if estado != esperado {
            fallos.push(format!("{detalle}: {estado}, se esperaba {esperado}"));
        }
    }

    bd.close().await?;
    admin
        .execute_unprepared(&format!("DROP DATABASE IF EXISTS {nombre_bd} WITH (FORCE)"))
        .await?;
    assert!(fallos.is_empty(), "\n{}", fallos.join("\n"));
    Ok(())
}

const PROXY: &str = "10.9.0.2:5000";

fn app_con(bd: &DatabaseConnection, max_sesiones: i64, proteccion: ConfigProteccion) -> Router {
    let sesion = ConfigSesion {
        max_sesiones,
        ..Default::default()
    };
    Router::new().nest(
        "/api",
        portal_api::router(EstadoApp::new(bd.clone(), sesion, proteccion)),
    )
}

/// Solicitud que llega por el proxy de confianza en nombre de `ip`.
async fn enviar_desde(
    app: &Router,
    ip: &str,
    metodo: Method,
    ruta: &str,
    cookie: Option<&str>,
    cuerpo: Body,
) -> axum::http::Response<Body> {
    let conexion: SocketAddr = PROXY.parse().unwrap();
    let mut req = Request::builder()
        .method(metodo)
        .uri(ruta)
        .header("x-forwarded-for", ip)
        .extension(ConnectInfo(conexion));
    if let Some(c) = cookie {
        req = req.header(header::COOKIE, c);
    }
    app.clone()
        .oneshot(req.body(cuerpo).unwrap())
        .await
        .unwrap()
}

async fn entrar_desde(app: &Router, ip: &str, plantilla: i64) -> axum::http::Response<Body> {
    let cuerpo = Body::from(json!({ "plantilla_id": plantilla }).to_string());
    enviar_desde(
        app,
        ip,
        Method::POST,
        "/api/portal/demo/entrar",
        None,
        cuerpo,
    )
    .await
}

async fn codigo(resp: axum::http::Response<Body>) -> String {
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let error: Value = serde_json::from_slice(&bytes).unwrap();
    error["codigo"].as_str().unwrap().to_string()
}

/// Corre `caso` sobre una BD desechable y la borra aunque falle.
async fn con_bd<F, Fut>(nombre: &str, caso: F) -> Result<(), DbErr>
where
    F: FnOnce(DatabaseConnection) -> Fut,
    Fut: Future<Output = ()> + Send + 'static,
{
    let Some((admin, bd, nombre_bd)) = preparar_bd_desechable(nombre).await? else {
        return Ok(());
    };
    let resultado = tokio::spawn(caso(bd.clone())).await;
    bd.close().await?;
    admin
        .execute_unprepared(&format!("DROP DATABASE IF EXISTS {nombre_bd} WITH (FORCE)"))
        .await?;
    if let Err(error) = resultado {
        std::panic::resume_unwind(error.into_panic());
    }
    Ok(())
}

#[tokio::test]
async fn limita_por_ip_real() -> Result<(), DbErr> {
    con_bd("limites", |bd| async move {
        let proteccion = ConfigProteccion {
            redes_proxy: "10.9.0.0/24".parse().unwrap(),
            solicitudes_por_minuto: 20,
            ..Default::default()
        };
        let app = app_con(&bd, 200, proteccion);

        // Una entrada fallida no gasta cupo: siguen quedando las 10 de la hora.
        let resp = entrar_desde(&app, "203.0.113.7", 999).await;
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
        for _ in 0..10 {
            let resp = entrar_desde(&app, "203.0.113.7", 1).await;
            assert_eq!(resp.status(), StatusCode::OK);
        }
        let resp = entrar_desde(&app, "203.0.113.7", 1).await;
        assert_eq!(resp.status(), StatusCode::TOO_MANY_REQUESTS);
        let espera: u64 = resp.headers()[header::RETRY_AFTER]
            .to_str()
            .unwrap()
            .parse()
            .unwrap();
        assert!((3500..=3600).contains(&espera), "Retry-After: {espera}");
        assert_eq!(codigo(resp).await, "limite");

        // Otra IP detrás del mismo proxy puede seguir entrando.
        let resp = entrar_desde(&app, "203.0.113.8", 1).await;
        assert_eq!(resp.status(), StatusCode::OK);

        // Límite general: la primera IP lleva 12 solicitudes de 20.
        let leer = |ruta: &'static str| {
            enviar_desde(&app, "203.0.113.7", Method::GET, ruta, None, Body::empty())
        };
        for _ in 0..8 {
            assert_eq!(leer("/api/portal/demo/plantillas").await.status(), 200);
        }
        let resp = leer("/api/portal/demo/plantillas").await;
        assert_eq!(resp.status(), StatusCode::TOO_MANY_REQUESTS);
        assert!(resp.headers().contains_key(header::RETRY_AFTER));
        // El healthcheck queda fuera del límite.
        assert_eq!(leer("/api/salud").await.status(), StatusCode::OK);
    })
    .await
}

#[tokio::test]
async fn la_sesion_dura_una_hora_y_no_se_renueva() -> Result<(), DbErr> {
    con_bd("expira", |bd| async move {
        let app = app_con(&bd, 200, ConfigProteccion::default());
        let resp = entrar_desde(&app, "203.0.113.7", 1).await;
        let set_cookie = resp.headers()[header::SET_COOKIE].to_str().unwrap();
        assert!(set_cookie.contains("Max-Age=3600"), "{set_cookie}");
        let cookie = extraer_cookie(&resp);

        let yo = "/api/portal/demo/yo";
        let restante =
            "SELECT extract(epoch FROM expira_en - creada_en)::bigint FROM sesiones_demo";
        let (st, hdrs, _) = enviar(&app, Method::GET, yo, Some(&cookie), None).await;
        assert_eq!(st, StatusCode::OK);
        assert!(!hdrs.contains_key(header::SET_COOKIE));
        assert_eq!(contar(&bd, restante).await, 3600);

        bd.execute_unprepared("UPDATE sesiones_demo SET expira_en = now() - interval '1 second'")
            .await
            .unwrap();
        let (st, _, _) = enviar(&app, Method::GET, yo, Some(&cookie), None).await;
        assert_eq!(st, StatusCode::UNAUTHORIZED);
        assert_eq!(cuentas::services::purgar_expiradas(&bd).await.unwrap(), 1);
        assert_eq!(contar(&bd, "SELECT count(*) FROM clientes").await, 3);
    })
    .await
}

#[tokio::test]
async fn el_reinicio_diario_cierra_sesiones_y_se_puede_volver_a_entrar() -> Result<(), DbErr> {
    con_bd("reinicio", |bd| async move {
        let app = app_con(&bd, 200, ConfigProteccion::default());
        let cookie = extraer_cookie(&entrar_desde(&app, "203.0.113.7", 2).await);

        migracion::reiniciar(&bd).await.unwrap();

        let yo = "/api/portal/demo/yo";
        let (st, _, _) = enviar(&app, Method::GET, yo, Some(&cookie), None).await;
        assert_eq!(st, StatusCode::UNAUTHORIZED);
        assert_eq!(contar(&bd, "SELECT count(*) FROM clientes").await, 3);
        // Los perfiles conservan sus ids: la pantalla de entrada ya abierta sigue sirviendo.
        let resp = entrar_desde(&app, "203.0.113.7", 2).await;
        assert_eq!(resp.status(), StatusCode::OK);
    })
    .await
}

#[tokio::test]
async fn entrar_de_nuevo_reemplaza_la_sesion_solo_si_resulta() -> Result<(), DbErr> {
    con_bd("reemplazo", |bd| async move {
        let app = app_con(&bd, 1, ConfigProteccion::default());
        let (entrar, yo) = ("/api/portal/demo/entrar", "/api/portal/demo/yo");
        let primera = extraer_cookie(&entrar_desde(&app, "203.0.113.7", 1).await);

        // Falla (la plantilla no existe): la sesión anterior sigue viva.
        let cuerpo = Some(json!({ "plantilla_id": 999 }));
        let (st, _, _) = enviar(&app, Method::POST, entrar, Some(&primera), cuerpo).await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        let (st, _, _) = enviar(&app, Method::GET, yo, Some(&primera), None).await;
        assert_eq!(st, StatusCode::OK);

        // Con la demo llena, un visitante nuevo no entra…
        let resp = entrar_desde(&app, "203.0.113.8", 1).await;
        assert_eq!(resp.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(codigo(resp).await, "saturado");

        // …pero quien ya tenía sesión puede cambiar de perfil: ocupa su mismo lugar.
        let cuerpo = Some(json!({ "plantilla_id": 2 }));
        let (st, _, _) = enviar(&app, Method::POST, entrar, Some(&primera), cuerpo).await;
        assert_eq!(st, StatusCode::OK);
        let (st, _, _) = enviar(&app, Method::GET, yo, Some(&primera), None).await;
        assert_eq!(st, StatusCode::UNAUTHORIZED);
        assert_eq!(contar(&bd, "SELECT count(*) FROM sesiones_demo").await, 1);
    })
    .await
}

#[tokio::test]
async fn corta_cuerpos_grandes_y_solicitudes_lentas() -> Result<(), DbErr> {
    con_bd("tamano", |bd| async move {
        let app = app_con(&bd, 200, ConfigProteccion::default());
        let entrar = "/api/portal/demo/entrar";
        let grande = json!({ "plantilla_id": 1, "relleno": "x".repeat(16 * 1024) }).to_string();
        let ip = "203.0.113.7";
        let resp = enviar_desde(&app, ip, Method::POST, entrar, None, Body::from(grande)).await;
        assert_eq!(resp.status(), StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(codigo(resp).await, "cuerpo_grande");

        let app = app_con(
            &bd,
            200,
            ConfigProteccion {
                tiempo_maximo: Duration::from_millis(1),
                ..Default::default()
            },
        );
        let resp = entrar_desde(&app, ip, 1).await;
        assert_eq!(resp.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(codigo(resp).await, "tiempo_agotado");
        // La transacción a medias se deshizo.
        assert_eq!(contar(&bd, "SELECT count(*) FROM clientes").await, 3);
    })
    .await
}
