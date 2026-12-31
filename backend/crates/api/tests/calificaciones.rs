//! Calificaciones del equipo de punta a punta, con PostgreSQL real y el rol de la API.

use std::sync::Arc;

use application::{
    Calificaciones, IdentidadExterna, Identidades, TokenInvalido, VerificadorIdentidad,
};
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use infrastructure::postgres::RepositorioPostgres;
use infrastructure::reloj::RelojSistema;
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use tower::ServiceExt;
use uuid::Uuid;

const ANA: &str = "ana@b.co";
const LUIS: &str = "luis@b.co";
const SANTI: &str = "santi@b.co";

struct Verificador;

#[async_trait]
impl VerificadorIdentidad for Verificador {
    async fn verificar(&self, token: &str) -> Result<IdentidadExterna, TokenInvalido> {
        Ok(IdentidadExterna {
            uid: token.into(),
            correo: token.into(),
            nombre: String::new(),
            correo_verificado: true,
        })
    }
}

async fn id(pool: &PgPool, sentencia: String) -> Uuid {
    sqlx::query_scalar(AssertSqlSafe(sentencia))
        .fetch_one(pool)
        .await
        .unwrap()
}

struct Prueba {
    app: Router,
    ruta: String,
    dueno: PgPool,
    /// La cita calificada del barbero con acceso y la del otro.
    suya: Uuid,
    ajena: Uuid,
}

async fn preparar(opciones: PgConnectOptions) -> Prueba {
    let pool = PgPool::connect_with(opciones.clone()).await.unwrap();
    let mut barberia = Uuid::nil();
    for (slug, dueno) in [("la-otra", LUIS), ("el-corte", ANA)] {
        barberia = id(
            &pool,
            format!(
                "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
                 VALUES ('{slug}', '{slug}', 'America/Bogota', 'COP', current_date + 7)
                 RETURNING id"
            ),
        )
        .await;
        sqlx::raw_sql(AssertSqlSafe(format!(
            "INSERT INTO membresia (barberia_id, correo, rol)
             VALUES ('{barberia}', '{dueno}', 'dueno')"
        )))
        .execute(&pool)
        .await
        .unwrap();
    }
    let membresia = id(
        &pool,
        format!(
            "INSERT INTO membresia (barberia_id, correo, rol)
             VALUES ('{barberia}', '{SANTI}', 'barbero') RETURNING id"
        ),
    )
    .await;
    let sede = id(
        &pool,
        format!("INSERT INTO sede (barberia_id, nombre) VALUES ('{barberia}', 'S') RETURNING id"),
    )
    .await;
    let servicio = id(
        &pool,
        format!(
            "INSERT INTO servicio (barberia_id, nombre, duracion_min, precio)
             VALUES ('{barberia}', 'Corte', 30, 1000) RETURNING id"
        ),
    )
    .await;
    let mut citas = Vec::new();
    for (nombre, acceso, estrellas, hora) in [
        ("Santi", format!("'{membresia}'"), 5, 10),
        ("Julián", "NULL".to_owned(), 2, 12),
    ] {
        let barbero = id(
            &pool,
            format!(
                "INSERT INTO barbero (barberia_id, sede_id, membresia_id, nombre, color,
                                      identificador)
                 VALUES ('{barberia}', '{sede}', {acceso}, '{nombre}', 0, 'b-{hora}') RETURNING id"
            ),
        )
        .await;
        let cita = id(
            &pool,
            format!(
                "INSERT INTO cita (barberia_id, barbero_id, servicio_id, periodo, estado, precio,
                                   duracion_min, nombre, apellido, clave)
                 VALUES ('{barberia}', '{barbero}', '{servicio}',
                         tstzrange('2026-12-01 {hora}:00-05', '2026-12-01 {hora}:30-05'),
                         'completada', 1000, 30, 'Ana', 'Ruiz', gen_random_uuid())
                 RETURNING id"
            ),
        )
        .await;
        sqlx::raw_sql(AssertSqlSafe(format!(
            "INSERT INTO calificacion (cita_id, barberia_id, barbero_id, estrellas, nombre,
                                       comentario)
             VALUES ('{cita}', '{barberia}', '{barbero}', {estrellas}, 'Ana', 'Bien')"
        )))
        .execute(&pool)
        .await
        .unwrap();
        citas.push(cita);
    }
    let api = PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
        .await
        .unwrap();
    let identidades = Arc::new(Identidades::new(
        Arc::new(Verificador),
        Arc::new(RepositorioPostgres::new(api.clone())),
        Arc::new(RelojSistema),
    ));
    let casos = Calificaciones::new(identidades, Arc::new(RepositorioPostgres::new(api)));
    Prueba {
        app: api::calificaciones(Arc::new(casos)),
        ruta: format!("/v1/barberias/{barberia}/calificaciones"),
        dueno: pool,
        suya: citas[0],
        ajena: citas[1],
    }
}

