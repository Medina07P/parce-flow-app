//! «Mi corte» visto por la barbería: quién, y hasta cuándo.

use application::{Miembro, RepositorioCorte, RepositorioCuentas, TipoFoto};
use domain::{Fecha, Rol};
use infrastructure::postgres::{RepositorioPostgres, RepositorioPublico};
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
async fn la_ve_quien_atiende_mientras_toca(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let b = local(&admin, "b").await;
    let (_, cita) = atencion(&admin, &a, "confirmada", 1).await;
    let cliente = publico(&opciones).await;
    let cuenta = cliente.guardar("u1", "Leo", None, "1").await.unwrap();
    cliente
        .vincular("u1", cuenta.id, a.barberia, cita)
        .await
        .unwrap();
    cliente.cambiar_corte("u1", "Bajo", true).await.unwrap();
    cliente
        .agregar_foto("u1", cuenta.id, TipoFoto::Perfil, "x.jpg")
        .await
        .unwrap();
    let cuando = |intervalo: &str| {
        format!(
            "UPDATE cita SET periodo = tstzrange(now() + interval '{intervalo}',
                 now() + interval '{intervalo}' + interval '30 min') WHERE id = '{cita}'"
        )
    };
    let poner = |sql: String| {
        let admin = admin.clone();
        async move {
            sqlx::query(AssertSqlSafe(sql))
                .execute(&admin)
                .await
                .unwrap();
        }
    };
    poner(cuando("1 day")).await;

    let equipo = opciones
        .clone()
        .username("parce_app")
        .password("parce_app_local");
    let api = RepositorioPostgres::new(PgPool::connect_with(equipo).await.unwrap());
    let dueno = Miembro {
        usuario_id: a.usuario,
        barberia_id: a.barberia,
        rol: Rol::Dueno,
        hoy: Fecha::desde_iso("2026-12-31").unwrap(),
        minuto: 0,
    };
    let barbero = Miembro {
        rol: Rol::Barbero,
        ..dueno
    };
    let otro_barbero = Miembro {
        usuario_id: b.usuario,
        ..barbero
    };
    let otra_barberia = Miembro {
        barberia_id: b.barberia,
        usuario_id: b.usuario,
        ..dueno
    };
    for m in [&dueno, &barbero] {
        let corte = api.corte_de_cita(m, cita).await.unwrap().unwrap();
        assert_eq!((corte.nota.as_str(), corte.fotos.len()), ("Bajo", 1));
    }
    for m in [&otro_barbero, &otra_barberia] {
        assert!(api.corte_de_cita(m, cita).await.unwrap().is_none());
    }

    cliente.cambiar_corte("u1", "Bajo", false).await.unwrap();
    let apagado = api.corte_de_cita(&dueno, cita).await.unwrap();
    assert!(apagado.is_none(), "apagado");
    cliente.cambiar_corte("u1", "Bajo", true).await.unwrap();

    poner(format!(
        "UPDATE cita SET estado = 'cancelada', cancelada_por = 'dueno' WHERE id = '{cita}'"
    ))
    .await;
    let cancelada = api.corte_de_cita(&dueno, cita).await.unwrap();
    assert!(cancelada.is_none(), "cancelada");
    poner(format!(
        "UPDATE cita SET estado = 'completada', cancelada_por = NULL WHERE id = '{cita}'"
    ))
    .await;
    poner(cuando("-2 days")).await;
    let pasada = api.corte_de_cita(&dueno, cita).await.unwrap();
    assert!(pasada.is_none(), "ya pasó el día");
}
