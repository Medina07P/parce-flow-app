//! Volver a borrar a un cliente sobre una copia restaurada. PostgreSQL real.

use infrastructure::postgres::aplicar_borrado;
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use uuid::Uuid;

async fn id(base: &PgPool, sentencia: String) -> Uuid {
    sqlx::query_scalar(AssertSqlSafe(sentencia))
        .fetch_one(base)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_cliente_borrado_sigue_borrado(_: PgPoolOptions, opciones: PgConnectOptions) {
    let dueno = PgPool::connect_with(opciones).await.unwrap();
    let barberia = id(
        &dueno,
        "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
         VALUES ('el-corte', 'El Corte', 'America/Bogota', 'COP', current_date) RETURNING id"
            .into(),
    )
    .await;
    let sede = id(
        &dueno,
        format!("INSERT INTO sede (barberia_id, nombre) VALUES ('{barberia}', 'P') RETURNING id"),
    )
    .await;
    let servicio = id(
        &dueno,
        format!(
            "INSERT INTO servicio (barberia_id, nombre, duracion_min, precio)
             VALUES ('{barberia}', 'Corte', 30, 20000) RETURNING id"
        ),
    )
    .await;
    let barbero = id(
        &dueno,
        format!(
            "INSERT INTO barbero (barberia_id, sede_id, nombre, color)
             VALUES ('{barberia}', '{sede}', 'Santiago', 0) RETURNING id"
        ),
    )
    .await;
    let cliente = id(
        &dueno,
        format!(
            "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
             VALUES ('{barberia}', 'Camila', 'Pérez', '+573000000000') RETURNING id"
        ),
    )
    .await;
    let cita = id(
        &dueno,
        format!(
            "INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo, estado,
                 precio, duracion_min, nombre, apellido, nota, clave, autorizacion_version)
             VALUES ('{barberia}', '{barbero}', '{servicio}', '{cliente}',
                 tstzrange('2020-01-06 10:00-05', '2020-01-06 10:30-05'), 'completada',
                 20000, 30, 'Camila', 'Pérez', 'Sin máquina', gen_random_uuid(), 'v')
             RETURNING id"
        ),
    )
    .await;

    // Con la barbería equivocada no toca nada.
    assert!(
        !aplicar_borrado(&dueno, Uuid::new_v4(), cliente)
            .await
            .unwrap()
    );
    assert!(aplicar_borrado(&dueno, barberia, cliente).await.unwrap());
    assert!(!aplicar_borrado(&dueno, barberia, cliente).await.unwrap());

    let (nombre, nota): (String, String) =
        sqlx::query_as("SELECT nombre || apellido, nota FROM cita WHERE id = $1")
            .bind(cita)
            .fetch_one(&dueno)
            .await
            .unwrap();
    assert_eq!((nombre.as_str(), nota.as_str()), ("Cliente eliminado", ""));
    let fichas: i64 = sqlx::query_scalar("SELECT count(*) FROM cliente")
        .fetch_one(&dueno)
        .await
        .unwrap();
    assert_eq!(fichas, 0);
}
