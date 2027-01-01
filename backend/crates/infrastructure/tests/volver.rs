//! Lo que la base sabe de los recordatorios para volver (spec 18).

use application::{Miembro, RepositorioAvisos, RepositorioInvitar, RepositorioVolver};
use domain::{Fecha, Rol};
use infrastructure::postgres::{RepositorioPostgres, RepositorioPublico};
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use uuid::Uuid;

async fn id(pool: &PgPool, sentencia: String) -> Uuid {
    sqlx::query_scalar(AssertSqlSafe(sentencia))
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn cuantos(pool: &PgPool, tabla: &str) -> i64 {
    sqlx::query_scalar(AssertSqlSafe(format!("SELECT count(*) FROM {tabla}")))
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn hacer(pool: &PgPool, sentencia: String) {
    sqlx::raw_sql(AssertSqlSafe(sentencia))
        .execute(pool)
        .await
        .unwrap();
}

struct Caso {
    dueno: PgPool,
    repo: RepositorioPublico,
    barberia: Uuid,
    cliente: Uuid,
    /// La más reciente de las pasadas.
    cita: Uuid,
}

/// Tres citas cada 14 días, más una cancelada y una a la que no fue.
async fn preparar(opciones: PgConnectOptions) -> Caso {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let barberia = id(
        &dueno,
        "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
         VALUES ('el-corte', 'El Corte', 'America/Bogota', 'COP', current_date + 30) RETURNING id"
            .into(),
    )
    .await;
    let barbero = id(
        &dueno,
        format!(
            "WITH s AS (INSERT INTO sede (barberia_id, nombre) VALUES ('{barberia}', 'S') RETURNING id)
             INSERT INTO barbero (barberia_id, sede_id, nombre, color)
             SELECT '{barberia}', s.id, 'Santi', 0 FROM s RETURNING id"
        ),
    )
    .await;
    let cliente = id(
        &dueno,
        format!(
            "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
             VALUES ('{barberia}', 'Mateo', 'Gómez', '+573000000001') RETURNING id"
        ),
    )
    .await;
    let servicio = id(
        &dueno,
        format!(
            "INSERT INTO servicio (barberia_id, nombre, duracion_min, precio)
             VALUES ('{barberia}', 'Corte', 30, 20000) RETURNING id"
        ),
    )
    .await;
    let mut cita = Uuid::nil();
    for (hace, estado) in [
        (42, "completada"),
        (35, "cancelada"),
        (28, "reservada"),
        (21, "no_asistio"),
        (14, "confirmada"),
    ] {
        let nueva = id(
            &dueno,
            format!(
                "INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo,
                                   estado, precio, duracion_min, nombre, apellido, clave,
                                   autorizada_en, autorizacion_version)
                 VALUES ('{barberia}', '{barbero}', '{servicio}', '{cliente}',
                   tstzrange(now() - interval '{hace} days',
                             now() - interval '{hace} days' + interval '30 minutes'),
                   '{estado}', 20000, 30, 'Mateo', 'Gómez', gen_random_uuid(), now(), '1')
                 RETURNING id"
            ),
        )
        .await;
        hacer(
            &dueno,
            format!(
                "INSERT INTO cita_servicio
                   (barberia_id, cita_id, servicio_id, orden, precio, duracion_min)
                 VALUES ('{barberia}', '{nueva}', '{servicio}', 0, 20000, 30)"
            ),
        )
        .await;
        cita = nueva;
    }
    let publico = PgPool::connect_with(
        opciones
            .username("parce_publico")
            .password("parce_publico_local"),
    )
    .await
    .unwrap();
    Caso {
        dueno,
        repo: RepositorioPublico::new(publico),
        barberia,
        cliente,
        cita,
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn cuentan_solo_las_visitas(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let c = preparar(opciones).await;
    let e = c.repo.estado(c.barberia, c.cliente).await.unwrap().unwrap();
    assert_eq!(e.historial.visitas.len(), 3);
    assert!(!e.activo);
    assert_eq!(e.historial.proxima_fin, None);
    assert_eq!(
        c.repo.ficha(c.barberia, c.cita).await.unwrap(),
        Some(c.cliente)
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn la_barberia_apagada_manda(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let c = preparar(opciones).await;
    c.repo
        .guardar_permiso(c.barberia, c.cita, true, Some(3))
        .await
        .unwrap();
    let p = c
        .repo
        .preferencia(c.barberia, c.cita)
        .await
        .unwrap()
        .unwrap();
    assert!(p.ofrece && p.activo);
    assert_eq!(p.semanas, Some(3));
    hacer(&c.dueno, "UPDATE barberia SET volver_activo = false".into()).await;
    assert!(!c.repo.ofrece(c.barberia).await.unwrap());
    let e = c.repo.estado(c.barberia, c.cliente).await.unwrap().unwrap();
    assert!(!e.activo);
}

#[sqlx::test(migrations = "../../migrations")]
async fn los_envios_y_los_dispositivos(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let c = preparar(opciones).await;
    c.repo
        .guardar_permiso(c.barberia, c.cita, true, None)
        .await
        .unwrap();
    for token in ["celular-uno-123", "celular-dos-123"] {
        RepositorioAvisos::guardar(&c.repo, c.barberia, c.cita, token)
            .await
            .unwrap();
    }
    c.repo
        .marcar(c.barberia, c.cita, "celular-dos-123")
        .await
        .unwrap();
    let destinos = c.repo.destinos(c.barberia, c.cliente).await.unwrap();
    assert_eq!(destinos.len(), 1);
    assert_eq!(destinos[0].token, "celular-dos-123");
    assert_eq!(destinos[0].barbero, "santi");
    assert_eq!(destinos[0].servicios.len(), 1);

    let e = c.repo.estado(c.barberia, c.cliente).await.unwrap().unwrap();
    let ultima = *e.historial.visitas.iter().max().unwrap();
    for _ in 0..2 {
        c.repo
            .enviado(c.barberia, c.cliente, ultima, 1)
            .await
            .unwrap();
    }
    c.repo
        .programado(c.barberia, c.cliente, Some(1234))
        .await
        .unwrap();
    let e = c.repo.estado(c.barberia, c.cliente).await.unwrap().unwrap();
    assert_eq!(e.historial.enviados, vec![1]);
    assert!(e.historial.ultimo_envio.is_some());
    assert_eq!(e.programado, Some(1234));
    assert_eq!(cuantos(&c.dueno, "envio_volver").await, 1);

    // Otra barbería no ve esta ficha.
    let otra = c.repo.estado(Uuid::new_v4(), c.cliente).await.unwrap();
    assert!(otra.is_none());

    // Al anonimizar no queda nada.
    hacer(
        &c.dueno,
        format!(
            "UPDATE cita SET anonimizada_en = now(), cliente_id = NULL;
             DELETE FROM cliente WHERE id = '{}'",
            c.cliente
        ),
    )
    .await;
    assert_eq!(cuantos(&c.dueno, "envio_volver").await, 0);
    assert_eq!(cuantos(&c.dueno, "suscripcion_aviso").await, 0);
}

fn miembro(c: &Caso) -> Miembro {
    Miembro {
        usuario_id: Uuid::nil(),
        barberia_id: c.barberia,
        rol: Rol::Dueno,
        hoy: Fecha::desde_iso("2027-01-04").unwrap(),
        minuto: 600,
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_dueno_ve_escribe_y_apaga(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let c = preparar(opciones.clone()).await;
    let app = PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
        .await
        .unwrap();
    let panel = RepositorioPostgres::new(app);
    let m = miembro(&c);
    c.repo
        .guardar_permiso(c.barberia, c.cita, true, None)
        .await
        .unwrap();
    let usuario = id(
        &c.dueno,
        "INSERT INTO usuario (firebase_uid, correo) VALUES ('u', 'a@b.co') RETURNING id".into(),
    )
    .await;
    let m = Miembro {
        usuario_id: usuario,
        ..m
    };
    hacer(
        &c.dueno,
        format!(
            "INSERT INTO membresia (barberia_id, correo, usuario_id, rol)
             VALUES ('{}', 'a@b.co', '{usuario}', 'dueno')",
            c.barberia
        ),
    )
    .await;

    let d = panel.datos(&m).await.unwrap();
    assert!(d.activo);
    assert_eq!(d.clientes.len(), 1);
    assert_eq!(d.clientes[0].celular, "+573000000001");
    assert_eq!(d.clientes[0].cita, Some(c.cita));
    let ultima = *d.clientes[0].historial.visitas.iter().max().unwrap();

    panel
        .anotar_whatsapp(&m, c.cliente, ultima, 1)
        .await
        .unwrap();
    let d = panel.datos(&m).await.unwrap();
    assert_eq!(d.clientes[0].whatsapp, vec![1]);
    assert_eq!((d.avisos_mes, d.reservaron_mes), (1, 0));

    // El barbero no ve nada.
    let barbero = Miembro {
        rol: Rol::Barbero,
        ..m.clone()
    };
    assert!(panel.datos(&barbero).await.unwrap().clientes.is_empty());

    panel.encender(&m, false).await.unwrap();
    let d = panel.datos(&m).await.unwrap();
    assert!(!d.activo && d.clientes.is_empty());
    panel.encender(&m, true).await.unwrap();

    assert!(panel.apagar(&m, c.cliente).await.unwrap());
    assert!(panel.datos(&m).await.unwrap().clientes.is_empty());
}
