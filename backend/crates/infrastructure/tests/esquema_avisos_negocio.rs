//! Avisos de negocio y embudo (spec 20 §6 y §11): cada quien, solo lo que le toca.

use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};

async fn api(opciones: PgConnectOptions) -> PgPool {
    PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn solo_el_superadmin_llega_a_sus_avisos(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let barberia: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
         VALUES ('el-corte', 'El Corte', 'America/Bogota', 'COP', current_date) RETURNING id",
    )
    .fetch_one(&admin)
    .await
    .unwrap();
    for (correo, jefe) in [("jefe@b.co", true), ("ana@b.co", false)] {
        sqlx::query(
            "WITH u AS (INSERT INTO usuario (correo, es_superadmin) VALUES ($1, $2) RETURNING id)
             INSERT INTO aviso_admin (usuario_id, token) SELECT id, $1 FROM u",
        )
        .bind(correo)
        .bind(jefe)
        .execute(&admin)
        .await
        .unwrap();
    }
    let api = api(opciones).await;
    let destinos: Vec<(String, String)> =
        sqlx::query_as("SELECT token, nombre FROM avisos_de_admin($1)")
            .bind(barberia)
            .fetch_all(&api)
            .await
            .unwrap();
    assert_eq!(destinos, [("jefe@b.co".into(), "El Corte".into())]);

    // Sin contexto no se lee ni la tabla ni el embudo.
    let tabla: i64 = sqlx::query_scalar("SELECT count(*) FROM aviso_admin")
        .fetch_one(&api)
        .await
        .unwrap();
    let embudo: i64 = sqlx::query_scalar("SELECT count(*) FROM embudo()")
        .fetch_one(&api)
        .await
        .unwrap();
    assert_eq!((tabla, embudo), (0, 0));

    let mut tx = api.begin().await.unwrap();
    sqlx::query("SELECT set_config('app.superadmin', 'si', true)")
        .execute(&mut *tx)
        .await
        .unwrap();
    let fila: (bool, bool, bool, bool) =
        sqlx::query_as("SELECT lista, con_reserva, con_pago, pidio FROM embudo()")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
    assert_eq!(fila, (false, false, false, false));
}
