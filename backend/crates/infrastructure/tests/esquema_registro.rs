//! Registro propio (spec 20): solo a nombre del correo del contexto y una vez.

use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{Connection, PgConnection};

const REGISTRAR: &str = "SELECT resultado FROM registrar_barberia(
    'uid', 'Ana', $1, 'El Corte', $2, $3, '2026-12-31.2', current_date + 6)";

async fn registrar(api: &mut PgConnection, correo: &str, slug: &str, celular: &str) -> String {
    let mut tx = api.begin().await.unwrap();
    sqlx::query("SELECT set_config('app.correo', $1, true)")
        .bind(correo)
        .execute(&mut *tx)
        .await
        .unwrap();
    let resultado: String = sqlx::query_scalar(REGISTRAR)
        .bind(slug)
        .bind(celular)
        .bind(Some("Ana"))
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    if resultado == "creada" {
        tx.commit().await.unwrap();
    }
    resultado
}

async fn api(opciones: PgConnectOptions) -> PgConnection {
    PgConnection::connect_with(&opciones.username("parce_app").password("parce_app_local"))
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn crea_una_sola_vez_por_correo_celular_y_enlace(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let mut api = api(opciones).await;

    for (correo, slug, celular, esperado) in [
        ("a@b.co", "el-corte", "3001112233", "creada"),
        ("a@b.co", "otro", "3001112244", "prueba_usada"),
        ("c@b.co", "otro", "3001112233", "prueba_usada"),
        ("c@b.co", "el-corte", "3001112244", "enlace_ocupado"),
    ] {
        assert_eq!(
            registrar(&mut api, correo, slug, celular).await,
            esperado,
            "{correo} {slug} {celular}"
        );
    }

    let (en_prueba, duenos, barberos, aceptadas): (bool, i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT en_prueba FROM barberia),
                (SELECT count(*) FROM membresia WHERE rol = 'dueno' AND usuario_id IS NOT NULL),
                (SELECT count(*) FROM barbero WHERE membresia_id IS NOT NULL),
                (SELECT count(*) FROM aceptacion)",
    )
    .fetch_one(&admin)
    .await
    .unwrap();
    assert_eq!((en_prueba, duenos, barberos, aceptadas), (true, 1, 1, 1));
}

#[sqlx::test(migrations = "../../migrations")]
async fn sin_correo_no_crea_y_premium_es_solo_del_dueno(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let mut api = api(opciones).await;
    let sin = sqlx::query(REGISTRAR)
        .bind("el-corte")
        .bind("3001112233")
        .bind(None::<&str>)
        .fetch_all(&mut api)
        .await;
    assert!(sin.is_err());

    registrar(&mut api, "a@b.co", "el-corte", "3001112233").await;
    let (barberia, usuario): (uuid::Uuid, uuid::Uuid) =
        sqlx::query_as("SELECT barberia_id, usuario_id FROM membresia")
            .fetch_one(&admin)
            .await
            .unwrap();
    for (quien, esperado) in [
        (uuid::Uuid::nil(), false),
        (usuario, true),
        (usuario, false),
    ] {
        let mut tx = api.begin().await.unwrap();
        sqlx::query("SELECT set_config('app.usuario_id', $1, true)")
            .bind(quien.to_string())
            .execute(&mut *tx)
            .await
            .unwrap();
        let pedido: bool = sqlx::query_scalar("SELECT pedir_premium($1)")
            .bind(barberia)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        assert_eq!(pedido, esperado);
        tx.commit().await.unwrap();
    }
}
