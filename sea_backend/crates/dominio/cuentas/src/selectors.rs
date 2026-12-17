//! Lecturas del dominio `cuentas`.

use chrono::{DateTime, NaiveDate, Utc};
use sea_orm::{DatabaseBackend, DatabaseConnection, FromQueryResult, Statement};

use crate::{
    error::ErrorCuenta,
    tipos::{PlantillaDemo, SesionActiva, UsuarioSesion},
};

#[derive(FromQueryResult)]
struct FilaPlantilla {
    id: i64,
    nombre: String,
    nombre_corto: String,
    plan_id: String,
    plan_nombre: String,
    plan_precio: i32,
    plan_gancho: String,
}

#[derive(FromQueryResult)]
struct FilaSesion {
    cliente_id: i64,
    plantilla_id: i64,
    expira_en: DateTime<Utc>,
}

#[derive(FromQueryResult)]
struct FilaUsuario {
    nombre: String,
    nombre_corto: String,
    correo: String,
    plan_id: String,
    plan_nombre: String,
    plan_estado: String,
    renueva_el: Option<NaiveDate>,
}

/// Lista los clientes plantilla de la semilla junto con su plan actual.
pub async fn listar_plantillas(bd: &DatabaseConnection) -> Result<Vec<PlantillaDemo>, ErrorCuenta> {
    let stmt = Statement::from_string(
        DatabaseBackend::Postgres,
        "SELECT c.id, c.nombre, c.nombre_corto,
                p.id AS plan_id, p.nombre AS plan_nombre,
                p.precio_mensual AS plan_precio, p.gancho AS plan_gancho
         FROM clientes c
         JOIN suscripciones s ON s.cliente_id = c.id
         JOIN planes p ON p.id = s.plan_id
         WHERE c.plantilla_id IS NULL
         ORDER BY c.id ASC",
    );

    let filas = FilaPlantilla::find_by_statement(stmt).all(bd).await?;
    Ok(filas
        .into_iter()
        .map(|f| PlantillaDemo {
            id: f.id,
            nombre: f.nombre,
            nombre_corto: f.nombre_corto,
            plan_id: f.plan_id,
            plan_nombre: f.plan_nombre,
            plan_precio: f.plan_precio,
            plan_gancho: f.plan_gancho,
        })
        .collect())
}

/// Busca una sesión activa (no expirada) por el hash de su token.
pub async fn obtener_sesion(
    bd: &DatabaseConnection,
    token_hash: &str,
) -> Result<Option<SesionActiva>, ErrorCuenta> {
    let stmt = Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT s.cliente_id, c.plantilla_id, s.expira_en
         FROM sesiones_demo s
         JOIN clientes c ON c.id = s.cliente_id
         WHERE s.id = $1
           AND s.expira_en > now()
           AND c.plantilla_id IS NOT NULL",
        [token_hash.into()],
    );

    let fila = FilaSesion::find_by_statement(stmt).one(bd).await?;
    Ok(fila.map(|f| SesionActiva {
        cliente_id: f.cliente_id,
        plantilla_id: f.plantilla_id,
        expira_en: f.expira_en,
    }))
}

/// Datos básicos del cliente de la sesión para el marco del portal (`GET /api/portal/demo/yo`).
pub async fn obtener_usuario_sesion(
    bd: &DatabaseConnection,
    cliente_id: i64,
) -> Result<UsuarioSesion, ErrorCuenta> {
    let stmt = Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT c.nombre, c.nombre_corto, c.correo,
                p.id AS plan_id, p.nombre AS plan_nombre,
                s.estado AS plan_estado, s.renueva_el
         FROM clientes c
         JOIN suscripciones s ON s.cliente_id = c.id
         JOIN planes p ON p.id = s.plan_id
         WHERE c.id = $1",
        [cliente_id.into()],
    );

    let fila = FilaUsuario::find_by_statement(stmt)
        .one(bd)
        .await?
        .ok_or(ErrorCuenta::SinSesion)?;

    Ok(UsuarioSesion {
        nombre: fila.nombre,
        nombre_corto: fila.nombre_corto,
        correo: fila.correo,
        plan_id: fila.plan_id,
        plan_nombre: fila.plan_nombre,
        plan_estado: fila.plan_estado,
        renueva_el: fila.renueva_el,
    })
}
