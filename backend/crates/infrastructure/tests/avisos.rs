//! El repositorio de los avisos, con PostgreSQL y el rol público.

use application::{Miembro, RepositorioAvisos, RepositorioAvisosEquipo};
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

/// Una cita confirmada el 1 de enero de 2030 a las 15:00 de Bogotá.
async fn sembrar(pool: &PgPool) -> (Uuid, Uuid) {
    let barberia = id(
        pool,
        "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
         VALUES ('a', 'El Corte', 'America/Bogota', 'COP', current_date) RETURNING id"
            .into(),
    )
    .await;
    let cita = id(
        pool,
        format!(
            "WITH sede AS (INSERT INTO sede (barberia_id, nombre) VALUES ('{barberia}', 'S') RETURNING id),
             b AS (INSERT INTO barbero (barberia_id, sede_id, nombre, color)
                 SELECT '{barberia}', sede.id, 'Santi', 0 FROM sede RETURNING id),
             s AS (INSERT INTO servicio (barberia_id, nombre, duracion_min, precio)
                 VALUES ('{barberia}', 'Corte', 30, 1000) RETURNING id),
             c AS (INSERT INTO cliente (barberia_id, nombre, apellido, celular)
                 VALUES ('{barberia}', 'Mateo', 'Gómez', '+573000000000') RETURNING id)
             INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo, estado,
                               precio, duracion_min, nombre, apellido, clave, autorizada_en, autorizacion_version)
             SELECT '{barberia}', b.id, s.id, c.id,
               tstzrange('2030-01-01 20:00Z', '2030-01-01 20:30Z'), 'confirmada',
               1000, 30, 'Mateo', 'Gómez', gen_random_uuid(), now(), '1' FROM b, s, c RETURNING id"
        ),
    )
    .await;
    (barberia, cita)
}

