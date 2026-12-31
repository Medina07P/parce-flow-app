//! La tabla de calificaciones: quién la escribe, la ve y la oculta.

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
    let usuario: Uuid = valor(
        pool,
        format!(
            "INSERT INTO usuario (correo, firebase_uid, nombre)
             VALUES ('{slug}@b.co', '{slug}', '') RETURNING id"
        ),
    )
    .await;
    let _: Uuid = valor(
        pool,
        format!(
            "INSERT INTO membresia (barberia_id, correo, rol, usuario_id)
             VALUES ('{barberia}', '{slug}@b.co', 'barbero', '{usuario}') RETURNING id"
        ),
    )
    .await;
    Local { barberia, usuario }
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

/// Un barbero con una cita en ese estado; devuelve (barbero, cita).
async fn atencion(pool: &PgPool, l: &Local, estado: &str, dia: u8) -> (Uuid, Uuid) {
    let b = l.barberia;
    let barbero: Uuid = valor(
        pool,
        format!(
            "WITH s AS (INSERT INTO sede (barberia_id, nombre) VALUES ('{b}', 'S{dia}') RETURNING id)
             INSERT INTO barbero (barberia_id, sede_id, membresia_id, nombre, color, identificador)
             SELECT '{b}', s.id, (SELECT id FROM membresia WHERE usuario_id = '{u}'
                 AND NOT EXISTS (SELECT 1 FROM barbero x WHERE x.membresia_id = membresia.id)),
               'Julián', 0, 'julian-{dia}' FROM s RETURNING id",
            u = l.usuario
        ),
    )
    .await;
    let cita: Uuid = valor(
        pool,
        format!(
            "WITH s AS (INSERT INTO servicio (barberia_id, nombre, duracion_min, precio)
                 VALUES ('{b}', 'Corte {dia}', 30, 1000) RETURNING id),
             c AS (INSERT INTO cliente (barberia_id, nombre, apellido, celular)
                 VALUES ('{b}', 'Mateo', 'Gómez', '+5730000000{dia:02}') RETURNING id)
             INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo, estado,
                               precio, duracion_min, nombre, apellido, clave, autorizada_en, autorizacion_version)
             SELECT '{b}', '{barbero}', s.id, c.id,
               tstzrange('2026-12-{dia:02} 10:00Z', '2026-12-{dia:02} 10:30Z'), '{estado}',
               1000, 30, 'Mateo', 'Gómez', gen_random_uuid(), now(), '1' FROM s, c RETURNING id"
        ),
    )
    .await;
    (barbero, cita)
}

async fn calificar(
    tx: &mut Transaction<'_, Postgres>,
    l: &Local,
    barbero: Uuid,
    cita: Uuid,
    como_cita: Uuid,
) -> Result<u64, sqlx::Error> {
    sqlx::query("SELECT set_config('app.cita', $1, true)")
        .bind(como_cita.to_string())
        .execute(&mut **tx)
        .await?;
    sqlx::query(
        "INSERT INTO calificacion (cita_id, barberia_id, barbero_id, estrellas, nombre, comentario)
         VALUES ($1, $2, $3, 4, 'Mateo', 'Bien')",
    )
    .bind(cita)
    .bind(l.barberia)
    .bind(barbero)
    .execute(&mut **tx)
    .await
    .map(|r| r.rows_affected())
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_publico_solo_califica_su_cita_atendida(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let (barbero, atendida) = atencion(&admin, &a, "completada", 1).await;
    let (otro, pendiente) = atencion(&admin, &a, "confirmada", 2).await;
    let mut publico = como(&opciones, "parce_publico").await;

    for (quien, cita, codigo) in [
        (otro, pendiente, pendiente),
        (barbero, atendida, pendiente),
        (otro, atendida, atendida),
    ] {
        let mut tx = contexto(&mut publico, &a, false).await;
        assert!(calificar(&mut tx, &a, quien, cita, codigo).await.is_err());
    }
    let mut tx = contexto(&mut publico, &a, false).await;
    assert_eq!(
        calificar(&mut tx, &a, barbero, atendida, atendida)
            .await
            .unwrap(),
        1
    );
    assert!(
        sqlx::query("UPDATE calificacion SET estrellas = 5")
            .execute(&mut *tx)
            .await
            .is_err()
    );
}

async fn contar(tx: &mut Transaction<'_, Postgres>, sentencia: &'static str) -> u64 {
    sqlx::query(sentencia)
        .execute(&mut **tx)
        .await
        .unwrap()
        .rows_affected()
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_barbero_ve_las_suyas_y_solo_el_dueno_oculta(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let b = local(&admin, "b").await;
    // La primera es del barbero con acceso; la segunda, de otro.
    for dia in [1, 2] {
        let (barbero, cita) = atencion(&admin, &a, "completada", dia).await;
        sqlx::query(
            "INSERT INTO calificacion (cita_id, barberia_id, barbero_id, estrellas, nombre)
             VALUES ($1, $2, $3, 5, 'Mateo')",
        )
        .bind(cita)
        .bind(a.barberia)
        .bind(barbero)
        .execute(&admin)
        .await
        .unwrap();
    }
    let ocultar = "UPDATE calificacion SET oculta_en = now()";
    let mut api = como(&opciones, "parce_app").await;

    let mut tx = contexto(&mut api, &a, false).await;
    assert_eq!(contar(&mut tx, "SELECT 1 FROM calificacion").await, 1);
    assert_eq!(contar(&mut tx, ocultar).await, 0);
    drop(tx);

    let mut tx = contexto(&mut api, &b, true).await;
    assert_eq!(contar(&mut tx, "SELECT 1 FROM calificacion").await, 0);
    assert_eq!(contar(&mut tx, ocultar).await, 0);
    drop(tx);

    let mut tx = contexto(&mut api, &a, true).await;
    assert_eq!(contar(&mut tx, "SELECT 1 FROM calificacion").await, 2);
    assert_eq!(contar(&mut tx, ocultar).await, 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn anonimizar_deja_las_estrellas(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones).await.unwrap();
    let a = local(&admin, "a").await;
    let (barbero, cita) = atencion(&admin, &a, "completada", 1).await;
    sqlx::query(
        "INSERT INTO calificacion (cita_id, barberia_id, barbero_id, estrellas, nombre, comentario)
         VALUES ($1, $2, $3, 3, 'Mateo', 'Bien')",
    )
    .bind(cita)
    .bind(a.barberia)
    .bind(barbero)
    .execute(&admin)
    .await
    .unwrap();
    sqlx::query("UPDATE cita SET anonimizada_en = now() WHERE id = $1")
        .bind(cita)
        .execute(&admin)
        .await
        .unwrap();
    let fila: (i16, String, String) =
        sqlx::query_as("SELECT estrellas, nombre, comentario FROM calificacion")
            .fetch_one(&admin)
            .await
            .unwrap();
    assert_eq!(fila, (3, String::new(), String::new()));
}
