//! Escrituras del dominio `suscripciones`: cambiar de plan, cancelar y reactivar.

use chrono::{Datelike, NaiveDate};
use sea_orm::{
    ConnectionTrait, DatabaseBackend, DatabaseConnection, FromQueryResult, Statement,
    TransactionTrait,
};

use crate::{error::ErrorSuscripcion, selectors, tipos::ResumenSuscripcion};

const MESES: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];

#[derive(FromQueryResult)]
struct FilaActual {
    plan_id: String,
    estado: String,
    renueva_el: Option<NaiveDate>,
    hoy_chile: NaiveDate,
}

#[derive(FromQueryResult)]
struct FilaPlanDestino {
    nombre: String,
    precio_mensual: i32,
}

#[derive(FromQueryResult)]
struct SoloId {
    id: i64,
}

fn concepto_suscripcion(nombre_plan: &str, fecha: NaiveDate) -> String {
    let idx = usize::try_from(fecha.month().saturating_sub(1))
        .unwrap_or(0)
        .min(11);
    format!("Suscripción {nombre_plan} · {}", MESES[idx])
}

/// Cambia el plan del cliente dentro de una transacción, actualizando `renueva_el` y la boleta
/// `pendiente` de suscripción para mantener facturación coherente.
pub async fn cambiar_plan(
    bd: &DatabaseConnection,
    cliente_id: i64,
    nuevo_plan_id: &str,
) -> Result<ResumenSuscripcion, ErrorSuscripcion> {
    let destino = nuevo_plan_id.trim().to_ascii_lowercase();
    if !matches!(destino.as_str(), "gratis" | "premium" | "ultra") {
        return Err(ErrorSuscripcion::Validacion(
            "el plan indicado no es válido (usa gratis, premium o ultra)".into(),
        ));
    }

    let txn = bd.begin().await?;

    let actual = FilaActual::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT plan_id, estado, renueva_el,
                (now() AT TIME ZONE 'America/Santiago')::date AS hoy_chile
         FROM suscripciones
         WHERE cliente_id = $1
         FOR UPDATE",
        [cliente_id.into()],
    ))
    .one(&txn)
    .await?
    .ok_or(ErrorSuscripcion::NoEncontrada)?;

    if actual.plan_id == destino && actual.estado == "activa" {
        return Err(ErrorSuscripcion::Validacion(
            "ya tienes este plan activo".into(),
        ));
    }

    if destino == "gratis" {
        txn.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            "UPDATE suscripciones
             SET plan_id = 'gratis', estado = 'activa', renueva_el = NULL
             WHERE cliente_id = $1",
            [cliente_id.into()],
        ))
        .await?;

        txn.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            "DELETE FROM boletas
             WHERE cliente_id = $1 AND tipo = 'suscripcion' AND estado = 'pendiente'",
            [cliente_id.into()],
        ))
        .await?;
    } else {
        let plan = FilaPlanDestino::find_by_statement(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            "SELECT nombre, precio_mensual FROM planes WHERE id = $1",
            [destino.clone().into()],
        ))
        .one(&txn)
        .await?
        .ok_or_else(|| ErrorSuscripcion::Validacion("el plan indicado no existe".into()))?;

        let nueva_renueva = match actual.renueva_el {
            Some(fecha) if fecha > actual.hoy_chile => fecha,
            _ => actual.hoy_chile + chrono::Duration::days(30),
        };

        txn.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            "UPDATE suscripciones
             SET plan_id = $2, estado = 'activa', renueva_el = $3
             WHERE cliente_id = $1",
            [cliente_id.into(), destino.into(), nueva_renueva.into()],
        ))
        .await?;

        let concepto = concepto_suscripcion(&plan.nombre, nueva_renueva);
        let pendiente = SoloId::find_by_statement(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            "SELECT id FROM boletas
             WHERE cliente_id = $1 AND tipo = 'suscripcion' AND estado = 'pendiente'
             ORDER BY id DESC
             LIMIT 1",
            [cliente_id.into()],
        ))
        .one(&txn)
        .await?;

        if let Some(boleta) = pendiente {
            txn.execute_raw(Statement::from_sql_and_values(
                DatabaseBackend::Postgres,
                "UPDATE boletas
                 SET concepto = $2, fecha = $3, monto = $4
                 WHERE id = $1",
                [
                    boleta.id.into(),
                    concepto.into(),
                    nueva_renueva.into(),
                    plan.precio_mensual.into(),
                ],
            ))
            .await?;
        } else {
            txn.execute_raw(Statement::from_sql_and_values(
                DatabaseBackend::Postgres,
                "INSERT INTO boletas (cliente_id, folio, tipo, pedido_id, concepto, fecha, monto, estado)
                 VALUES ($1, NULL, 'suscripcion', NULL, $2, $3, $4, 'pendiente')",
                [
                    cliente_id.into(),
                    concepto.into(),
                    nueva_renueva.into(),
                    plan.precio_mensual.into(),
                ],
            ))
            .await?;
        }
    }

    txn.commit().await?;
    selectors::obtener_resumen(bd, cliente_id).await
}

