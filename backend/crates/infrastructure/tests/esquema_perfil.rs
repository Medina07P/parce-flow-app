//! El identificador público del barbero y lo que ve el rol público.

use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use uuid::Uuid;

async fn valor<T>(pool: &PgPool, sentencia: String) -> T
where
    T: Send + Unpin + for<'r> sqlx::Decode<'r, sqlx::Postgres> + sqlx::Type<sqlx::Postgres>,
{
    sqlx::query_scalar(AssertSqlSafe(sentencia))
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn barberia(pool: &PgPool, slug: &str) -> (Uuid, Uuid) {
    let barberia: Uuid = valor(
        pool,
        format!(
            "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
             VALUES ('{slug}', '{slug}', 'America/Bogota', 'COP', current_date) RETURNING id"
        ),
    )
    .await;
    let sede = valor(
        pool,
        format!("INSERT INTO sede (barberia_id, nombre) VALUES ('{barberia}', 'P') RETURNING id"),
    )
    .await;
    (barberia, sede)
}

async fn barbero(pool: &PgPool, (barberia, sede): (Uuid, Uuid), nombre: &str) -> String {
    valor(
        pool,
        format!(
            "INSERT INTO barbero (barberia_id, sede_id, nombre, color)
             VALUES ('{barberia}', '{sede}', '{nombre}', 0) RETURNING identificador"
        ),
    )
    .await
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_identificador_sale_del_nombre(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let dueno = PgPool::connect_with(opciones).await.unwrap();
    let a = barberia(&dueno, "a").await;
    let b = barberia(&dueno, "b").await;
    assert_eq!(barbero(&dueno, a, "Ángel Peña").await, "angel-pena");
    assert_eq!(barbero(&dueno, a, "Juan").await, "juan");
    assert_eq!(barbero(&dueno, a, "Juan").await, "juan-2");
    assert_eq!(barbero(&dueno, a, "JUAN!").await, "juan-3");
    assert_eq!(barbero(&dueno, b, "Juan").await, "juan");
    assert_eq!(barbero(&dueno, a, "***").await, "barbero");

    sqlx::query("UPDATE barbero SET nombre = 'Pedro' WHERE identificador = 'angel-pena'")
        .execute(&dueno)
        .await
        .unwrap();
    let queda: String = valor(
        &dueno,
        "SELECT identificador FROM barbero WHERE nombre = 'Pedro'".into(),
    )
    .await;
    assert_eq!(queda, "angel-pena");
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_publico_lee_el_perfil(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let mut publico = PgConnection::connect_with(
        &opciones
            .username("parce_publico")
            .password("parce_publico_local"),
    )
    .await
    .unwrap();
    let mut tx = publico.begin().await.unwrap();
    sqlx::query(
        "SELECT identificador, especialidades, instagram, tiktok, youtube, facebook FROM barbero",
    )
    .fetch_all(&mut *tx)
    .await
    .unwrap();
}
