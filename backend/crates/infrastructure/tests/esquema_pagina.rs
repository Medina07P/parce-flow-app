//! Las columnas de la página de la barbería y quién puede tocarlas.

use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection, PgConnection, Postgres, Transaction};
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

struct Local {
    barberia: Uuid,
    /// El usuario del barbero con acceso.
    usuario: Uuid,
    suyo: Uuid,
    companero: Uuid,
}

async fn local(pool: &PgPool, slug: &str) -> Local {
    let barberia: Uuid = valor(
        pool,
        format!(
            "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
             VALUES ('{slug}', '{slug}', 'America/Bogota', 'COP', current_date) RETURNING id"
        ),
    )
    .await;
    let sede: Uuid = valor(
        pool,
        format!("INSERT INTO sede (barberia_id, nombre) VALUES ('{barberia}', 'P') RETURNING id"),
    )
    .await;
    let usuario: Uuid = valor(
        pool,
        format!(
            "INSERT INTO usuario (correo, firebase_uid, nombre)
             VALUES ('{slug}@b.co', '{slug}', '') RETURNING id"
        ),
    )
    .await;
    let membresia: Uuid = valor(
        pool,
        format!(
            "INSERT INTO membresia (barberia_id, correo, rol, usuario_id)
             VALUES ('{barberia}', '{slug}@b.co', 'barbero', '{usuario}') RETURNING id"
        ),
    )
    .await;
    let suyo = valor(
        pool,
        format!(
            "INSERT INTO barbero (barberia_id, sede_id, membresia_id, nombre, color)
             VALUES ('{barberia}', '{sede}', '{membresia}', 'Santi', 0) RETURNING id"
        ),
    )
    .await;
    let companero = valor(
        pool,
        format!(
            "INSERT INTO barbero (barberia_id, sede_id, nombre, color)
             VALUES ('{barberia}', '{sede}', 'Mateo', 1) RETURNING id"
        ),
    )
    .await;
    Local {
        barberia,
        usuario,
        suyo,
        companero,
    }
}

async fn como(opciones: &PgConnectOptions, rol: &str) -> PgConnection {
    PgConnection::connect_with(
        &opciones
            .clone()
            .username(rol)
            .password(&format!("{rol}_local")),
    )
    .await
    .unwrap()
}

async fn contexto<'c>(
    conexion: &'c mut PgConnection,
    l: &Local,
    dueno: bool,
) -> Transaction<'c, Postgres> {
    let mut tx = conexion.begin().await.unwrap();
    for (nombre, valor) in [
        ("app.barberia_id", l.barberia.to_string()),
        ("app.usuario_id", l.usuario.to_string()),
        ("app.dueno", if dueno { "si" } else { "" }.to_owned()),
    ] {
        sqlx::query("SELECT set_config($1, $2, true)")
            .bind(nombre)
            .bind(valor)
            .execute(&mut *tx)
            .await
            .unwrap();
    }
    tx
}

async fn cambiar(tx: &mut Transaction<'_, Postgres>, barberia: Uuid) -> u64 {
    sqlx::query("UPDATE barberia SET descripcion = 'Hola', paleta = 'mora' WHERE id = $1")
        .bind(barberia)
        .execute(&mut **tx)
        .await
        .unwrap()
        .rows_affected()
}

#[sqlx::test(migrations = "../../migrations")]
async fn solo_el_dueno_de_la_barberia_la_cambia(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let b = local(&admin, "b").await;
    let mut api = como(&opciones, "parce_app").await;

    let mut tx = contexto(&mut api, &a, false).await;
    assert_eq!(cambiar(&mut tx, a.barberia).await, 0);
    drop(tx);

    let mut tx = contexto(&mut api, &a, true).await;
    assert_eq!(cambiar(&mut tx, b.barberia).await, 0);
    assert_eq!(cambiar(&mut tx, a.barberia).await, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_publico_la_lee_y_no_la_escribe(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let mut publico = como(&opciones, "parce_publico").await;

    let mut tx = contexto(&mut publico, &a, false).await;
    let paleta: String = sqlx::query_scalar(
        "SELECT paleta FROM (SELECT logo, portada, descripcion, direccion, mapa, instagram,
                                    tiktok, youtube, facebook, paleta
                             FROM barberia) AS pagina",
    )
    .fetch_one(&mut *tx)
    .await
    .unwrap();
    assert_eq!(paleta, "chiva");
    assert!(
        sqlx::query("UPDATE barberia SET descripcion = 'x'")
            .execute(&mut *tx)
            .await
            .is_err()
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn la_base_rechaza_lo_que_no_cabe(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones).await.unwrap();
    let a = local(&admin, "a").await;
    for cambio in [
        "paleta = 'neon'".to_owned(),
        format!("descripcion = '{}'", "a".repeat(201)),
        format!("direccion = '{}'", "a".repeat(121)),
        format!("mapa = '{}'", "a".repeat(301)),
    ] {
        let sentencia = format!("UPDATE barberia SET {cambio} WHERE id = '{}'", a.barberia);
        let hecho = sqlx::query(AssertSqlSafe(sentencia)).execute(&admin).await;
        assert!(hecho.is_err(), "{cambio}");
    }
}