async fn responder(app: &Router, peticion: Request<Body>) -> (StatusCode, Value) {
    let respuesta = app.clone().oneshot(peticion).await.unwrap();
    let estado = respuesta.status();
    let cuerpo = respuesta.into_body().collect().await.unwrap().to_bytes();
    (
        estado,
        serde_json::from_slice(&cuerpo).unwrap_or(Value::Null),
    )
}

async fn pedir(
    app: &Router,
    metodo: Method,
    ruta: &str,
    token: &str,
    cuerpo: Body,
) -> (StatusCode, Value) {
    let peticion = Request::builder()
        .method(metodo)
        .uri(ruta)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(cuerpo)
        .unwrap();
    responder(app, peticion).await
}

#[sqlx::test(migrations = "../../migrations")]
async fn cada_quien_ve_lo_suyo_y_solo_el_dueno_oculta(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    let (estado, todas) = pedir(&p.app, Method::GET, &p.ruta, ANA, Body::empty()).await;
    assert_eq!(estado, StatusCode::OK, "{todas}");
    assert_eq!(todas["total"], 2);
    assert_eq!(todas["promedio"], 3.5);
    assert_eq!(todas["hay_mas"], false);
    assert_eq!(todas["lista"][0]["fecha"], "2026-12-01");

    let (_, suyas) = pedir(&p.app, Method::GET, &p.ruta, SANTI, Body::empty()).await;
    assert_eq!(suyas["total"], 1);
    assert_eq!(suyas["lista"][0]["barbero"], "Santi");
    let barbero = suyas["lista"][0]["barbero_id"].as_str().unwrap();
    let filtrada = format!("{}?barbero={barbero}", p.ruta);
    let (_, lista) = pedir(&p.app, Method::GET, &filtrada, ANA, Body::empty()).await;
    assert_eq!(lista["total"], 1);
    assert_eq!(lista["promedio"], 5.0);

    let cambiar = |cita: Uuid, token: &'static str, oculta: bool| {
        let ruta = format!("{}/{cita}", p.ruta);
        let app = p.app.clone();
        async move {
            let cuerpo = Body::from(json!({ "oculta": oculta }).to_string());
            pedir(&app, Method::PATCH, &ruta, token, cuerpo).await.0
        }
    };
    assert_eq!(cambiar(p.suya, SANTI, true).await, StatusCode::FORBIDDEN);
    assert_eq!(cambiar(p.suya, LUIS, true).await, StatusCode::NOT_FOUND);
    assert_eq!(
        cambiar(Uuid::new_v4(), ANA, true).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(cambiar(p.ajena, ANA, true).await, StatusCode::NO_CONTENT);
    let (_, despues) = pedir(&p.app, Method::GET, &p.ruta, ANA, Body::empty()).await;
    assert_eq!(despues["promedio"], 3.5);
    let ocultas: Vec<bool> = despues["lista"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["oculta"].as_bool().unwrap())
        .collect();
    assert_eq!(ocultas.iter().filter(|o| **o).count(), 1);
    let quien: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM calificacion k JOIN usuario u ON u.id = k.oculta_por
         WHERE u.correo = 'ana@b.co'",
    )
    .fetch_one(&p.dueno)
    .await
    .unwrap();
    assert_eq!(quien, 1);
    assert_eq!(cambiar(p.ajena, ANA, false).await, StatusCode::NO_CONTENT);
    let acciones: Vec<String> = sqlx::query_scalar(
        "SELECT accion FROM auditoria WHERE accion LIKE 'calificacion%' ORDER BY accion",
    )
    .fetch_all(&p.dueno)
    .await
    .unwrap();
    assert_eq!(acciones, ["calificacion_mostrada", "calificacion_oculta"]);
}
