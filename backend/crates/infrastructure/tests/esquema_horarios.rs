//! RLS y permisos de horarios y permisos, con el rol de la API.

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

/// `barbero` en `None` es toda la barbería.
fn pedir(l: &Local, barbero: Option<Uuid>, estado: &str, usuario: Uuid) -> String {
    let barbero = barbero.map_or("NULL".into(), |b| format!("'{b}'"));
    format!(
        "INSERT INTO permiso (barberia_id, barbero_id, desde, hasta, estado, solicitado_por)
         VALUES ('{}', {barbero}, '2027-01-08', '2027-01-08', '{estado}', '{usuario}')",
        l.barberia
    )
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_barbero_solo_pide_y_retira_lo_suyo(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = sembrar(&dueno, "a").await;
    let b = sembrar(&dueno, "b").await;
    for l in [&a, &b] {
        for barbero in [Some(l.con_cuenta), Some(l.sin_cuenta), None] {
            sqlx::raw_sql(AssertSqlSafe(pedir(
                l,
                barbero,
                "pendiente",
                l.usuario_dueno,
            )))
            .execute(&dueno)
            .await
            .unwrap();
        }
        sqlx::raw_sql(AssertSqlSafe(format!(
            "INSERT INTO jornada (barberia_id, barbero_id, dia, entrada, salida)
             VALUES ('{}', '{}', 0, 540, 1140)",
            l.barberia, l.con_cuenta
        )))
        .execute(&dueno)
        .await
        .unwrap();
    }
    let mut api = PgConnection::connect_with(
        &opciones
            .clone()
            .username("parce_app")
            .password("parce_app_local"),
    )
    .await
    .unwrap();

    let nada: [(&str, String); 0] = [];
    let dueno_a = [
        ("app.barberia_id", a.barberia.to_string()),
        ("app.usuario_id", a.usuario_dueno.to_string()),
        ("app.dueno", "si".to_owned()),
    ];
    let barbero_a = [
        ("app.barberia_id", a.barberia.to_string()),
        ("app.usuario_id", a.usuario_barbero.to_string()),
    ];

    for tabla in ["jornada", "permiso"] {
        let leer = format!("SELECT * FROM {tabla}");
        assert_eq!(
            como_api(&mut api, &nada, &leer).await.unwrap(),
            0,
            "{tabla}"
        );
        let ajeno = format!("SELECT * FROM {tabla} WHERE barberia_id = '{}'", b.barberia);
        assert_eq!(
            como_api(&mut api, &dueno_a, &ajeno).await.unwrap(),
            0,
            "{tabla}"
        );
    }
    // El dueño ve los tres; el barbero, el suyo y el de toda la barbería.
    let todos = "SELECT * FROM permiso";
    assert_eq!(como_api(&mut api, &dueno_a, todos).await.unwrap(), 3);
    assert_eq!(como_api(&mut api, &barbero_a, todos).await.unwrap(), 2);

    let jornada = format!(
        "INSERT INTO jornada (barberia_id, barbero_id, dia, entrada, salida)
         VALUES ('{}', '{}', 1, 540, 1140)",
        a.barberia, a.con_cuenta
    );
    assert!(como_api(&mut api, &barbero_a, &jornada).await.is_err());
    assert_eq!(como_api(&mut api, &dueno_a, &jornada).await.unwrap(), 1);
    assert_eq!(
        como_api(&mut api, &barbero_a, "DELETE FROM jornada")
            .await
            .unwrap(),
        0
    );

    let propio = pedir(&a, Some(a.con_cuenta), "pendiente", a.usuario_barbero);
    assert_eq!(como_api(&mut api, &barbero_a, &propio).await.unwrap(), 1);
    for prohibido in [
        pedir(&a, Some(a.con_cuenta), "aprobado", a.usuario_barbero),
        pedir(&a, Some(a.sin_cuenta), "pendiente", a.usuario_barbero),
        pedir(&a, None, "pendiente", a.usuario_barbero),
        pedir(&a, Some(a.con_cuenta), "pendiente", a.usuario_dueno),
    ] {
        assert!(
            como_api(&mut api, &barbero_a, &prohibido).await.is_err(),
            "{prohibido}"
        );
    }
    let registrado = pedir(&a, None, "aprobado", a.usuario_dueno);
    assert_eq!(como_api(&mut api, &dueno_a, &registrado).await.unwrap(), 1);

    let cambiar = |barbero: Uuid, estado: &str| {
        format!("UPDATE permiso SET estado = '{estado}' WHERE barbero_id = '{barbero}'")
    };
    assert!(
        como_api(&mut api, &barbero_a, &cambiar(a.con_cuenta, "aprobado"))
            .await
            .is_err()
    );
    assert_eq!(
        como_api(&mut api, &barbero_a, &cambiar(a.con_cuenta, "anulado"))
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        como_api(&mut api, &barbero_a, &cambiar(a.sin_cuenta, "anulado"))
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        como_api(&mut api, &dueno_a, &cambiar(a.con_cuenta, "aprobado"))
            .await
            .unwrap(),
        1
    );
    assert!(
        como_api(&mut api, &dueno_a, "DELETE FROM permiso")
            .await
            .is_err()
    );
}
