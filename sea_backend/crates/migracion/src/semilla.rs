//! Carga y reinicio de los datos semilla (`sql/semilla.sql`). Siempre en una transacción: si algo
//! falla, la BD queda como estaba.

use sea_orm_migration::sea_orm::{
    ConnectionTrait, DatabaseConnection, DbErr, Statement, TransactionTrait,
};

const SEMILLA: &str = include_str!("sql/semilla.sql");

/// Todas las tablas con datos. El esquema (`seaql_migrations`) no se toca.
const TABLAS: &str = "sesiones_demo, boletas, pedido_eventos, pedido_items, pedidos, metodos_pago, \
                      suscripciones, direcciones, clientes, plan_beneficios, planes";

/// ¿Ya existen los clientes plantilla de la semilla?
pub async fn hay_plantillas(bd: &DatabaseConnection) -> Result<bool, DbErr> {
    let fila = bd
        .query_one_raw(Statement::from_string(
            bd.get_database_backend(),
            "SELECT EXISTS (SELECT 1 FROM clientes WHERE plantilla_id IS NULL) AS hay",
        ))
        .await?
        .ok_or_else(|| DbErr::Custom("EXISTS no devolvió filas".into()))?;
    fila.try_get("", "hay")
}

/// Carga la semilla. Supone tablas vacías: si no lo están, falla por las claves únicas.
pub async fn sembrar(bd: &DatabaseConnection) -> Result<(), DbErr> {
    let txn = bd.begin().await?;
    txn.execute_unprepared(SEMILLA).await?;
    txn.commit().await
}

/// Borra todos los datos (plantillas, copias de las sesiones y las sesiones mismas) y vuelve a
/// cargar la semilla, en una sola transacción.
pub async fn reiniciar(bd: &DatabaseConnection) -> Result<(), DbErr> {
    let txn = bd.begin().await?;
    txn.execute_unprepared(&format!("TRUNCATE {TABLAS} RESTART IDENTITY CASCADE"))
        .await?;
    txn.execute_unprepared(SEMILLA).await?;
    txn.commit().await
}
