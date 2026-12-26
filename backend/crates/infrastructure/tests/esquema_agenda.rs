//! RLS y permisos por columna de la agenda, con el rol de la API.

use sqlx::postgres::{PgConnectOptions, PgPool};
use sqlx::{AssertSqlSafe, Connection, Executor, PgConnection};
use uuid::Uuid;

/// Ejecuta una sentencia como la API, con su contexto, y la descarta.
async fn como(
    api: &mut PgConnection,
    contexto: (Uuid, Uuid, bool),
    sentencia: &str,
) -> Result<u64, sqlx::Error> {
    let (usuario, barberia, dueno) = contexto;
    let dueno = if dueno { "si" } else { "" };
    let mut tx = api.begin().await?;
    for (nombre, valor) in [
        ("app.usuario_id", usuario.to_string()),
        ("app.barberia_id", barberia.to_string()),
        ("app.dueno", dueno.to_owned()),
    ] {
        let fijar = format!("SELECT set_config('{nombre}', '{valor}', true)");
        tx.execute(AssertSqlSafe(fijar)).await?;
    }
    let filas = sqlx::raw_sql(AssertSqlSafe(sentencia.to_owned()))
        .execute(&mut *tx)
        .await?
        .rows_affected();
    tx.rollback().await?;
    Ok(filas)
}

async fn id(dueno: &PgPool, sentencia: String) -> Uuid {
    sqlx::query_scalar(AssertSqlSafe(sentencia))
        .fetch_one(dueno)
        .await
        .unwrap()
}

struct Local {
    barberia: Uuid,
    dueno: (Uuid, Uuid, bool),
    santi: (Uuid, Uuid, bool),
    cita_ajena: Uuid,
}

/// Dos barberos, cada uno con una cita y su cliente. Santi tiene cuenta.
async fn sembrar(base: &PgPool, slug: &str) -> Local {
    let barberia = id(
        base,
        format!(
            "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
             VALUES ('{slug}', '{slug}', 'America/Bogota', 'COP', current_date) RETURNING id"
        ),
    )
    .await;
    let sede = id(
        base,
        format!("INSERT INTO sede (barberia_id, nombre) VALUES ('{barberia}', 'P') RETURNING id"),
    )
    .await;
    let servicio = id(
        base,
        format!(
            "INSERT INTO servicio (barberia_id, nombre, duracion_min, precio)
             VALUES ('{barberia}', 'Corte', 30, 20000) RETURNING id"
        ),
    )
    .await;
    let mut usuarios = Vec::new();
    let mut cuentas = Vec::new();
    for (nombre, rol) in [("dueno", "dueno"), ("santi", "barbero")] {
        let usuario = id(
            base,
            format!("INSERT INTO usuario (correo) VALUES ('{nombre}@{slug}.co') RETURNING id"),
        )
        .await;
        cuentas.push(
            id(
                base,
                format!(
                    "INSERT INTO membresia (barberia_id, correo, usuario_id, rol)
                     VALUES ('{barberia}', '{nombre}@{slug}.co', '{usuario}', '{rol}') RETURNING id"
                ),
            )
            .await,
        );
        usuarios.push(usuario);
    }
    let mut citas = Vec::new();
    for (i, cuenta) in [format!("'{}'", cuentas[1]), "NULL".into()]
        .iter()
        .enumerate()
    {
        let barbero = id(
            base,
            format!(
                "INSERT INTO barbero (barberia_id, sede_id, membresia_id, nombre, color)
                 VALUES ('{barberia}', '{sede}', {cuenta}, 'B{i}', 0) RETURNING id"
            ),
        )
        .await;
        let cliente = id(
            base,
            format!(
                "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
                 VALUES ('{barberia}', 'C', 'R', '+57300000000{i}') RETURNING id"
            ),
        )
        .await;
        citas.push(
            id(
                base,
                format!(
                    "INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo,
                                       estado, precio, duracion_min, nombre, apellido, clave,
                                       autorizacion_version)
                     VALUES ('{barberia}', '{barbero}', '{servicio}', '{cliente}',
                             '[2026-12-28 15:00+00,2026-12-28 15:30+00)', 'reservada', 20000, 30,
                             'C', 'R', gen_random_uuid(), 'v') RETURNING id"
                ),
            )
            .await,
        );
    }
    Local {
        barberia,
        dueno: (usuarios[0], barberia, true),
        santi: (usuarios[1], barberia, false),
        cita_ajena: citas[1],
    }
}

