//! Las suscripciones a avisos: quién las escribe, las ve y las borra.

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

async fn como_cita(tx: &mut Transaction<'_, Postgres>, cita: Uuid) {
    sqlx::query("SELECT set_config('app.cita', $1, true)")
        .bind(cita.to_string())
        .execute(&mut **tx)
        .await
        .unwrap();
}

async fn suscribir(
    tx: &mut Transaction<'_, Postgres>,
    barberia: Uuid,
    cita: Uuid,
) -> Result<u64, sqlx::Error> {
    sqlx::query("INSERT INTO suscripcion_aviso (barberia_id, cita_id, token) VALUES ($1, $2, 't')")
        .bind(barberia)
        .bind(cita)
        .execute(&mut **tx)
        .await
        .map(|r| r.rows_affected())
}

async fn sembrar(pool: &PgPool, barberia: Uuid, cita: Uuid) {
    sqlx::query("INSERT INTO suscripcion_aviso (barberia_id, cita_id, token) VALUES ($1, $2, 't')")
        .bind(barberia)
        .bind(cita)
        .execute(pool)
        .await
        .unwrap();
}

async fn cuantas(pool: &PgPool) -> i64 {
    valor(pool, "SELECT count(*) FROM suscripcion_aviso".into()).await
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_publico_solo_toca_las_de_su_cita(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let b = local(&admin, "b").await;
    let (_, mia) = atencion(&admin, &a, "confirmada", 1).await;
    let (_, otra) = atencion(&admin, &a, "confirmada", 2).await;
    let (_, ajena) = atencion(&admin, &b, "confirmada", 3).await;
    sembrar(&admin, a.barberia, otra).await;
    let mut publico = como(&opciones, "parce_publico").await;

    for (cita, codigo) in [(otra, mia), (ajena, ajena)] {
        let mut tx = contexto(&mut publico, &a, false).await;
        como_cita(&mut tx, codigo).await;
        assert!(suscribir(&mut tx, a.barberia, cita).await.is_err());
    }
    let mut tx = contexto(&mut publico, &a, false).await;
    como_cita(&mut tx, mia).await;
    assert_eq!(suscribir(&mut tx, a.barberia, mia).await.unwrap(), 1);
    let visibles = sqlx::query("SELECT 1 FROM suscripcion_aviso")
        .execute(&mut *tx)
        .await
        .unwrap()
        .rows_affected();
    assert_eq!(visibles, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn limpiar_borra_las_pasadas_de_su_barberia(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let b = local(&admin, "b").await;
    let (_, pasada) = atencion(&admin, &a, "confirmada", 1).await;
    let (_, futura) = atencion(&admin, &a, "confirmada", 2).await;
    let (_, ajena) = atencion(&admin, &b, "confirmada", 3).await;
    sqlx::query(
        "UPDATE cita SET periodo = tstzrange(now() + interval '1 day', now() + interval '25 hours')
         WHERE id = $1",
    )
    .bind(futura)
    .execute(&admin)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE cita SET periodo = tstzrange(now() - interval '2 hours', now() - interval '1 hour')
         WHERE id <> $1",
    )
    .bind(futura)
    .execute(&admin)
    .await
    .unwrap();
    for (barberia, cita) in [
        (a.barberia, pasada),
        (a.barberia, futura),
        (b.barberia, ajena),
    ] {
        sembrar(&admin, barberia, cita).await;
    }
    let mut publico = como(&opciones, "parce_publico").await;
    let mut tx = contexto(&mut publico, &a, false).await;
    sqlx::query("SELECT limpiar_avisos_pasados()")
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(cuantas(&admin).await, 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn anonimizar_las_borra(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones).await.unwrap();
    let a = local(&admin, "a").await;
    let (_, cita) = atencion(&admin, &a, "completada", 1).await;
    sembrar(&admin, a.barberia, cita).await;
    sqlx::query("UPDATE cita SET anonimizada_en = now() WHERE id = $1")
        .bind(cita)
        .execute(&admin)
        .await
        .unwrap();
    assert_eq!(cuantas(&admin).await, 0);
}

/// Da de alta al usuario de `l` (o a otro) como miembro con ese rol.
async fn miembro(pool: &PgPool, barberia: Uuid, correo: &str, rol: &str) -> Uuid {
    valor(
        pool,
        format!(
            "WITH u AS (INSERT INTO usuario (correo, firebase_uid, nombre)
                 VALUES ('{correo}', '{correo}', '') RETURNING id)
             INSERT INTO membresia (barberia_id, correo, rol, usuario_id)
             SELECT '{barberia}', '{correo}', '{rol}', id FROM u RETURNING usuario_id"
        ),
    )
    .await
}

async fn del_equipo(pool: &PgPool, barberia: Uuid, usuario: Uuid, token: &str) {
    sqlx::query(
        "INSERT INTO suscripcion_aviso (barberia_id, usuario_id, token) VALUES ($1, $2, $3)",
    )
    .bind(barberia)
    .bind(usuario)
    .bind(token)
    .execute(pool)
    .await
    .unwrap();
}

async fn destinos(
    conexion: &mut PgConnection,
    l: &Local,
    cita: Uuid,
    excepto: Option<Uuid>,
) -> Vec<String> {
    let mut tx = contexto(conexion, l, false).await;
    como_cita(&mut tx, cita).await;
    sqlx::query_scalar("SELECT token FROM avisos_de_equipo($1) ORDER BY token")
        .bind(excepto)
        .fetch_all(&mut *tx)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn cada_miembro_solo_toca_las_suyas(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let b = local(&admin, "b").await;
    let dueno = miembro(&admin, a.barberia, "dueno@a.co", "dueno").await;
    del_equipo(&admin, a.barberia, dueno, "del-dueno").await;
    del_equipo(&admin, b.barberia, b.usuario, "de-b").await;
    let mut app = como(&opciones, "parce_app").await;

    let poner =
        "INSERT INTO suscripcion_aviso (barberia_id, usuario_id, token) VALUES ($1, $2, 'mio')";
    for (barberia, usuario) in [(a.barberia, dueno), (b.barberia, a.usuario)] {
        let mut tx = contexto(&mut app, &a, false).await;
        let puesta = sqlx::query(poner)
            .bind(barberia)
            .bind(usuario)
            .execute(&mut *tx)
            .await;
        assert!(puesta.is_err());
    }
    let mut tx = contexto(&mut app, &a, false).await;
    sqlx::query(poner)
        .bind(a.barberia)
        .bind(a.usuario)
        .execute(&mut *tx)
        .await
        .unwrap();
    let borradas = sqlx::query("DELETE FROM suscripcion_aviso")
        .execute(&mut *tx)
        .await
        .unwrap()
        .rows_affected();
    assert_eq!(borradas, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_publico_sabe_a_quien_avisar_sin_leer_la_tabla(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let b = local(&admin, "b").await;
    // La primera atención es del usuario de `a`; la segunda, de un barbero sin acceso.
    let (barbero, suya) = atencion(&admin, &a, "confirmada", 1).await;
    let (_, de_otro) = atencion(&admin, &a, "confirmada", 2).await;
    let (_, ajena) = atencion(&admin, &b, "confirmada", 3).await;
    let dueno = miembro(&admin, a.barberia, "dueno@a.co", "dueno").await;
    let colega = miembro(&admin, a.barberia, "colega@a.co", "barbero").await;
    del_equipo(&admin, a.barberia, dueno, "del-dueno").await;
    del_equipo(&admin, a.barberia, a.usuario, "del-barbero").await;
    del_equipo(&admin, a.barberia, colega, "del-colega").await;
    let mut publico = como(&opciones, "parce_publico").await;

    let todos = vec!["del-barbero".to_owned(), "del-dueno".to_owned()];
    assert_eq!(destinos(&mut publico, &a, suya, None).await, todos);
    assert_eq!(
        destinos(&mut publico, &a, de_otro, None).await,
        ["del-dueno"]
    );
    assert_eq!(
        destinos(&mut publico, &a, suya, Some(dueno)).await,
        ["del-barbero"]
    );
    assert!(destinos(&mut publico, &a, ajena, None).await.is_empty());

    let mut tx = contexto(&mut publico, &a, false).await;
    como_cita(&mut tx, suya).await;
    let visibles = sqlx::query("SELECT token FROM suscripcion_aviso")
        .execute(&mut *tx)
        .await
        .unwrap()
        .rows_affected();
    assert_eq!(visibles, 0);
    drop(tx);

    sqlx::query("UPDATE barbero SET activo = false WHERE id = $1")
        .bind(barbero)
        .execute(&admin)
        .await
        .unwrap();
    assert_eq!(destinos(&mut publico, &a, suya, None).await, ["del-dueno"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn retirar_al_miembro_borra_sus_dispositivos(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let admin = PgPool::connect_with(opciones).await.unwrap();
    let a = local(&admin, "a").await;
    del_equipo(&admin, a.barberia, a.usuario, "del-barbero").await;
    sqlx::query("DELETE FROM membresia WHERE usuario_id = $1")
        .bind(a.usuario)
        .execute(&admin)
        .await
        .unwrap();
    assert_eq!(cuantas(&admin).await, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn es_de_una_cita_o_de_un_usuario(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones).await.unwrap();
    let a = local(&admin, "a").await;
    let (_, cita) = atencion(&admin, &a, "confirmada", 1).await;
    for (cita, usuario) in [(Some(cita), Some(a.usuario)), (None, None)] {
        let puesta = sqlx::query(
            "INSERT INTO suscripcion_aviso (barberia_id, cita_id, usuario_id, token)
             VALUES ($1, $2, $3, 't')",
        )
        .bind(a.barberia)
        .bind(cita)
        .bind(usuario)
        .execute(&admin)
        .await;
        assert!(puesta.is_err());
    }
}
