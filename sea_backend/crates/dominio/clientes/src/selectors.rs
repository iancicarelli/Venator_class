//! Lecturas del dominio `clientes`.

use sea_orm::{DatabaseBackend, DatabaseConnection, FromQueryResult, Statement};

use crate::{
    error::ErrorCliente,
    tipos::{CuentaCliente, Direccion, PerfilCliente, PreferenciasAvisos},
};

#[derive(FromQueryResult)]
struct FilaCliente {
    nombre: String,
    nombre_corto: String,
    correo: String,
    telefono: Option<String>,
    aviso_pedidos: bool,
    aviso_facturacion: bool,
    aviso_ofertas: bool,
}

#[derive(FromQueryResult)]
struct FilaDireccion {
    id: i64,
    etiqueta: String,
    calle: String,
    numero: String,
    depto: Option<String>,
    comuna: String,
    region: String,
    principal: bool,
}

/// Obtiene la ficha completa de la cuenta del cliente (perfil, preferencias y direcciones).
pub async fn obtener_cuenta(
    bd: &DatabaseConnection,
    cliente_id: i64,
) -> Result<CuentaCliente, ErrorCliente> {
    let cliente = FilaCliente::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT nombre, nombre_corto, correo, telefono,
                aviso_pedidos, aviso_facturacion, aviso_ofertas
         FROM clientes
         WHERE id = $1",
        [cliente_id.into()],
    ))
    .one(bd)
    .await?
    .ok_or(ErrorCliente::NoEncontrado)?;

    let filas_dir = FilaDireccion::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "SELECT id, etiqueta, calle, numero, depto, comuna, region, principal
         FROM direcciones
         WHERE cliente_id = $1
         ORDER BY principal DESC, id ASC",
        [cliente_id.into()],
    ))
    .all(bd)
    .await?;

    let direcciones = filas_dir
        .into_iter()
        .map(|d| Direccion {
            id: d.id,
            etiqueta: d.etiqueta,
            calle: d.calle,
            numero: d.numero,
            depto: d.depto,
            comuna: d.comuna,
            region: d.region,
            principal: d.principal,
        })
        .collect();

    Ok(CuentaCliente {
        perfil: PerfilCliente {
            nombre: cliente.nombre,
            nombre_corto: cliente.nombre_corto,
            correo: cliente.correo,
            telefono: cliente.telefono,
        },
        preferencias: PreferenciasAvisos {
            aviso_pedidos: cliente.aviso_pedidos,
            aviso_facturacion: cliente.aviso_facturacion,
            aviso_ofertas: cliente.aviso_ofertas,
        },
        direcciones,
    })
}