async fn preparar(opciones: PgConnectOptions) -> (Local, Local, PgConnection) {
    let base = PgPool::connect_with(opciones.clone()).await.unwrap();
    let mio = sembrar(&base, "el-corte").await;
    let otro = sembrar(&base, "otra").await;
    let api =
        PgConnection::connect_with(&opciones.username("parce_app").password("parce_app_local"))
            .await
            .unwrap();
    (mio, otro, api)
}

#[sqlx::test(migrations = "../../migrations")]
async fn cada_quien_ve_solo_lo_suyo(_: sqlx::postgres::PgPoolOptions, opciones: PgConnectOptions) {
    let (mio, _, mut api) = preparar(opciones).await;
    for (tabla, dueno, barbero) in [("cita", 2, 1), ("cliente", 2, 1)] {
        let consulta = format!("SELECT 1 FROM {tabla}");
        assert_eq!(
            como(&mut api, mio.dueno, &consulta).await.unwrap(),
            dueno,
            "{tabla}"
        );
        assert_eq!(
            como(&mut api, mio.santi, &consulta).await.unwrap(),
            barbero,
            "{tabla}"
        );
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn un_barbero_no_cambia_citas_ajenas_ni_datos(
    _: sqlx::postgres::PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let (mio, otro, mut api) = preparar(opciones).await;
    let ajena = format!(
        "UPDATE cita SET estado = 'confirmada' WHERE id = '{}'",
        mio.cita_ajena
    );
    assert_eq!(como(&mut api, mio.santi, &ajena).await.unwrap(), 0);
    assert_eq!(como(&mut api, mio.dueno, &ajena).await.unwrap(), 1);
    assert_eq!(como(&mut api, otro.dueno, &ajena).await.unwrap(), 0);
    let todas = "UPDATE cita SET estado = 'cancelada', cancelada_por = 'barbero'";
    assert_eq!(como(&mut api, mio.santi, todas).await.unwrap(), 1);
    // Solo el estado: ni el precio ni el nombre.
    assert!(
        como(&mut api, mio.dueno, "UPDATE cita SET precio = 0")
            .await
            .is_err()
    );
    assert!(como(&mut api, mio.dueno, "DELETE FROM cita").await.is_err());
}

#[sqlx::test(migrations = "../../migrations")]
async fn solo_el_dueno_da_permisos(_: sqlx::postgres::PgPoolOptions, opciones: PgConnectOptions) {
    let (mio, otro, mut api) = preparar(opciones).await;
    let dar = format!(
        "UPDATE membresia SET puede_confirmar = true, puede_ver_celular = true
         WHERE barberia_id = '{}' AND rol = 'barbero'",
        mio.barberia
    );
    assert_eq!(como(&mut api, mio.santi, &dar).await.unwrap(), 0);
    assert_eq!(como(&mut api, otro.dueno, &dar).await.unwrap(), 0);
    assert_eq!(como(&mut api, mio.dueno, &dar).await.unwrap(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn una_operacion_no_se_repite(_: sqlx::postgres::PgPoolOptions, opciones: PgConnectOptions) {
    let (mio, otro, mut api) = preparar(opciones).await;
    let anotar = |barberia: Uuid| {
        format!(
            "INSERT INTO operacion (barberia_id, clave) VALUES ('{barberia}', gen_random_uuid())"
        )
    };
    assert_eq!(
        como(&mut api, mio.santi, &anotar(mio.barberia))
            .await
            .unwrap(),
        1
    );
    assert!(
        como(&mut api, mio.santi, &anotar(otro.barberia))
            .await
            .is_err()
    );
}
