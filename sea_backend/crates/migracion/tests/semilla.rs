//! Prueba de integración contra PostgreSQL real. Crea una BD desechable en el mismo servidor de
//! `DATABASE_URL` (la de `docker-compose.dev.yml` en local), la prueba y la borra.
//! Sin `DATABASE_URL` la prueba se salta avisando.

use migracion::{Migrator, MigratorTrait};
use sea_orm_migration::sea_orm::{ConnectionTrait, Database, DatabaseConnection, DbErr, Statement};

async fn contar(bd: &DatabaseConnection, sql: &str) -> i64 {
    bd.query_one_raw(Statement::from_string(bd.get_database_backend(), sql))
        .await
        .unwrap()
        .unwrap()
        .try_get_by_index(0)
        .unwrap()
}

/// Conteos que definen "la semilla está cargada tal cual".
async fn huella(bd: &DatabaseConnection) -> Vec<i64> {
    let mut v = Vec::new();
    for tabla in [
        "planes",
        "plan_beneficios",
        "clientes",
        "direcciones",
        "suscripciones",
        "metodos_pago",
        "pedidos",
        "pedido_items",
        "pedido_eventos",
        "boletas",
        "sesiones_demo",
    ] {
        v.push(contar(bd, &format!("SELECT count(*) FROM {tabla}")).await);
    }
    v
}

#[tokio::test]
async fn migrar_sembrar_y_reiniciar() -> Result<(), DbErr> {
    let _ = dotenvy::from_filename("../../.env");
    let Ok(url) = std::env::var("DATABASE_URL") else {
        eprintln!("DATABASE_URL no definida: se salta la prueba de integración");
        return Ok(());
    };

    // BD desechable junto a la de desarrollo.
    let (base, _) = url.rsplit_once('/').expect("DATABASE_URL sin nombre de BD");
    let nombre = format!("venator_prueba_{}", std::process::id());
    let admin = Database::connect(&url).await?;
    admin
        .execute_unprepared(&format!("DROP DATABASE IF EXISTS {nombre}"))
        .await?;
    admin
        .execute_unprepared(&format!("CREATE DATABASE {nombre}"))
        .await?;
    let bd = Database::connect(format!("{base}/{nombre}")).await?;

    let resultado = async {
        // 1. Migrar + sembrar, y repetir: la segunda vez no debe cambiar nada.
        migracion::preparar(&bd).await?;
        let primera = huella(&bd).await;
        migracion::preparar(&bd).await?;
        assert_eq!(huella(&bd).await, primera, "preparar() no es idempotente");

        assert_eq!(primera[0], 3, "planes");
        assert_eq!(primera[2], 3, "clientes plantilla");
        assert_eq!(
            contar(&bd, "SELECT count(*) FROM clientes WHERE plantilla_id IS NOT NULL").await,
            0,
            "la semilla no debe traer copias"
        );

        // 2. Coherencia: cada plantilla tiene suscripción, dirección principal y método principal;
        //    los totales cuadran; Martina tiene un pedido en camino y un cobro pendiente a futuro.
        assert_eq!(
            contar(&bd, "SELECT count(*) FROM clientes c WHERE NOT EXISTS
                         (SELECT 1 FROM suscripciones s WHERE s.cliente_id = c.id)").await,
            0
        );
        assert_eq!(
            contar(&bd, "SELECT count(*) FROM clientes c WHERE NOT EXISTS
                         (SELECT 1 FROM direcciones d WHERE d.cliente_id = c.id AND d.principal)").await,
            0
        );
        assert_eq!(
            contar(&bd, "SELECT count(*) FROM pedidos p WHERE p.subtotal <>
                         (SELECT sum(cantidad * precio_unitario) FROM pedido_items i WHERE i.pedido_id = p.id)").await,
            0,
            "subtotal distinto de la suma de los ítems"
        );
        assert_eq!(
            contar(&bd, "SELECT count(*) FROM boletas b JOIN pedidos p ON p.id = b.pedido_id
                         WHERE b.monto <> p.total").await,
            0,
            "boleta con monto distinto al total del pedido"
        );
        assert_eq!(
            contar(&bd, "SELECT count(*) FROM pedidos p JOIN clientes c ON c.id = p.cliente_id
                         WHERE c.nombre = 'Martina Fuentes' AND p.estado = 'en_camino'
                           AND p.entrega_estimada > current_date").await,
            1
        );
        assert_eq!(
            contar(&bd, "SELECT count(*) FROM boletas WHERE estado = 'pendiente'
                         AND fecha > current_date").await,
            2,
            "Martina (Premium) y Tomás (Ultra) tienen un cobro pendiente a futuro"
        );

        // 3. Simular una copia de sesión ensuciando datos, y reiniciar: todo vuelve a la semilla.
        bd.execute_unprepared(
            "INSERT INTO clientes (plantilla_id, nombre, nombre_corto, correo)
             SELECT id, 'Copia', 'Copia', 'copia@example.com' FROM clientes LIMIT 1;
             INSERT INTO sesiones_demo (id, cliente_id, expira_en)
             SELECT 'x', id, now() FROM clientes WHERE plantilla_id IS NOT NULL;
             UPDATE clientes SET nombre = 'Vandalizado' WHERE plantilla_id IS NULL;",
        )
        .await?;
        migracion::reiniciar(&bd).await?;
        assert_eq!(huella(&bd).await, primera, "reiniciar() no vuelve a la semilla");
        assert_eq!(
            contar(&bd, "SELECT count(*) FROM clientes WHERE nombre = 'Vandalizado'").await,
            0
        );

        // 4. Las migraciones se pueden bajar y volver a subir.
        Migrator::down(&bd, None).await?;
        migracion::preparar(&bd).await?;
        assert_eq!(huella(&bd).await, primera);
        Ok::<(), DbErr>(())
    }
    .await;

    bd.close().await?;
    admin
        .execute_unprepared(&format!("DROP DATABASE IF EXISTS {nombre} WITH (FORCE)"))
        .await?;
    resultado
}