/// Cancela la suscripción paga activa: conserva beneficios hasta `renueva_el` y elimina el cobro
/// pendiente programado.
pub async fn cancelar(
    bd: &DatabaseConnection,
    cliente_id: i64,
) -> Result<ResumenSuscripcion, ErrorSuscripcion> {
    let txn = bd.begin().await?;

    let actual = FilaActual::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT plan_id, estado, renueva_el,
                (now() AT TIME ZONE 'America/Santiago')::date AS hoy_chile
         FROM suscripciones
         WHERE cliente_id = $1
         FOR UPDATE",
        [cliente_id.into()],
    ))
    .one(&txn)
    .await?
    .ok_or(ErrorSuscripcion::NoEncontrada)?;

    if actual.plan_id == "gratis" {
        return Err(ErrorSuscripcion::Validacion(
            "el plan Gratis no se puede cancelar".into(),
        ));
    }
    if actual.estado == "cancelada" {
        return Err(ErrorSuscripcion::Validacion(
            "tu suscripción ya está cancelada".into(),
        ));
    }

    txn.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "UPDATE suscripciones SET estado = 'cancelada' WHERE cliente_id = $1",
        [cliente_id.into()],
    ))
    .await?;

    txn.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "DELETE FROM boletas
         WHERE cliente_id = $1 AND tipo = 'suscripcion' AND estado = 'pendiente'",
        [cliente_id.into()],
    ))
    .await?;

    txn.commit().await?;
    selectors::obtener_resumen(bd, cliente_id).await
}

/// Reactiva una suscripción paga previamente cancelada y vuelve a programar su próximo cobro.
pub async fn reactivar(
    bd: &DatabaseConnection,
    cliente_id: i64,
) -> Result<ResumenSuscripcion, ErrorSuscripcion> {
    let txn = bd.begin().await?;

    let actual = FilaActual::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT plan_id, estado, renueva_el,
                (now() AT TIME ZONE 'America/Santiago')::date AS hoy_chile
         FROM suscripciones
         WHERE cliente_id = $1
         FOR UPDATE",
        [cliente_id.into()],
    ))
    .one(&txn)
    .await?
    .ok_or(ErrorSuscripcion::NoEncontrada)?;

    if actual.plan_id == "gratis" {
        return Err(ErrorSuscripcion::Validacion(
            "el plan Gratis siempre está activo".into(),
        ));
    }
    if actual.estado == "activa" {
        return Err(ErrorSuscripcion::Validacion(
            "tu suscripción ya está activa".into(),
        ));
    }

    let plan = FilaPlanDestino::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT nombre, precio_mensual FROM planes WHERE id = $1",
        [actual.plan_id.into()],
    ))
    .one(&txn)
    .await?
    .ok_or(ErrorSuscripcion::NoEncontrada)?;

    let nueva_renueva = match actual.renueva_el {
        Some(fecha) if fecha > actual.hoy_chile => fecha,
        _ => actual.hoy_chile + chrono::Duration::days(30),
    };

    txn.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "UPDATE suscripciones
         SET estado = 'activa', renueva_el = $2
         WHERE cliente_id = $1",
        [cliente_id.into(), nueva_renueva.into()],
    ))
    .await?;

    let tiene_pendiente = SoloId::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT id FROM boletas
         WHERE cliente_id = $1 AND tipo = 'suscripcion' AND estado = 'pendiente'
         LIMIT 1",
        [cliente_id.into()],
    ))
    .one(&txn)
    .await?
    .is_some();

    if !tiene_pendiente {
        let concepto = concepto_suscripcion(&plan.nombre, nueva_renueva);
        txn.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            "INSERT INTO boletas (cliente_id, folio, tipo, pedido_id, concepto, fecha, monto, estado)
             VALUES ($1, NULL, 'suscripcion', NULL, $2, $3, $4, 'pendiente')",
            [
                cliente_id.into(),
                concepto.into(),
                nueva_renueva.into(),
                plan.precio_mensual.into(),
            ],
        ))
        .await?;
    }

    txn.commit().await?;
    selectors::obtener_resumen(bd, cliente_id).await
}
