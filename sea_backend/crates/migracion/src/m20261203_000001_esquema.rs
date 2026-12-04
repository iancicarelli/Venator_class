//! Esquema inicial: planes, clientes, direcciones, suscripciones, métodos de pago, pedidos,
//! boletas y sesiones de la demo.

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/esquema.sql"))
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "DROP TABLE IF EXISTS sesiones_demo, boletas, pedido_eventos, pedido_items, pedidos, \
                 metodos_pago, suscripciones, direcciones, clientes, plan_beneficios, planes",
            )
            .await?;
        Ok(())
    }
}
