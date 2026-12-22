//! Escrituras del dominio `clientes`: perfil, preferencias de avisos y libreta de direcciones.

use sea_orm::{
    ConnectionTrait, DatabaseBackend, DatabaseConnection, FromQueryResult, Statement,
    TransactionTrait,
};

use crate::{
    error::ErrorCliente,
    selectors,
    tipos::{CuentaCliente, EntradaDireccion, EntradaPerfil, PreferenciasAvisos},
};

const MAX_DIRECCIONES: i64 = 5;

#[derive(FromQueryResult)]
struct Conteo {
    total: i64,
}

#[derive(FromQueryResult)]
struct FilaDirElim {
    principal: bool,
}

/// Rechaza nulos, saltos de línea y demás caracteres de control. Son campos de una sola línea y,
/// además, PostgreSQL no acepta `\0` en `text`.
fn validar_sin_control(campo: &str, valor: &str) -> Result<(), ErrorCliente> {
    if valor.contains(char::is_control) {
        return Err(ErrorCliente::Validacion(format!(
            "{campo} contiene caracteres no permitidos"
        )));
    }
    Ok(())
}

/// Valida un campo de texto: largo en caracteres y sin caracteres de control.
fn validar_texto(campo: &str, valor: &str, min: usize, max: usize) -> Result<(), ErrorCliente> {
    validar_sin_control(campo, valor)?;
    let largo = valor.chars().count();
    if largo < min || largo > max {
        return Err(ErrorCliente::Validacion(format!(
            "{campo} debe tener entre {min} y {max} caracteres"
        )));
    }
    Ok(())
}

fn validar_correo(correo: &str) -> Result<(), ErrorCliente> {
    validar_texto("el correo", correo, 3, 120)?;
    if correo.contains(char::is_whitespace) {
        return Err(ErrorCliente::Validacion(
            "el correo no puede contener espacios".into(),
        ));
    }
    let Some((local, dominio)) = correo.split_once('@') else {
        return Err(ErrorCliente::Validacion(
            "ingresa un correo electrónico válido".into(),
        ));
    };
    if local.is_empty()
        || dominio.is_empty()
        || dominio.contains('@')
        || !dominio.contains('.')
        || dominio.starts_with('.')
        || dominio.ends_with('.')
    {
        return Err(ErrorCliente::Validacion(
            "ingresa un correo electrónico válido".into(),
        ));
    }
    Ok(())
}

/// Actualiza los datos personales del cliente validando contra las restricciones del esquema.
pub async fn actualizar_perfil(
    bd: &DatabaseConnection,
    cliente_id: i64,
    entrada: EntradaPerfil,
) -> Result<CuentaCliente, ErrorCliente> {
    let nombre = entrada.nombre.trim().to_string();
    let nombre_corto = entrada.nombre_corto.trim().to_string();
    let correo = entrada.correo.trim().to_string();
    let telefono = entrada
        .telefono
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty());

    validar_texto("el nombre", &nombre, 1, 80)?;
    validar_texto("el nombre corto", &nombre_corto, 1, 40)?;
    validar_correo(&correo)?;
    if let Some(ref tel) = telefono {
        validar_sin_control("el teléfono", tel)?;
        if tel.chars().count() > 20 {
            return Err(ErrorCliente::Validacion(
                "el teléfono no puede superar los 20 caracteres".into(),
            ));
        }
    }

    let res = bd
        .execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            "UPDATE clientes
             SET nombre = $2, nombre_corto = $3, correo = $4, telefono = $5
             WHERE id = $1 AND plantilla_id IS NOT NULL",
            [
                cliente_id.into(),
                nombre.into(),
                nombre_corto.into(),
                correo.into(),
                telefono.into(),
            ],
        ))
        .await?;

    if res.rows_affected() == 0 {
        return Err(ErrorCliente::NoEncontrado);
    }

    selectors::obtener_cuenta(bd, cliente_id).await
}

/// Actualiza los 3 switches de preferencias de avisos del cliente.
pub async fn actualizar_preferencias(
    bd: &DatabaseConnection,
    cliente_id: i64,
    preferencias: PreferenciasAvisos,
) -> Result<PreferenciasAvisos, ErrorCliente> {
    let res = bd
        .execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            "UPDATE clientes
             SET aviso_pedidos = $2, aviso_facturacion = $3, aviso_ofertas = $4
             WHERE id = $1 AND plantilla_id IS NOT NULL",
            [
                cliente_id.into(),
                preferencias.aviso_pedidos.into(),
                preferencias.aviso_facturacion.into(),
                preferencias.aviso_ofertas.into(),
            ],
        ))
        .await?;

    if res.rows_affected() == 0 {
        return Err(ErrorCliente::NoEncontrado);
    }

    Ok(preferencias)
}

