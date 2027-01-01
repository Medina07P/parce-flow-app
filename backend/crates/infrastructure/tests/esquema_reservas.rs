//! RLS y permisos por columna de las reservas, con el rol público y el de la API.

use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection, Executor, PgConnection};
use uuid::Uuid;

/// Ejecuta una sentencia con su contexto en una transacción que se descarta.
async fn como(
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

/// Una barbería con un barbero, un servicio, un permiso, un cliente y una cita.
struct Local {
    barberia: Uuid,
    barbero: Uuid,
    servicio: Uuid,
    cliente: Uuid,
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
        format!("INSERT INTO sede (barberia_id, nombre) VALUES ('{barberia}', 'P') RETURNING id"),
    )
    .await;
    let barbero = id(
        dueno,
        format!(
            "INSERT INTO barbero (barberia_id, sede_id, nombre, color)
             VALUES ('{barberia}', '{sede}', 'Santi', 0) RETURNING id"
        ),
    )
    .await;
    let servicio = id(
        dueno,
        format!(
            "INSERT INTO servicio (barberia_id, nombre, duracion_min, precio)
             VALUES ('{barberia}', 'Corte', 30, 20000) RETURNING id"
        ),
    )
    .await;
    let usuario = id(
        dueno,
        format!("INSERT INTO usuario (correo) VALUES ('d@{slug}.co') RETURNING id"),
    )
    .await;
    id(
        dueno,
        format!(
            "INSERT INTO permiso (barberia_id, barbero_id, desde, hasta, motivo, estado, solicitado_por)
             VALUES ('{barberia}', '{barbero}', current_date, current_date, 'viaje', 'aprobado', '{usuario}')
             RETURNING id"
        ),
    )
    .await;
    let cliente = id(
        dueno,
        format!(
            "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
             VALUES ('{barberia}', 'Camila', 'Rojas', '+573000000000') RETURNING id"
        ),
    )
    .await;
    let local = Local {
        barberia,
        barbero,
        servicio,
        cliente,
    };
    id(
        dueno,
        format!(
            "{} RETURNING id",
            cita(&local, "10:00", "10:30", "confirmada")
        ),
    )
    .await;
    local
}

/// El 28 de diciembre de 2026, entre dos horas en UTC.
fn cita(l: &Local, desde: &str, hasta: &str, estado: &str) -> String {
    format!(
        "INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo, estado,
                           precio, duracion_min, nombre, apellido, clave, autorizacion_version)
         VALUES ('{}', '{}', '{}', '{}',
                 tstzrange('2026-12-28 {desde}Z', '2026-12-28 {hasta}Z'), '{estado}',
                 20000, 30, 'Camila', 'Rojas', gen_random_uuid(), 'v1')",
        l.barberia, l.barbero, l.servicio, l.cliente
    )
}

