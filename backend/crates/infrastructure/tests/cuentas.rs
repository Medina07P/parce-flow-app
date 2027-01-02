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

async fn cortesia(pool: &PgPool, l: &Local) {
    sqlx::raw_sql(AssertSqlSafe(format!(
        "INSERT INTO programa_fidelidad (barberia_id, cumple_activo, cumple_texto)
         VALUES ('{}', true, 'Una bebida')",
        l.barberia
    )))
    .execute(pool)
    .await
    .unwrap();
}

/// (día, mes, si la marca de tiempo es la de la cuenta) de la ficha de una cita.
async fn ficha(pool: &PgPool, cita: Uuid) -> (Option<i16>, Option<i16>) {
    let dia = valor(
        pool,
        format!(
            "SELECT cl.cumple_dia FROM cita c JOIN cliente cl ON cl.id = c.cliente_id
             WHERE c.id = '{cita}'"
        ),
    )
    .await;
    let mes = valor(
        pool,
        format!(
            "SELECT cl.cumple_mes FROM cita c JOIN cliente cl ON cl.id = c.cliente_id
             WHERE c.id = '{cita}'"
        ),
    )
    .await;
    (dia, mes)
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_cumple_de_la_cuenta_se_copia_solo_a_lo_propio_y_sin_fecha(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let b = local(&admin, "b").await;
    let c = local(&admin, "c").await;
    cortesia(&admin, &a).await;
    cortesia(&admin, &c).await;
    let (_, sin_fecha) = atencion(&admin, &a, "confirmada", 1).await;
    let (_, ajena) = atencion(&admin, &a, "confirmada", 2).await;
    let (_, sin_cortesia) = atencion(&admin, &b, "confirmada", 3).await;
    let (_, con_fecha) = atencion(&admin, &c, "confirmada", 4).await;
    sqlx::raw_sql(AssertSqlSafe(format!(
        "UPDATE cliente SET cumple_dia = 1, cumple_mes = 1, cumple_en = now()
         WHERE id = (SELECT cliente_id FROM cita WHERE id = '{con_fecha}')"
    )))
    .execute(&admin)
    .await
    .unwrap();
    let repo = publico(&opciones).await;
    let cuenta = repo.guardar("u1", "Leo", None, "1").await.unwrap();
    for (barberia, cita) in [
        (a.barberia, sin_fecha),
        (b.barberia, sin_cortesia),
        (c.barberia, con_fecha),
    ] {
        assert!(
            repo.vincular("u1", cuenta.id, barberia, cita)
                .await
                .unwrap()
        );
    }

    assert_eq!(repo.cumple("u1").await.unwrap(), None);
    repo.guardar_cumple("u1", Some((24, 3)), "2").await.unwrap();
    assert_eq!(repo.cumple("u1").await.unwrap(), Some((24, 3)));
    // Otra cuenta, sin citas, no toca nada.
    repo.guardar("u2", "Ana", None, "1").await.unwrap();
    repo.guardar_cumple("u2", Some((5, 5)), "2").await.unwrap();
    for barberia in [a.barberia, b.barberia, c.barberia] {
        repo.copiar_cumple("u2", barberia).await.unwrap();
    }
    assert_eq!(ficha(&admin, sin_fecha).await, (None, None));

    for barberia in [a.barberia, b.barberia, c.barberia] {
        repo.copiar_cumple("u1", barberia).await.unwrap();
    }
    assert_eq!(ficha(&admin, sin_fecha).await, (Some(24), Some(3)));
    assert_eq!(ficha(&admin, ajena).await, (None, None));
    assert_eq!(ficha(&admin, sin_cortesia).await, (None, None));
    assert_eq!(ficha(&admin, con_fecha).await, (Some(1), Some(1)));
    // La regla de los 7 días cuenta desde que se anotó en la cuenta.
    let misma: bool = valor(
        &admin,
        format!(
            "SELECT cl.cumple_en = cu.cumple_en
             FROM cita c JOIN cliente cl ON cl.id = c.cliente_id
             CROSS JOIN cuenta_cliente cu
             WHERE c.id = '{sin_fecha}' AND cu.firebase_uid = 'u1'"
        ),
    )
    .await;
    assert!(misma);

    // Cambiarla o borrarla no toca la ficha.
    repo.guardar_cumple("u1", Some((25, 3)), "2").await.unwrap();
    repo.copiar_cumple("u1", a.barberia).await.unwrap();
    repo.guardar_cumple("u1", None, "2").await.unwrap();
    repo.copiar_cumple("u1", a.barberia).await.unwrap();
    assert_eq!(repo.cumple("u1").await.unwrap(), None);
    assert_eq!(ficha(&admin, sin_fecha).await, (Some(24), Some(3)));
}