/// Agrega una dirección de despacho (máx. 5 por sesión), respetando el índice único de principal.
pub async fn crear_direccion(
    bd: &DatabaseConnection,
    cliente_id: i64,
    entrada: EntradaDireccion,
) -> Result<CuentaCliente, ErrorCliente> {
    let etiqueta = entrada.etiqueta.trim().to_string();
    let calle = entrada.calle.trim().to_string();
    let numero = entrada.numero.trim().to_string();
    let depto = entrada
        .depto
        .map(|d| d.trim().to_string())
        .filter(|d| !d.is_empty());
    let comuna = entrada.comuna.trim().to_string();
    let region = entrada.region.trim().to_string();

    validar_texto("la etiqueta", &etiqueta, 1, 30)?;
    validar_texto("la calle", &calle, 1, 80)?;
    validar_texto("el número", &numero, 1, 10)?;
    if let Some(ref d) = depto {
        validar_sin_control("el depto u oficina", d)?;
        if d.chars().count() > 20 {
            return Err(ErrorCliente::Validacion(
                "el depto u oficina no puede superar los 20 caracteres".into(),
            ));
        }
    }
    validar_texto("la comuna", &comuna, 1, 40)?;
    validar_texto("la región", &region, 1, 40)?;

    let txn = bd.begin().await?;

    let existentes = Conteo::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT count(*)::bigint AS total FROM direcciones WHERE cliente_id = $1",
        [cliente_id.into()],
    ))
    .one(&txn)
    .await?
    .map(|c| c.total)
    .unwrap_or(0);

    if existentes >= MAX_DIRECCIONES {
        return Err(ErrorCliente::Validacion(format!(
            "puedes guardar hasta {MAX_DIRECCIONES} direcciones en la demo"
        )));
    }

    let sera_principal = entrada.principal || existentes == 0;
    if sera_principal {
        txn.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            "UPDATE direcciones SET principal = false WHERE cliente_id = $1 AND principal",
            [cliente_id.into()],
        ))
        .await?;
    }

    txn.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "INSERT INTO direcciones (cliente_id, etiqueta, calle, numero, depto, comuna, region, principal)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        [
            cliente_id.into(),
            etiqueta.into(),
            calle.into(),
            numero.into(),
            depto.into(),
            comuna.into(),
            region.into(),
            sera_principal.into(),
        ],
    ))
    .await?;

    txn.commit().await?;
    selectors::obtener_cuenta(bd, cliente_id).await
}

/// Marca una dirección existente del cliente como principal en una sola transacción.
pub async fn marcar_principal(
    bd: &DatabaseConnection,
    cliente_id: i64,
    direccion_id: i64,
) -> Result<CuentaCliente, ErrorCliente> {
    let txn = bd.begin().await?;

    let existe = FilaDirElim::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT principal FROM direcciones WHERE id = $1 AND cliente_id = $2",
        [direccion_id.into(), cliente_id.into()],
    ))
    .one(&txn)
    .await?;

    if existe.is_none() {
        return Err(ErrorCliente::DireccionNoEncontrada);
    }

    txn.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "UPDATE direcciones SET principal = false WHERE cliente_id = $1 AND principal",
        [cliente_id.into()],
    ))
    .await?;

    txn.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "UPDATE direcciones SET principal = true WHERE id = $1 AND cliente_id = $2",
        [direccion_id.into(), cliente_id.into()],
    ))
    .await?;

    txn.commit().await?;
    selectors::obtener_cuenta(bd, cliente_id).await
}

/// Elimina una dirección del cliente (impide borrar la única; si era principal, promueve otra).
pub async fn eliminar_direccion(
    bd: &DatabaseConnection,
    cliente_id: i64,
    direccion_id: i64,
) -> Result<CuentaCliente, ErrorCliente> {
    let txn = bd.begin().await?;

    let objetivo = FilaDirElim::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT principal FROM direcciones WHERE id = $1 AND cliente_id = $2 FOR UPDATE",
        [direccion_id.into(), cliente_id.into()],
    ))
    .one(&txn)
    .await?
    .ok_or(ErrorCliente::DireccionNoEncontrada)?;

    let total = Conteo::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT count(*)::bigint AS total FROM direcciones WHERE cliente_id = $1",
        [cliente_id.into()],
    ))
    .one(&txn)
    .await?
    .map(|c| c.total)
    .unwrap_or(0);

    if total <= 1 {
        return Err(ErrorCliente::Validacion(
            "debes mantener al menos una dirección de despacho".into(),
        ));
    }

    txn.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "DELETE FROM direcciones WHERE id = $1 AND cliente_id = $2",
        [direccion_id.into(), cliente_id.into()],
    ))
    .await?;

    if objetivo.principal {
        txn.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            "UPDATE direcciones
             SET principal = true
             WHERE id = (SELECT id FROM direcciones WHERE cliente_id = $1 ORDER BY id ASC LIMIT 1)",
            [cliente_id.into()],
        ))
        .await?;
    }

    txn.commit().await?;
    selectors::obtener_cuenta(bd, cliente_id).await
}