async fn publico(opciones: &PgConnectOptions) -> PgConnection {
    let opciones = opciones
        .clone()
        .username("parce_publico")
        .password("parce_publico_local");
    PgConnection::connect_with(&opciones).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_publico_solo_ve_la_barberia_que_abre(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = sembrar(&dueno, "a").await;
    let b = sembrar(&dueno, "b").await;
    let mut c = publico(&opciones).await;
    let nada: [(&str, String); 0] = [];
    let por_slug = [("app.slug", "a".to_owned())];
    let en_a = [("app.barberia_id", a.barberia.to_string())];
    let tablas = [
        "servicio",
        "barbero",
        "barbero_servicio",
        "jornada",
        "cita",
        "cliente",
    ];

    let barberias = "SELECT id FROM barberia";
    assert_eq!(como(&mut c, &nada, barberias).await.unwrap(), 0);
    assert_eq!(como(&mut c, &por_slug, barberias).await.unwrap(), 1);
    for tabla in tablas {
        let todo = format!("SELECT barberia_id FROM {tabla}");
        assert_eq!(como(&mut c, &nada, &todo).await.unwrap(), 0, "{tabla}");
        let ajeno = format!(
            "SELECT barberia_id FROM {tabla} WHERE barberia_id = '{}'",
            b.barberia
        );
        assert_eq!(como(&mut c, &en_a, &ajeno).await.unwrap(), 0, "{tabla}");
    }
    for tabla in ["servicio", "barbero", "cita", "cliente"] {
        let todo = format!("SELECT barberia_id FROM {tabla}");
        assert_eq!(como(&mut c, &en_a, &todo).await.unwrap(), 1, "{tabla}");
    }
    let permisos = "SELECT desde FROM permiso";
    assert_eq!(como(&mut c, &en_a, permisos).await.unwrap(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_publico_no_lee_datos_privados_ni_modifica(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = sembrar(&dueno, "a").await;
    let b = sembrar(&dueno, "b").await;
    let mut c = publico(&opciones).await;
    let en_a = [("app.barberia_id", a.barberia.to_string())];

    let prohibidas = [
        "SELECT motivo FROM permiso",
        "SELECT respuesta FROM permiso",
        "SELECT correo FROM membresia",
        "SELECT * FROM usuario",
        "SELECT * FROM pago",
        "SELECT * FROM auditoria",
        "SELECT nombre FROM cliente",
        "SELECT apellido FROM cita",
        "SELECT nota FROM cita",
        "UPDATE cita SET precio = 0",
        "UPDATE cita SET duracion_min = 60",
        "UPDATE cita SET servicio_id = servicio_id",
        "UPDATE cita SET cliente_id = cliente_id",
        "UPDATE cita SET movida = false",
        "DELETE FROM cita",
        "UPDATE cliente SET celular = '+573111111111'",
        "UPDATE barberia SET nombre = 'x'",
    ];
    for sentencia in prohibidas {
        let error = como(&mut c, &en_a, sentencia).await.unwrap_err();
        assert!(
            error.to_string().contains("permission denied")
                || error.to_string().contains("permiso denegado"),
            "{sentencia}: {error}"
        );
    }

    let cliente = |barberia: Uuid| {
        format!(
            "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
             VALUES ('{barberia}', 'N', 'A', '+573222222222')"
        )
    };
    assert_eq!(como(&mut c, &en_a, &cliente(a.barberia)).await.unwrap(), 1);
    assert!(como(&mut c, &en_a, &cliente(b.barberia)).await.is_err());
    let propia = cita(&a, "11:00", "11:30", "reservada");
    assert_eq!(como(&mut c, &en_a, &propia).await.unwrap(), 1);
    let ajena = cita(&b, "11:00", "11:30", "reservada");
    assert!(como(&mut c, &en_a, &ajena).await.is_err());
    let cancelada = cita(&a, "12:00", "12:30", "cancelada");
    assert!(como(&mut c, &en_a, &cancelada).await.is_err());

    let auditar = |accion: &str| {
        format!(
            "INSERT INTO auditoria (barberia_id, accion) VALUES ('{}', '{accion}')",
            a.barberia
        )
    };
    assert_eq!(
        como(&mut c, &en_a, &auditar("cita_creada")).await.unwrap(),
        1
    );
    assert!(como(&mut c, &en_a, &auditar("otra")).await.is_err());
}

#[sqlx::test(migrations = "../../migrations")]
async fn dos_citas_activas_de_un_barbero_no_se_cruzan(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let dueno = PgPool::connect_with(opciones).await.unwrap();
    let a = sembrar(&dueno, "a").await;
    let meter = |sentencia: String| {
        let dueno = dueno.clone();
        async move {
            sqlx::raw_sql(AssertSqlSafe(sentencia))
                .execute(&dueno)
                .await
        }
    };
    let error = meter(cita(&a, "10:15", "10:45", "reservada"))
        .await
        .unwrap_err();
    assert!(error.to_string().contains("cita_sin_cruce"), "{error}");
    meter(cita(&a, "10:15", "10:45", "cancelada"))
        .await
        .unwrap();
    // Pegada a la anterior: no se cruza.
    meter(cita(&a, "10:30", "11:00", "reservada"))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_publico_solo_cambia_la_cita_de_su_enlace(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = sembrar(&dueno, "a").await;
    let otra = id(
        &dueno,
        format!("{} RETURNING id", cita(&a, "11:00", "11:30", "confirmada")),
    )
    .await;
    let mut c = publico(&opciones).await;
    let sin_cita = [("app.barberia_id", a.barberia.to_string())];
    let con_cita = [
        ("app.barberia_id", a.barberia.to_string()),
        ("app.cita", otra.to_string()),
    ];
    let cancelar = "UPDATE cita SET estado = 'cancelada', cancelada_por = 'cliente'";
    assert_eq!(como(&mut c, &sin_cita, cancelar).await.unwrap(), 0);
    assert_eq!(como(&mut c, &con_cita, cancelar).await.unwrap(), 1);
    let asistir = "UPDATE cita SET asistencia_en = now()";
    assert_eq!(como(&mut c, &con_cita, asistir).await.unwrap(), 1);
    // La hora y el barbero, solo de la cita del código (spec 21, §3).
    let mover = "UPDATE cita SET periodo = periodo, barbero_id = barbero_id";
    assert_eq!(como(&mut c, &sin_cita, mover).await.unwrap(), 0);
    assert_eq!(como(&mut c, &con_cita, mover).await.unwrap(), 1);
    for prohibida in [
        "UPDATE cita SET estado = 'completada'",
        "UPDATE cita SET estado = 'cancelada', cancelada_por = 'dueno'",
    ] {
        assert!(
            como(&mut c, &con_cita, prohibida).await.is_err(),
            "{prohibida}"
        );
    }
    let auditar = format!(
        "INSERT INTO auditoria (barberia_id, accion) VALUES ('{}', 'cita_cancelada')",
        a.barberia
    );
    assert_eq!(como(&mut c, &con_cita, &auditar).await.unwrap(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn mover_o_cancelar_borra_la_asistencia(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let dueno = PgPool::connect_with(opciones).await.unwrap();
    sembrar(&dueno, "a").await;
    let poner = "UPDATE cita SET asistencia_en = now()";
    let leer = |que: &str| format!("SELECT {que} FROM cita");
    let asiste = leer("asistencia_en IS NOT NULL");
    for (cambio, movida) in [
        (
            "UPDATE cita SET periodo = tstzrange('2026-12-28 14:00Z', '2026-12-28 14:30Z')",
            true,
        ),
        ("UPDATE cita SET estado = 'cancelada'", false),
    ] {
        sqlx::query("UPDATE cita SET movida = false, estado = 'confirmada'")
            .execute(&dueno)
            .await
            .unwrap();
        sqlx::query(poner).execute(&dueno).await.unwrap();
        sqlx::query(cambio).execute(&dueno).await.unwrap();
        let quedo: bool = sqlx::query_scalar(AssertSqlSafe(asiste.clone()))
            .fetch_one(&dueno)
            .await
            .unwrap();
        assert!(!quedo, "{cambio}");
        let cambio_de_hora: bool = sqlx::query_scalar(AssertSqlSafe(leer("movida")))
            .fetch_one(&dueno)
            .await
            .unwrap();
        assert_eq!(cambio_de_hora, movida, "{cambio}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn los_servicios_de_una_cita(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = sembrar(&dueno, "a").await;
    let b = sembrar(&dueno, "b").await;
    let cita_a = id(
        &dueno,
        format!("SELECT id FROM cita WHERE barberia_id = '{}'", a.barberia),
    )
    .await;
    let nombres = format!("SELECT servicios_de_cita('{cita_a}')");
    let leer = async |dueno: &PgPool| -> String {
        sqlx::query_scalar(AssertSqlSafe(nombres.clone()))
            .fetch_one(dueno)
            .await
            .unwrap()
    };
    assert_eq!(leer(&dueno).await, "Corte", "sin filas, el de la cita");
    let barba = id(
        &dueno,
        format!(
            "INSERT INTO servicio (barberia_id, nombre, duracion_min, precio)
             VALUES ('{}', 'Barba', 15, 10000) RETURNING id",
            a.barberia
        ),
    )
    .await;
    let fila = |servicio: Uuid, orden: i32| {
        format!(
            "INSERT INTO cita_servicio (barberia_id, cita_id, servicio_id, orden, precio, duracion_min)
             VALUES ('{}', '{cita_a}', '{servicio}', {orden}, 1, 15)",
            a.barberia
        )
    };
    // El público solo escribe las filas de una cita que acaba de crear.
    let mut c = publico(&opciones).await;
    let en_a = [("app.barberia_id", a.barberia.to_string())];
    assert!(como(&mut c, &en_a, &fila(barba, 1)).await.is_err());
    for (servicio, orden) in [(barba, 1), (a.servicio, 0)] {
        sqlx::query(AssertSqlSafe(fila(servicio, orden)))
            .execute(&dueno)
            .await
            .unwrap();
    }
    assert_eq!(leer(&dueno).await, "Corte + Barba");
    let contar = "SELECT cita_id FROM cita_servicio";
    let todo = "SELECT comision FROM cita_servicio";
    assert!(como(&mut c, &en_a, todo).await.is_err(), "sin comisiones");
    assert_eq!(como(&mut c, &en_a, contar).await.unwrap(), 2);
    let en_b = [("app.barberia_id", b.barberia.to_string())];
    assert_eq!(como(&mut c, &en_b, contar).await.unwrap(), 0, "aislamiento");
    for prohibida in [
        "UPDATE cita_servicio SET precio = 0",
        "DELETE FROM cita_servicio",
    ] {
        assert!(como(&mut c, &en_a, prohibida).await.is_err(), "{prohibida}");
    }
}
