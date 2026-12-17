//! Lecturas del dominio `suscripciones`.

use std::collections::HashMap;

use chrono::NaiveDate;
use sea_orm::{DatabaseBackend, DatabaseConnection, FromQueryResult, Statement};

use crate::{
    error::ErrorSuscripcion,
    tipos::{PlanCatalogo, ResumenSuscripcion, SuscripcionActual},
};

#[derive(FromQueryResult)]
struct FilaPlan {
    id: String,
    nombre: String,
    precio_mensual: i32,
    gancho: String,
    orden: i16,
}

#[derive(FromQueryResult)]
struct FilaBeneficio {
    plan_id: String,
    texto: String,
}

#[derive(FromQueryResult)]
struct FilaSuscripcion {
    plan_id: String,
    plan_nombre: String,
    precio_mensual: i32,
    plan_orden: i16,
    estado: String,
    desde: NaiveDate,
    renueva_el: Option<NaiveDate>,
}

/// Lista los 3 planes del catálogo ordenados de menor a mayor, con sus beneficios.
pub async fn listar_planes(bd: &DatabaseConnection) -> Result<Vec<PlanCatalogo>, ErrorSuscripcion> {
    let planes = FilaPlan::find_by_statement(Statement::from_string(
        DatabaseBackend::Postgres,
        "SELECT id, nombre, precio_mensual, gancho, orden
         FROM planes
         ORDER BY orden ASC",
    ))
    .all(bd)
    .await?;

    let beneficios = FilaBeneficio::find_by_statement(Statement::from_string(
        DatabaseBackend::Postgres,
        "SELECT plan_id, texto
         FROM plan_beneficios
         ORDER BY plan_id ASC, orden ASC",
    ))
    .all(bd)
    .await?;

    let mut por_plan: HashMap<String, Vec<String>> = HashMap::new();
    for b in beneficios {
        por_plan.entry(b.plan_id).or_default().push(b.texto);
    }

    Ok(planes
        .into_iter()
        .map(|p| {
            let lista = por_plan.remove(&p.id).unwrap_or_default();
            PlanCatalogo {
                id: p.id,
                nombre: p.nombre,
                precio_mensual: p.precio_mensual,
                gancho: p.gancho,
                orden: p.orden,
                beneficios: lista,
            }
        })
        .collect())
}

/// Obtiene la suscripción actual del cliente, el catálogo completo y el siguiente plan superior (si existe).
pub async fn obtener_resumen(
    bd: &DatabaseConnection,
    cliente_id: i64,
) -> Result<ResumenSuscripcion, ErrorSuscripcion> {
    let planes = listar_planes(bd).await?;

    let fila = FilaSuscripcion::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT s.plan_id, p.nombre AS plan_nombre, p.precio_mensual,
                p.orden AS plan_orden, s.estado, s.desde, s.renueva_el
         FROM suscripciones s
         JOIN planes p ON p.id = s.plan_id
         WHERE s.cliente_id = $1",
        [cliente_id.into()],
    ))
    .one(bd)
    .await?
    .ok_or(ErrorSuscripcion::NoEncontrada)?;

    let beneficios = planes
        .iter()
        .find(|p| p.id == fila.plan_id)
        .map(|p| p.beneficios.clone())
        .unwrap_or_default();

    let plan_siguiente = planes
        .iter()
        .find(|p| p.orden > fila.plan_orden)
        .cloned();

    let actual = SuscripcionActual {
        plan_id: fila.plan_id,
        plan_nombre: fila.plan_nombre,
        precio_mensual: fila.precio_mensual,
        estado: fila.estado,
        desde: fila.desde,
        renueva_el: fila.renueva_el,
        beneficios,
    };

    Ok(ResumenSuscripcion {
        actual,
        planes,
        plan_siguiente,
    })
}
