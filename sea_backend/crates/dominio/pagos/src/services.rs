//! Escrituras del dominio `pagos`: medios de pago ficticios enmascarados y reintento de cobro.

use chrono::{Datelike, NaiveDate};
use sea_orm::{
    ConnectionTrait, DatabaseBackend, DatabaseConnection, FromQueryResult, Statement,
    TransactionTrait,
};

use crate::{
    error::ErrorPago,
    selectors,
    tipos::{EntradaMetodoPago, MetodoPago, ResumenFacturacion},
};

const MAX_METODOS: i64 = 5;

#[derive(FromQueryResult)]
struct Conteo {
    total: i64,
}

#[derive(FromQueryResult)]
struct FechaHoy {
    hoy: NaiveDate,
}

#[derive(FromQueryResult)]
struct FilaMetodoElim {
    principal: bool,
}

#[derive(FromQueryResult)]
struct FilaSuscripcionEstado {
    plan_id: String,
    estado: String,
}

#[derive(FromQueryResult)]
struct FilaBoletaReintento {
    folio: Option<i32>,
    estado: String,
}

#[derive(FromQueryResult)]
struct SiguienteFolio {
    folio: i32,
}

/// Agrega un medio de pago de prueba (solo marca, últimos 4 dígitos y vencimiento futuro; máx. 5).
pub async fn agregar_metodo(
    bd: &DatabaseConnection,
    cliente_id: i64,
    entrada: EntradaMetodoPago,
) -> Result<Vec<MetodoPago>, ErrorPago> {
    let marca = entrada.marca.trim().to_ascii_lowercase();
    if !matches!(marca.as_str(), "visa" | "mastercard" | "amex") {
        return Err(ErrorPago::Validacion(
            "la marca debe ser visa, mastercard o amex".into(),
        ));
    }

    let ultimos4 = entrada.ultimos4.trim().to_string();
    if ultimos4.len() != 4 || !ultimos4.chars().all(|c| c.is_ascii_digit()) {
        return Err(ErrorPago::Validacion(
            "ingresa exactamente 4 dígitos numéricos de prueba".into(),
        ));
    }

    if !(1..=12).contains(&entrada.vence_mes) {
        return Err(ErrorPago::Validacion(
            "el mes de vencimiento debe estar entre 1 y 12".into(),
        ));
    }
    if !(2000..=2100).contains(&entrada.vence_anio) {
        return Err(ErrorPago::Validacion(
            "el año de vencimiento no es válido".into(),
        ));
    }

    let txn = bd.begin().await?;

    let hoy = FechaHoy::find_by_statement(Statement::from_string(
        DatabaseBackend::Postgres,
        "SELECT (now() AT TIME ZONE 'America/Santiago')::date AS hoy",
    ))
    .one(&txn)
    .await?
    .map(|f| f.hoy)
    .unwrap_or_else(|| chrono::Utc::now().date_naive());

    let anio_actual = hoy.year() as i16;
    let mes_actual = hoy.month() as i16;
    if (entrada.vence_anio, entrada.vence_mes) < (anio_actual, mes_actual) {
        return Err(ErrorPago::Validacion(
            "la fecha de vencimiento debe estar vigente".into(),
        ));
    }

    let existentes = Conteo::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT count(*)::bigint AS total FROM metodos_pago WHERE cliente_id = $1",
        [cliente_id.into()],
    ))
    .one(&txn)
    .await?
    .map(|c| c.total)
    .unwrap_or(0);

    if existentes >= MAX_METODOS {
        return Err(ErrorPago::Validacion(format!(
            "puedes guardar hasta {MAX_METODOS} medios de pago en la demo"
        )));
    }

    let sera_principal = entrada.principal || existentes == 0;
    if sera_principal {
        txn.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            "UPDATE metodos_pago SET principal = false WHERE cliente_id = $1 AND principal",
            [cliente_id.into()],
        ))
        .await?;
    }

    txn.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "INSERT INTO metodos_pago (cliente_id, marca, ultimos4, vence_mes, vence_anio, principal)
         VALUES ($1, $2, $3, $4, $5, $6)",
        [
            cliente_id.into(),
            marca.into(),
            ultimos4.into(),
            entrada.vence_mes.into(),
            entrada.vence_anio.into(),
            sera_principal.into(),
        ],
    ))
    .await?;

    txn.commit().await?;
    selectors::listar_metodos(bd, cliente_id).await
}

