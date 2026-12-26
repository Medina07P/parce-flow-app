//! Lo que la API puede insertar y cambiar al agendar, con su rol.

use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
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
    servicio: Uuid,
    dueno: (Uuid, Uuid, bool),
    santi: (Uuid, Uuid, bool),
    ficha: Uuid,
    otra_ficha: Uuid,
}

/// Dos barberos sin citas; Santi tiene cuenta.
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
    let mut fichas = Vec::new();
    for (i, cuenta) in [format!("'{}'", cuentas[1]), "NULL".into()]
        .iter()
        .enumerate()
    {
        fichas.push(
            id(
                base,
                format!(
                    "INSERT INTO barbero (barberia_id, sede_id, membresia_id, nombre, color)
                     VALUES ('{barberia}', '{sede}', {cuenta}, 'B{i}', 0) RETURNING id"
                ),
            )
            .await,
        );
    }
    Local {
        barberia,
        servicio,
        dueno: (usuarios[0], barberia, true),
        santi: (usuarios[1], barberia, false),
        ficha: fichas[0],
        otra_ficha: fichas[1],
    }
}

async fn preparar(opciones: PgConnectOptions) -> (PgPool, Local, Local, PgConnection) {
    let base = PgPool::connect_with(opciones.clone()).await.unwrap();
    let mio = sembrar(&base, "el-corte").await;
    let otro = sembrar(&base, "otra").await;
    let api =
        PgConnection::connect_with(&opciones.username("parce_app").password("parce_app_local"))
            .await
            .unwrap();
    (base, mio, otro, api)
}

/// Una cita sin cliente y sin apellido, a las 10:00 de Bogotá.
fn alta(l: &Local, barbero: Uuid, estado: &str) -> String {
    format!(
        "INSERT INTO cita (barberia_id, barbero_id, servicio_id, periodo, estado, precio,
                           duracion_min, nombre, apellido, clave, autorizada_en)
         VALUES ('{}', '{barbero}', '{}',
                 '[2026-12-28 15:00+00,2026-12-28 15:30+00)', '{estado}', 20000, 30,
                 'Camila', '', gen_random_uuid(), NULL)",
        l.barberia, l.servicio
    )
}

fn codigo(error: sqlx::Error) -> String {
    error
        .as_database_error()
        .and_then(|d| d.code().map(|c| c.into_owned()))
        .unwrap_or_default()
}

#[sqlx::test(migrations = "../../migrations")]
async fn cada_quien_agenda_donde_le_toca(_: PgPoolOptions, opciones: PgConnectOptions) {
    let (_, mio, otro, mut api) = preparar(opciones).await;
    let suya = alta(&mio, mio.ficha, "confirmada");
    assert_eq!(como(&mut api, mio.santi, &suya).await.unwrap(), 1);
    assert_eq!(como(&mut api, mio.dueno, &suya).await.unwrap(), 1);
    let ajena = alta(&mio, mio.otra_ficha, "confirmada");
    assert!(como(&mut api, mio.santi, &ajena).await.is_err());
    assert_eq!(como(&mut api, mio.dueno, &ajena).await.unwrap(), 1);
    assert!(como(&mut api, otro.dueno, &suya).await.is_err());
    for estado in ["reservada", "completada", "cancelada"] {
        let otra = alta(&mio, mio.ficha, estado);
        assert!(como(&mut api, mio.dueno, &otra).await.is_err(), "{estado}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn dos_citas_no_se_cruzan(_: PgPoolOptions, opciones: PgConnectOptions) {
    let (base, mio, _, mut api) = preparar(opciones).await;
    let cita = alta(&mio, mio.ficha, "confirmada");
    base.execute(AssertSqlSafe(cita.clone())).await.unwrap();
    let cruce = como(&mut api, mio.dueno, &cita).await.unwrap_err();
    assert_eq!(codigo(cruce), "23P01");
}

#[sqlx::test(migrations = "../../migrations")]
async fn con_cliente_hace_falta_la_autorizacion(_: PgPoolOptions, opciones: PgConnectOptions) {
    let (base, mio, _, _) = preparar(opciones).await;
    let cliente = id(
        &base,
        format!(
            "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
             VALUES ('{}', 'C', '', '+573000000000') RETURNING id",
            mio.barberia
        ),
    )
    .await;
    let sin = format!(
        "INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo, estado,
                           precio, duracion_min, nombre, apellido, clave, autorizada_en)
         VALUES ('{}', '{}', '{}', '{cliente}',
                 '[2026-12-28 15:00+00,2026-12-28 15:30+00)', 'confirmada', 20000, 30,
                 'Camila', '', gen_random_uuid(), NULL)",
        mio.barberia, mio.ficha, mio.servicio
    );
    let error = base.execute(AssertSqlSafe(sin)).await.unwrap_err();
    assert_eq!(codigo(error), "23514");
}

#[sqlx::test(migrations = "../../migrations")]
async fn se_mueve_la_cita_pero_no_se_cambia_de_quien_es(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let (base, mio, _, mut api) = preparar(opciones).await;
    base.execute(AssertSqlSafe(alta(&mio, mio.ficha, "confirmada")))
        .await
        .unwrap();
    let mover = "UPDATE cita SET periodo = '[2026-12-29 15:00+00,2026-12-29 15:45+00)',
                 servicio_id = servicio_id, precio = 30000, duracion_min = 45";
    assert_eq!(como(&mut api, mio.santi, mover).await.unwrap(), 1);
    let pasar = format!("UPDATE cita SET barbero_id = '{}'", mio.otra_ficha);
    assert!(como(&mut api, mio.santi, &pasar).await.is_err());
    assert_eq!(como(&mut api, mio.dueno, &pasar).await.unwrap(), 1);
    for columna in ["nombre = 'Otra'", "cliente_id = NULL", "nota = 'x'"] {
        let sentencia = format!("UPDATE cita SET {columna}");
        assert!(
            como(&mut api, mio.dueno, &sentencia).await.is_err(),
            "{columna}"
        );
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn la_ficha_se_busca_por_celular_sin_tocarla(_: PgPoolOptions, opciones: PgConnectOptions) {
    let (base, mio, _, mut api) = preparar(opciones.clone()).await;
    let buscar = "SELECT ficha_de_celular('Otro', 'Nombre', '+573000000000')";
    base.execute(AssertSqlSafe(format!(
        "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
         VALUES ('{}', 'Camila', 'Rojas', '+573000000000')",
        mio.barberia
    )))
    .await
    .unwrap();
    // El barbero no ve esa ficha, pero la función la encuentra y la deja como estaba.
    let mut tx = api.begin().await.unwrap();
    for (nombre, valor) in [
        ("app.usuario_id", mio.santi.0.to_string()),
        ("app.barberia_id", mio.barberia.to_string()),
    ] {
        let fijar = format!("SELECT set_config('{nombre}', '{valor}', true)");
        tx.execute(AssertSqlSafe(fijar)).await.unwrap();
    }
    let hallada: Uuid = sqlx::query_scalar(buscar)
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let (ficha, nombre): (Uuid, String) =
        sqlx::query_as("SELECT id, nombre FROM cliente WHERE celular = '+573000000000'")
            .fetch_one(&base)
            .await
            .unwrap();
    assert_eq!((hallada, nombre.as_str()), (ficha, "Camila"));

    let mut publico = PgConnection::connect_with(
        &opciones
            .username("parce_publico")
            .password("parce_publico_local"),
    )
    .await
    .unwrap();
    let error = publico.execute(buscar).await.unwrap_err();
    assert_eq!(codigo(error), "42501");
}
