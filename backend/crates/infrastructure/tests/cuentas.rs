//! El repositorio de cuentas, con el rol público de la API.

use application::{RepositorioCuentas, RepositorioEnlace, TipoFoto};
use infrastructure::postgres::RepositorioPublico;
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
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

async fn publico(opciones: &PgConnectOptions) -> RepositorioPublico {
    let opciones = opciones
        .clone()
        .username("parce_publico")
        .password("parce_publico_local");
    RepositorioPublico::new(PgPool::connect_with(opciones).await.unwrap())
}

#[sqlx::test(migrations = "../../migrations")]
async fn la_cuenta_se_crea_cambia_y_borra(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let repo = publico(&opciones).await;
    assert!(repo.cuenta("u1").await.unwrap().is_none());
    let creada = repo.guardar("u1", "Leo", None, "1").await.unwrap();
    let cambiada = repo
        .guardar("u1", "Leonardo", Some("+573001234567"), "2")
        .await
        .unwrap();
    assert_eq!(cambiada.id, creada.id);
    let leida = repo.cuenta("u1").await.unwrap().unwrap();
    assert_eq!(leida.nombre, "Leonardo");
    assert_eq!(leida.celular.as_deref(), Some("+573001234567"));
    assert!(repo.cuenta("u2").await.unwrap().is_none());
    repo.borrar("u1").await.unwrap();
    assert!(repo.cuenta("u1").await.unwrap().is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn una_cita_se_vincula_a_una_sola_cuenta(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let b = local(&admin, "b").await;
    let (_, primera) = atencion(&admin, &a, "confirmada", 1).await;
    let (_, segunda) = atencion(&admin, &a, "completada", 2).await;
    let (_, ajena) = atencion(&admin, &b, "confirmada", 3).await;
    let repo = publico(&opciones).await;
    let una = repo.guardar("u1", "Leo", None, "1").await.unwrap();
    let otra = repo.guardar("u2", "Ana", None, "1").await.unwrap();

    assert!(
        repo.vincular("u1", una.id, a.barberia, primera)
            .await
            .unwrap()
    );
    assert!(
        repo.vincular("u1", una.id, a.barberia, primera)
            .await
            .unwrap()
    );
    assert!(
        !repo
            .vincular("u2", otra.id, a.barberia, primera)
            .await
            .unwrap()
    );
    assert_eq!(repo.vinculos("u1").await.unwrap(), [(a.barberia, primera)]);
    assert!(repo.vinculos("u2").await.unwrap().is_empty());

    let citas = repo
        .citas(a.barberia, &[primera, segunda, ajena])
        .await
        .unwrap();
    let mut ids: Vec<Uuid> = citas.iter().map(|(id, _)| *id).collect();
    ids.sort();
    let mut esperadas = [primera, segunda];
    esperadas.sort();
    assert_eq!(ids, esperadas);

    repo.quitar("u2", primera).await.unwrap();
    assert_eq!(repo.vinculos("u1").await.unwrap().len(), 1);
    repo.quitar("u1", primera).await.unwrap();
    assert!(repo.vinculos("u1").await.unwrap().is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn las_favoritas_se_marcan_y_quitan(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let (_, cita) = atencion(&admin, &a, "completada", 1).await;
    let repo = publico(&opciones).await;
    let cuenta = repo.guardar("u1", "Leo", None, "1").await.unwrap();
    repo.vincular("u1", cuenta.id, a.barberia, cita)
        .await
        .unwrap();

    for _ in 0..2 {
        repo.favorita("u1", cuenta.id, a.barberia, true)
            .await
            .unwrap();
    }
    assert_eq!(repo.favoritas("u1").await.unwrap(), [a.barberia]);
    assert!(repo.favoritas("u2").await.unwrap().is_empty());
    repo.favorita("u1", cuenta.id, a.barberia, false)
        .await
        .unwrap();
    assert!(repo.favoritas("u1").await.unwrap().is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_corte_se_guarda_con_tope_de_tres(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let repo = publico(&opciones).await;
    let cuenta = repo.guardar("u1", "Leo", None, "1").await.unwrap();
    assert!(repo.corte("u1").await.unwrap().mostrar);
    repo.cambiar_corte("u1", "Bajo", false).await.unwrap();
    for n in 0..4 {
        let puesta = repo
            .agregar_foto("u1", cuenta.id, TipoFoto::Corte, &format!("{n}.jpg"))
            .await
            .unwrap();
        assert_eq!(puesta, n < 3);
    }
    let corte = repo.corte("u1").await.unwrap();
    assert_eq!(
        (corte.nota.as_str(), corte.mostrar, corte.fotos.len()),
        ("Bajo", false, 3)
    );
    repo.quitar_foto("u2", corte.fotos[0].id).await.unwrap();
    assert_eq!(repo.corte("u1").await.unwrap().fotos.len(), 3);
    repo.quitar_foto("u1", corte.fotos[0].id).await.unwrap();
    assert_eq!(repo.corte("u1").await.unwrap().fotos.len(), 2);
}