#[sqlx::test(migrations = "../../migrations")]
async fn guarda_hasta_tres_y_anota_lo_recordado(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let (barberia, cita) = sembrar(&admin).await;
    let publico = PgPool::connect_with(
        opciones
            .username("parce_publico")
            .password("parce_publico_local"),
    )
    .await
    .unwrap();
    let repo = RepositorioPublico::new(publico);

    let datos = repo.cita(barberia, cita).await.unwrap().unwrap();
    assert_eq!(
        (
            datos.barberia.as_str(),
            datos.minuto,
            datos.inicio,
            datos.plazo_h
        ),
        ("El Corte", 900, 1_893_528_000, 2)
    );
    assert!(datos.en_pie && !datos.asiste);
    assert_eq!(datos.fecha.to_string(), "2030-01-01");
    assert!(repo.cita(barberia, barberia).await.unwrap().is_none());

    for token in ["uno", "uno", "dos", "tres", "cuatro"] {
        repo.guardar(barberia, cita, token).await.unwrap();
    }
    let tokens = |lista: Vec<application::Suscrito>| {
        let mut t: Vec<String> = lista.into_iter().map(|s| s.token).collect();
        t.sort();
        t
    };
    assert_eq!(
        tokens(repo.suscritos(barberia, cita).await.unwrap()),
        ["cuatro", "dos", "tres"]
    );

    repo.recordado(barberia, cita, "dos", 5).await.unwrap();
    let lista = repo.suscritos(barberia, cita).await.unwrap();
    let dos = lista.iter().find(|s| s.token == "dos").unwrap();
    assert_eq!(dos.recordado_de, Some(5));

    repo.quitar(barberia, cita, "dos").await.unwrap();
    assert_eq!(
        tokens(repo.suscritos(barberia, cita).await.unwrap()),
        ["cuatro", "tres"]
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_equipo_guarda_hasta_cinco_y_el_publico_sabe_a_quien_avisar(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let (barberia, cita) = sembrar(&admin).await;
    let usuario = id(
        &admin,
        format!(
            "WITH u AS (INSERT INTO usuario (correo, firebase_uid, nombre)
                 VALUES ('d@a.co', 'd', '') RETURNING id)
             INSERT INTO membresia (barberia_id, correo, rol, usuario_id)
             SELECT '{barberia}', 'd@a.co', 'dueno', id FROM u RETURNING usuario_id"
        ),
    )
    .await;
    let m = Miembro {
        usuario_id: usuario,
        barberia_id: barberia,
        rol: Rol::Dueno,
        hoy: Fecha::desde_iso("2030-01-01").unwrap(),
        minuto: 0,
    };
    let como = |rol: &str| {
        PgPool::connect_with(
            opciones
                .clone()
                .username(rol)
                .password(&format!("{rol}_local")),
        )
    };
    let equipo = RepositorioPostgres::new(como("parce_app").await.unwrap());
    let publico = RepositorioPublico::new(como("parce_publico").await.unwrap());
    publico
        .guardar(barberia, cita, "del-cliente")
        .await
        .unwrap();

    for token in ["1", "1", "2", "3", "4", "5", "6"] {
        equipo.guardar_dispositivo(&m, token).await.unwrap();
    }
    equipo.quitar_dispositivo(&m, "3").await.unwrap();

    let lista = publico.equipo(barberia, cita, None, None).await.unwrap();
    let tokens: Vec<&str> = lista.iter().map(|d| d.token.as_str()).collect();
    assert_eq!(tokens, ["2", "4", "5", "6"]);
    assert_eq!(
        (
            lista[0].nombre.as_str(),
            lista[0].servicio.as_str(),
            lista[0].minuto,
            lista[0].slug.as_str()
        ),
        ("Mateo", "Corte", 900, "a")
    );
    assert_eq!(lista[0].fecha.to_string(), "2030-01-01");
    assert!(
        publico
            .equipo(barberia, cita, Some(usuario), None)
            .await
            .unwrap()
            .is_empty()
    );

    publico.olvidar_equipo(barberia, cita, "2").await.unwrap();
    publico
        .olvidar_equipo(barberia, cita, "del-cliente")
        .await
        .unwrap();
    assert_eq!(
        publico
            .equipo(barberia, cita, None, None)
            .await
            .unwrap()
            .len(),
        3
    );
    assert_eq!(publico.suscritos(barberia, cita).await.unwrap().len(), 1);

    // Santi tiene acceso y un dispositivo; la cita pasa a Nico.
    let santi: Uuid = id(&admin, "SELECT id FROM barbero".into()).await;
    sqlx::raw_sql(AssertSqlSafe(format!(
        "WITH u AS (INSERT INTO usuario (correo, firebase_uid, nombre)
             VALUES ('s@a.co', 's', '') RETURNING id),
         m AS (INSERT INTO membresia (barberia_id, correo, rol, usuario_id)
             SELECT '{barberia}', 's@a.co', 'barbero', id FROM u RETURNING id, usuario_id),
         d AS (INSERT INTO suscripcion_aviso (barberia_id, usuario_id, token)
             SELECT '{barberia}', usuario_id, 'de-santi' FROM m)
         UPDATE barbero SET membresia_id = m.id FROM m WHERE barbero.id = '{santi}';
         WITH nico AS (INSERT INTO barbero (barberia_id, sede_id, nombre, color)
             SELECT '{barberia}', id, 'Nico', 1 FROM sede RETURNING id)
         UPDATE cita SET barbero_id = nico.id FROM nico;"
    )))
    .execute(&admin)
    .await
    .unwrap();
    let cuantos =
        |lista: Vec<application::AlEquipo>| lista.iter().filter(|d| d.token == "de-santi").count();
    let sin = publico.equipo(barberia, cita, None, None).await.unwrap();
    assert_eq!((sin.len(), cuantos(sin)), (3, 0));
    let con = publico
        .equipo(barberia, cita, None, Some(santi))
        .await
        .unwrap();
    assert_eq!((con.len(), cuantos(con)), (4, 1));
}
