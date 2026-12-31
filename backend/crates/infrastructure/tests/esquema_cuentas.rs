//! La cuenta del cliente: cada quien solo lo suyo, y las barberías nada.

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

/// Una transacción con esos valores del contexto de RLS.
async fn con<'c>(
    conexion: &'c mut PgConnection,
    valores: &[(&str, String)],
) -> Transaction<'c, Postgres> {
    let mut tx = conexion.begin().await.unwrap();
    for (nombre, valor) in valores {
        sqlx::query("SELECT set_config($1, $2, true)")
            .bind(*nombre)
            .bind(valor)
            .execute(&mut *tx)
            .await
            .unwrap();
    }
    tx
}

fn uid(u: &str) -> Vec<(&'static str, String)> {
    vec![("app.firebase_uid", u.to_owned())]
}

fn con_cita(u: &str, barberia: Uuid, cita: Uuid) -> Vec<(&'static str, String)> {
    vec![
        ("app.firebase_uid", u.to_owned()),
        ("app.barberia_id", barberia.to_string()),
        ("app.cita", cita.to_string()),
    ]
}

async fn cuantas(tx: &mut Transaction<'_, Postgres>, tabla: &str) -> u64 {
    sqlx::query(AssertSqlSafe(format!("SELECT 1 FROM {tabla}")))
        .execute(&mut **tx)
        .await
        .unwrap()
        .rows_affected()
}

async fn crear(tx: &mut Transaction<'_, Postgres>, u: &str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO cuenta_cliente (firebase_uid, nombre, politica_version)
         VALUES ($1, 'Leo', '2026-12-31') RETURNING id",
    )
    .bind(u)
    .fetch_one(&mut **tx)
    .await
}

async fn vincular(
    tx: &mut Transaction<'_, Postgres>,
    cuenta: Uuid,
    barberia: Uuid,
    cita: Uuid,
) -> Result<u64, sqlx::Error> {
    sqlx::query(
        "INSERT INTO cuenta_cita (cita_id, barberia_id, cuenta_id) VALUES ($1, $2, $3)
         ON CONFLICT (cita_id) DO NOTHING",
    )
    .bind(cita)
    .bind(barberia)
    .bind(cuenta)
    .execute(&mut **tx)
    .await
    .map(|r| r.rows_affected())
}

/// Una cuenta con una cita guardada; devuelve la cuenta.
async fn sembrar(pool: &PgPool, u: &str, barberia: Uuid, cita: Uuid) -> Uuid {
    let cuenta: Uuid = valor(
        pool,
        format!(
            "INSERT INTO cuenta_cliente (firebase_uid, nombre, politica_version)
             VALUES ('{u}', 'Leo', '2026-12-31') RETURNING id"
        ),
    )
    .await;
    sqlx::query("INSERT INTO cuenta_cita (cita_id, barberia_id, cuenta_id) VALUES ($1, $2, $3)")
        .bind(cita)
        .bind(barberia)
        .bind(cuenta)
        .execute(pool)
        .await
        .unwrap();
    cuenta
}