/// Marca un medio de pago existente del cliente como predeterminado.
pub async fn marcar_principal(
    bd: &DatabaseConnection,
    cliente_id: i64,
    metodo_id: i64,
) -> Result<Vec<MetodoPago>, ErrorPago> {
    let txn = bd.begin().await?;

    let existe = FilaMetodoElim::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT principal FROM metodos_pago WHERE id = $1 AND cliente_id = $2",
        [metodo_id.into(), cliente_id.into()],
    ))
    .one(&txn)
    .await?;

    if existe.is_none() {
        return Err(ErrorPago::MetodoNoEncontrado);
    }

    txn.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "UPDATE metodos_pago SET principal = false WHERE cliente_id = $1 AND principal",
        [cliente_id.into()],
    ))
    .await?;

    txn.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "UPDATE metodos_pago SET principal = true WHERE id = $1 AND cliente_id = $2",
        [metodo_id.into(), cliente_id.into()],
    ))
    .await?;

    txn.commit().await?;
    selectors::listar_metodos(bd, cliente_id).await
}

/// Elimina un medio de pago del cliente. Impide borrar el último si existe un plan pago activo.
pub async fn eliminar_metodo(
    bd: &DatabaseConnection,
    cliente_id: i64,
    metodo_id: i64,
) -> Result<Vec<MetodoPago>, ErrorPago> {
    let txn = bd.begin().await?;

    let objetivo = FilaMetodoElim::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT principal FROM metodos_pago WHERE id = $1 AND cliente_id = $2 FOR UPDATE",
        [metodo_id.into(), cliente_id.into()],
    ))
    .one(&txn)
    .await?
    .ok_or(ErrorPago::MetodoNoEncontrado)?;

    let total = Conteo::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT count(*)::bigint AS total FROM metodos_pago WHERE cliente_id = $1",
        [cliente_id.into()],
    ))
    .one(&txn)
    .await?
    .map(|c| c.total)
    .unwrap_or(0);

    if total <= 1 {
        let sus = FilaSuscripcionEstado::find_by_statement(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            "SELECT plan_id, estado FROM suscripciones WHERE cliente_id = $1",
            [cliente_id.into()],
        ))
        .one(&txn)
        .await?;

        if let Some(s) = sus
            && s.plan_id != "gratis"
            && s.estado == "activa"
        {
            return Err(ErrorPago::Validacion(
                "no puedes eliminar tu único medio de pago mientras tengas un plan pago activo"
                    .into(),
            ));
        }
    }

    txn.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "DELETE FROM metodos_pago WHERE id = $1 AND cliente_id = $2",
        [metodo_id.into(), cliente_id.into()],
    ))
    .await?;

    if objetivo.principal {
        txn.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            "UPDATE metodos_pago
             SET principal = true
             WHERE id = (SELECT id FROM metodos_pago WHERE cliente_id = $1 ORDER BY id ASC LIMIT 1)",
            [cliente_id.into()],
        ))
        .await?;
    }

    txn.commit().await?;
    selectors::listar_metodos(bd, cliente_id).await
}

/// Simula el reintento exitoso de cobro de una boleta `rechazada`, dejándola `pagada` y
/// asignando `MAX(folio) + 1` del cliente si aún no tenía folio emitido.
pub async fn reintentar_boleta(
    bd: &DatabaseConnection,
    cliente_id: i64,
    boleta_id: i64,
) -> Result<ResumenFacturacion, ErrorPago> {
    let txn = bd.begin().await?;

    let boleta = FilaBoletaReintento::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT folio, estado FROM boletas WHERE id = $1 AND cliente_id = $2 FOR UPDATE",
        [boleta_id.into(), cliente_id.into()],
    ))
    .one(&txn)
    .await?
    .ok_or(ErrorPago::BoletaNoEncontrada)?;

    if boleta.estado != "rechazada" {
        return Err(ErrorPago::Validacion(
            "solo se pueden reintentar boletas con cobro rechazado".into(),
        ));
    }

    let folio_final = match boleta.folio {
        Some(f) => f,
        None => SiguienteFolio::find_by_statement(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            "SELECT (COALESCE(MAX(folio), 180000) + 1)::integer AS folio
             FROM boletas
             WHERE cliente_id = $1",
            [cliente_id.into()],
        ))
        .one(&txn)
        .await?
        .map(|s| s.folio)
        .unwrap_or(180001),
    };

    txn.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "UPDATE boletas
         SET estado = 'pagada', folio = $3
         WHERE id = $1 AND cliente_id = $2",
        [boleta_id.into(), cliente_id.into(), folio_final.into()],
    ))
    .await?;

    txn.commit().await?;
    selectors::obtener_facturacion(bd, cliente_id, None).await
}
