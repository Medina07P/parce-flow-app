//! El repositorio de los avisos, con PostgreSQL y el rol público.

use application::RepositorioAvisos;
use infrastructure::postgres::RepositorioPublico;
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
