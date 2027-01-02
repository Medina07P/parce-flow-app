//! Las tablas del portafolio y quién puede tocarlas.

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

fn alta(barberia: Uuid, barbero: Uuid) -> AssertSqlSafe<String> {
    AssertSqlSafe(format!(
        "INSERT INTO publicacion (barberia_id, barbero_id, tipo, portada)
         VALUES ('{barberia}', '{barbero}', 'foto', 'a.jpg')"
    ))
}

async fn cuantas(tx: &mut Transaction<'_, Postgres>) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM publicacion")
        .fetch_one(&mut **tx)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn cada_quien_toca_lo_suyo(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let b = local(&admin, "b").await;
    for (l, barbero) in [(&a, a.companero), (&b, b.suyo)] {
        sqlx::query(alta(l.barberia, barbero))
            .execute(&admin)
            .await
            .unwrap();
    }
    let mut api = como(&opciones, "parce_app").await;

    // El barbero sube y borra en su ficha, y no ve las ajenas.
    let mut tx = contexto(&mut api, &a, false).await;
    assert_eq!(cuantas(&mut tx).await, 0);
    sqlx::query(alta(a.barberia, a.suyo))
        .execute(&mut *tx)
        .await
        .unwrap();
    assert_eq!(cuantas(&mut tx).await, 1);
    let borradas = sqlx::query("DELETE FROM publicacion")
        .execute(&mut *tx)
        .await
        .unwrap();
    assert_eq!(borradas.rows_affected(), 1);
    assert!(
        sqlx::query(alta(a.barberia, a.companero))
            .execute(&mut *tx)
            .await
            .is_err()
    );
    drop(tx);

    // El dueño ve todo lo de su barbería, y nada de otra.
    let mut tx = contexto(&mut api, &a, true).await;
    assert_eq!(cuantas(&mut tx).await, 1);
    assert!(
        sqlx::query(alta(b.barberia, b.suyo))
            .execute(&mut *tx)
            .await
            .is_err()
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_publico_solo_mira(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let b = local(&admin, "b").await;
    for l in [&a, &b] {
        sqlx::query(alta(l.barberia, l.suyo))
            .execute(&admin)
            .await
            .unwrap();
    }
    let mut publico = como(&opciones, "parce_publico").await;
    let mut tx = contexto(&mut publico, &a, false).await;
    sqlx::query(
        "SELECT id, barberia_id, barbero_id, tipo, red, enlace, portada, texto, creado_en
         FROM publicacion",
    )
    .fetch_all(&mut *tx)
    .await
    .unwrap();
    assert_eq!(cuantas(&mut tx).await, 1);
    drop(tx);
    for sentencia in [
        "DELETE FROM publicacion",
        "SELECT usuario_id FROM permiso_imagen",
    ] {
        let mut tx = contexto(&mut publico, &a, false).await;
        assert!(
            sqlx::query(sentencia).execute(&mut *tx).await.is_err(),
            "{sentencia}"
        );
    }
    let mut tx = contexto(&mut publico, &a, false).await;
    assert!(
        sqlx::query(alta(a.barberia, a.suyo))
            .execute(&mut *tx)
            .await
            .is_err()
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn un_video_lleva_red_y_enlace(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones).await.unwrap();
    let a = local(&admin, "a").await;
    for (tipo, red, enlace, vale) in [
        ("foto", "NULL", "NULL", true),
        ("video", "'tiktok'", "'https://tiktok.com/v'", true),
        ("video", "'facebook'", "'https://fb.watch/a'", true),
        (
            "video",
            "'drive'",
            "'https://drive.google.com/file/d/a'",
            true,
        ),
        ("video", "'web'", "'https://pexels.com/v'", true),
        ("foto", "NULL", "'https://tiktok.com/v'", false),
        ("video", "'tiktok'", "NULL", false),
        ("video", "NULL", "'https://tiktok.com/v'", false),
        ("video", "'vimeo'", "'https://vimeo.com/v'", false),
    ] {
        let sentencia = format!(
            "INSERT INTO publicacion (barberia_id, barbero_id, tipo, red, enlace, portada)
             VALUES ('{}', '{}', '{tipo}', {red}, {enlace}, 'a.jpg')",
            a.barberia, a.suyo
        );
        let hecho = sqlx::query(AssertSqlSafe(sentencia.clone()))
            .execute(&admin)
            .await;
        assert_eq!(hecho.is_ok(), vale, "{sentencia}");
    }
}