#[sqlx::test(migrations = "../../migrations")]
async fn cada_cuenta_solo_toca_lo_suyo(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let (_, mia) = atencion(&admin, &a, "confirmada", 1).await;
    let (_, otra) = atencion(&admin, &a, "confirmada", 2).await;
    let mut publico = como(&opciones, "parce_publico").await;

    let mut tx = con(&mut publico, &uid("u1")).await;
    assert!(crear(&mut tx, "u2").await.is_err(), "con el uid de otra");
    drop(tx);

    let mut tx = con(&mut publico, &con_cita("u1", a.barberia, otra)).await;
    let cuenta = crear(&mut tx, "u1").await.unwrap();
    assert!(
        vincular(&mut tx, cuenta, a.barberia, mia).await.is_err(),
        "otra cita fijada"
    );
    drop(tx);

    let mut tx = con(&mut publico, &con_cita("u1", a.barberia, mia)).await;
    let cuenta = crear(&mut tx, "u1").await.unwrap();
    assert_eq!(vincular(&mut tx, cuenta, a.barberia, mia).await.unwrap(), 1);
    tx.commit().await.unwrap();

    let mut tx = con(&mut publico, &[]).await;
    assert_eq!(cuantas(&mut tx, "cuenta_cliente").await, 0);
    assert_eq!(cuantas(&mut tx, "cuenta_cita").await, 0);
    drop(tx);

    let mut tx = con(&mut publico, &con_cita("u2", a.barberia, mia)).await;
    let ajena = crear(&mut tx, "u2").await.unwrap();
    assert_eq!(cuantas(&mut tx, "cuenta_cita").await, 0);
    assert_eq!(vincular(&mut tx, ajena, a.barberia, mia).await.unwrap(), 0);
    let borradas = sqlx::query("DELETE FROM cuenta_cita")
        .execute(&mut *tx)
        .await
        .unwrap()
        .rows_affected();
    assert_eq!(borradas, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn la_barberia_no_ve_las_cuentas(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let mut app = como(&opciones, "parce_app").await;
    for tabla in [
        "cuenta_cliente",
        "cuenta_cita",
        "cuenta_favorita",
        "cuenta_foto",
    ] {
        let error = sqlx::query(AssertSqlSafe(format!("SELECT 1 FROM {tabla}")))
            .execute(&mut app)
            .await
            .unwrap_err();
        // 42501: permiso denegado, en el idioma que sea.
        let codigo = error.as_database_error().and_then(|e| e.code());
        assert_eq!(codigo.as_deref(), Some("42501"), "{error}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn anonimizar_y_borrar_la_cuenta_quitan_el_vinculo(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let admin = PgPool::connect_with(opciones).await.unwrap();
    let a = local(&admin, "a").await;
    let (_, anonimizada) = atencion(&admin, &a, "completada", 1).await;
    let (_, queda) = atencion(&admin, &a, "completada", 2).await;
    let cuenta = sembrar(&admin, "u1", a.barberia, anonimizada).await;
    sqlx::query("INSERT INTO cuenta_cita (cita_id, barberia_id, cuenta_id) VALUES ($1, $2, $3)")
        .bind(queda)
        .bind(a.barberia)
        .bind(cuenta)
        .execute(&admin)
        .await
        .unwrap();
    let vinculos = "SELECT count(*) FROM cuenta_cita";

    sqlx::query("UPDATE cita SET anonimizada_en = now() WHERE id = $1")
        .bind(anonimizada)
        .execute(&admin)
        .await
        .unwrap();
    assert_eq!(valor::<i64>(&admin, vinculos.into()).await, 1);

    sqlx::query("DELETE FROM cuenta_cliente WHERE id = $1")
        .bind(cuenta)
        .execute(&admin)
        .await
        .unwrap();
    assert_eq!(valor::<i64>(&admin, vinculos.into()).await, 0);
    let citas: i64 = valor(&admin, "SELECT count(*) FROM cita".into()).await;
    assert_eq!(citas, 2);
}

async fn marcar(
    tx: &mut Transaction<'_, Postgres>,
    cuenta: Uuid,
    barberia: Uuid,
) -> Result<u64, sqlx::Error> {
    sqlx::query(
        "INSERT INTO cuenta_favorita (cuenta_id, barberia_id) VALUES ($1, $2)
         ON CONFLICT DO NOTHING",
    )
    .bind(cuenta)
    .bind(barberia)
    .execute(&mut **tx)
    .await
    .map(|r| r.rows_affected())
}

#[sqlx::test(migrations = "../../migrations")]
async fn las_favoritas_son_de_cada_cuenta(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let b = local(&admin, "b").await;
    let (_, cita) = atencion(&admin, &a, "completada", 1).await;
    let cuenta = sembrar(&admin, "u1", a.barberia, cita).await;
    let mut publico = como(&opciones, "parce_publico").await;

    let mut tx = con(&mut publico, &uid("u1")).await;
    assert!(
        marcar(&mut tx, cuenta, b.barberia).await.is_err(),
        "sin ninguna cita allí"
    );
    drop(tx);

    let mut tx = con(&mut publico, &uid("u1")).await;
    assert_eq!(marcar(&mut tx, cuenta, a.barberia).await.unwrap(), 1);
    tx.commit().await.unwrap();

    let mut tx = con(&mut publico, &uid("u2")).await;
    assert_eq!(cuantas(&mut tx, "cuenta_favorita").await, 0);
    assert!(
        marcar(&mut tx, cuenta, a.barberia).await.is_err(),
        "con la cuenta de otra"
    );
    drop(tx);

    sqlx::query("DELETE FROM cuenta_cliente WHERE id = $1")
        .bind(cuenta)
        .execute(&admin)
        .await
        .unwrap();
    let quedan: i64 = valor(&admin, "SELECT count(*) FROM cuenta_favorita".into()).await;
    assert_eq!(quedan, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn las_fotos_son_de_cada_cuenta(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let (_, cita) = atencion(&admin, &a, "confirmada", 1).await;
    let cuenta = sembrar(&admin, "u1", a.barberia, cita).await;
    let mut publico = como(&opciones, "parce_publico").await;
    let poner = "INSERT INTO cuenta_foto (cuenta_id, tipo, archivo) VALUES ($1, 'perfil', 'a.jpg')";

    let mut tx = con(&mut publico, &uid("u2")).await;
    let ajena = sqlx::query(poner).bind(cuenta).execute(&mut *tx).await;
    assert!(ajena.is_err(), "con la cuenta de otra");
    drop(tx);

    let mut tx = con(&mut publico, &uid("u1")).await;
    sqlx::query(poner)
        .bind(cuenta)
        .execute(&mut *tx)
        .await
        .unwrap();
    let doble = sqlx::query(poner).bind(cuenta).execute(&mut *tx).await;
    assert!(doble.is_err(), "una sola foto de perfil");
    drop(tx);

    let mut tx = con(&mut publico, &uid("u1")).await;
    sqlx::query(poner)
        .bind(cuenta)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let mut tx = con(&mut publico, &uid("u2")).await;
    assert_eq!(cuantas(&mut tx, "cuenta_foto").await, 0);
}
