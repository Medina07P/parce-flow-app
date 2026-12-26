//! RLS y permisos del catálogo y los barberos, con el rol de la API.

use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection, Executor, PgConnection};
use uuid::Uuid;

/// Ejecuta una sentencia como la API, con su contexto, en una transacción que se descarta.
async fn como_api(
    conexion: &mut PgConnection,
    contexto: &[(&str, String)],
    sentencia: &str,
) -> Result<u64, sqlx::Error> {
    let mut tx = conexion.begin().await?;
    for (nombre, valor) in contexto {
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

/// Una barbería con dueño, un barbero con cuenta, otro sin ella y un servicio.
struct Local {
    barberia: Uuid,
    sede: Uuid,
    membresia_dueno: Uuid,
    usuario_dueno: Uuid,
    usuario_barbero: Uuid,
    con_cuenta: Uuid,
    sin_cuenta: Uuid,
    servicio: Uuid,
}

async fn sembrar(dueno: &PgPool, slug: &str) -> Local {
    let barberia = id(
        dueno,
        format!(
            "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
             VALUES ('{slug}', '{slug}', 'America/Bogota', 'COP', current_date) RETURNING id"
        ),
    )
    .await;
    let sede = id(
        dueno,
        format!(
            "INSERT INTO sede (barberia_id, nombre) VALUES ('{barberia}', 'Principal') RETURNING id"
        ),
    )
    .await;
    let usuario_dueno = id(
        dueno,
        format!("INSERT INTO usuario (correo) VALUES ('dueno@{slug}.co') RETURNING id"),
    )
    .await;
    let membresia_dueno = id(
        dueno,
        format!(
            "INSERT INTO membresia (barberia_id, correo, usuario_id, rol)
             VALUES ('{barberia}', 'dueno@{slug}.co', '{usuario_dueno}', 'dueno') RETURNING id"
        ),
    )
    .await;
    let usuario_barbero = id(
        dueno,
        format!("INSERT INTO usuario (correo) VALUES ('barbero@{slug}.co') RETURNING id"),
    )
    .await;
    let membresia_barbero = id(
        dueno,
        format!(
            "INSERT INTO membresia (barberia_id, correo, usuario_id, rol)
             VALUES ('{barberia}', 'barbero@{slug}.co', '{usuario_barbero}', 'barbero') RETURNING id"
        ),
    )
    .await;
    let barbero = |nombre: &str, membresia: String| {
        format!(
            "INSERT INTO barbero (barberia_id, sede_id, membresia_id, nombre, color)
             VALUES ('{barberia}', '{sede}', {membresia}, '{nombre}', 0) RETURNING id"
        )
    };
    let con_cuenta = id(dueno, barbero("Santiago", format!("'{membresia_barbero}'"))).await;
    let sin_cuenta = id(dueno, barbero("Mateo", "NULL".into())).await;
    let servicio = id(
        dueno,
        format!(
            "INSERT INTO servicio (barberia_id, nombre, duracion_min, precio)
             VALUES ('{barberia}', 'Corte', 30, 20000) RETURNING id"
        ),
    )
    .await;
    Local {
        barberia,
        sede,
        membresia_dueno,
        usuario_dueno,
        usuario_barbero,
        con_cuenta,
        sin_cuenta,
        servicio,
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn cada_barberia_ve_y_cambia_solo_lo_suyo(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = sembrar(&dueno, "a").await;
    let b = sembrar(&dueno, "b").await;
    let mut api = PgConnection::connect_with(
        &opciones
            .clone()
            .username("parce_app")
            .password("parce_app_local"),
    )
    .await
    .unwrap();

    let nada: [(&str, String); 0] = [];
    let en_a = [("app.barberia_id", a.barberia.to_string())];
    let dueno_a = [
        ("app.barberia_id", a.barberia.to_string()),
        ("app.usuario_id", a.usuario_dueno.to_string()),
        ("app.dueno", "si".to_owned()),
    ];
    let barbero_a = [
        ("app.barberia_id", a.barberia.to_string()),
        ("app.usuario_id", a.usuario_barbero.to_string()),
    ];

    for tabla in ["servicio", "barbero", "barbero_servicio"] {
        let leer = format!("SELECT * FROM {tabla}");
        assert_eq!(
            como_api(&mut api, &nada, &leer).await.unwrap(),
            0,
            "{tabla}"
        );
    }
    for tabla in ["servicio", "barbero"] {
        let ajeno = format!("SELECT * FROM {tabla} WHERE barberia_id = '{}'", b.barberia);
        assert_eq!(
            como_api(&mut api, &en_a, &ajeno).await.unwrap(),
            0,
            "{tabla}"
        );
    }

    let altas = [
        format!(
            "INSERT INTO servicio (barberia_id, nombre, duracion_min, precio)
             VALUES ('{}', 'Barba', 30, 0)",
            a.barberia
        ),
        format!(
            "INSERT INTO barbero (barberia_id, sede_id, nombre, color)
             VALUES ('{}', '{}', 'Juan', 1)",
            a.barberia, a.sede
        ),
        format!(
            "INSERT INTO membresia (barberia_id, correo, rol) VALUES ('{}', 'n@a.co', 'barbero')",
            a.barberia
        ),
        format!(
            "INSERT INTO barbero_servicio VALUES ('{}', '{}', '{}')",
            a.barberia, a.sin_cuenta, a.servicio
        ),
    ];
    for alta in &altas {
        assert!(como_api(&mut api, &en_a, alta).await.is_err(), "{alta}");
        assert_eq!(
            como_api(&mut api, &dueno_a, alta).await.unwrap(),
            1,
            "{alta}"
        );
    }

    let otro_dueno = format!(
        "INSERT INTO membresia (barberia_id, correo, rol) VALUES ('{}', 'x@a.co', 'dueno')",
        a.barberia
    );
    assert!(como_api(&mut api, &dueno_a, &otro_dueno).await.is_err());
    let quitar_dueno = format!("DELETE FROM membresia WHERE id = '{}'", a.membresia_dueno);
    assert_eq!(
        como_api(&mut api, &dueno_a, &quitar_dueno).await.unwrap(),
        0
    );

    let editar =
        |barbero: Uuid| format!("UPDATE barbero SET descripcion = 'x' WHERE id = '{barbero}'");
    assert_eq!(
        como_api(&mut api, &barbero_a, &editar(a.con_cuenta))
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        como_api(&mut api, &barbero_a, &editar(a.sin_cuenta))
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        como_api(&mut api, &barbero_a, &editar(b.con_cuenta))
            .await
            .unwrap(),
        0
    );

    let cruzado = format!(
        "INSERT INTO barbero_servicio VALUES ('{}', '{}', '{}')",
        a.barberia, a.con_cuenta, b.servicio
    );
    assert!(como_api(&mut api, &dueno_a, &cruzado).await.is_err());

    let ajustes = format!(
        "UPDATE barberia SET intervalo_min = 20 WHERE id = '{}'",
        a.barberia
    );
    assert_eq!(como_api(&mut api, &dueno_a, &ajustes).await.unwrap(), 1);
    assert_eq!(como_api(&mut api, &en_a, &ajustes).await.unwrap(), 0);
    let ajenos = format!(
        "UPDATE barberia SET intervalo_min = 20 WHERE id = '{}'",
        b.barberia
    );
    assert_eq!(como_api(&mut api, &dueno_a, &ajenos).await.unwrap(), 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn quitar_la_cuenta_deja_la_ficha(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let dueno = PgPool::connect_with(opciones).await.unwrap();
    let a = sembrar(&dueno, "a").await;
    sqlx::query("UPDATE barbero SET membresia_id = $1 WHERE id = $2")
        .bind(a.membresia_dueno)
        .bind(a.sin_cuenta)
        .execute(&dueno)
        .await
        .unwrap();
    sqlx::query("DELETE FROM membresia WHERE id = $1")
        .bind(a.membresia_dueno)
        .execute(&dueno)
        .await
        .unwrap();
    let sigue: (Option<Uuid>,) = sqlx::query_as("SELECT membresia_id FROM barbero WHERE id = $1")
        .bind(a.sin_cuenta)
        .fetch_one(&dueno)
        .await
        .unwrap();
    assert_eq!(sigue.0, None);
}
