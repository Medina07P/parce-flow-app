//! Reportes de ingresos de punta a punta. PostgreSQL real.

use std::sync::Arc;

use application::{IdentidadExterna, Identidades, Reportes, TokenInvalido, VerificadorIdentidad};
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
const SANTI: &str = "santi@b.co";
const LUIS: &str = "luis@b.co";

/// El token de prueba es el correo.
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

async fn id(base: &PgPool, sentencia: String) -> Uuid {
    sqlx::query_scalar(AssertSqlSafe(sentencia))
        .fetch_one(base)
        .await
        .unwrap()
}

struct Prueba {
    app: Router,
    mia: String,
    ajena: String,
}

async fn preparar(opciones: PgConnectOptions) -> Prueba {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let mut barberias = Vec::new();
    for (slug, correo) in [("la-mia", ANA), ("la-ajena", LUIS)] {
        let barberia = id(
            &dueno,
            format!(
                "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
             VALUES ('{slug}', '{slug}', 'America/Bogota', 'COP', current_date + 7) RETURNING id"
            ),
        )
        .await;
        id(
            &dueno,
            format!(
                "INSERT INTO membresia (barberia_id, correo, rol)
             VALUES ('{barberia}', '{correo}', 'dueno') RETURNING id"
            ),
        )
        .await;
        barberias.push(barberia);
    }
    let mia = barberias[0];
    let sede = id(
        &dueno,
        format!("INSERT INTO sede (barberia_id, nombre) VALUES ('{mia}', 'P') RETURNING id"),
    )
    .await;
    let servicio = id(
        &dueno,
        format!(
            "INSERT INTO servicio (barberia_id, nombre, duracion_min, precio)
         VALUES ('{mia}', 'Corte', 30, 20000) RETURNING id"
        ),
    )
    .await;
    let cuenta = id(
        &dueno,
        format!(
            "INSERT INTO membresia (barberia_id, correo, rol)
         VALUES ('{mia}', '{SANTI}', 'barbero') RETURNING id"
        ),
    )
    .await;
    let mut fichas = Vec::new();
    for (i, (nombre, membresia)) in [
        ("Santiago", format!("'{cuenta}'")),
        ("Mateo", "NULL".to_owned()),
    ]
    .into_iter()
    .enumerate()
    {
        fichas.push(
            id(
                &dueno,
                format!(
                    "INSERT INTO barbero (barberia_id, sede_id, membresia_id, nombre, color)
                     VALUES ('{mia}', '{sede}', {membresia}, '{nombre}', {i}) RETURNING id"
                ),
            )
            .await,
        );
    }
    let (santiago, mateo) = (fichas[0], fichas[1]);
    let cliente = id(
        &dueno,
        format!(
            "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
             VALUES ('{mia}', 'Camila', 'Pérez', '+573000000000') RETURNING id"
        ),
    )
    .await;
    // (ficha, inicio en Bogotá, estado, precio)
    for (i, (ficha, inicio, estado, precio)) in [
        (santiago, "2020-01-08 10:00", "completada", 30_000),
        // Domingo casi a medianoche: en UTC ya es lunes.
        (santiago, "2020-01-12 23:30", "completada", 10_000),
        (santiago, "2020-01-01 10:00", "completada", 20_000),
        (santiago, "2020-01-09 10:00", "cancelada", 99_000),
        (santiago, "2020-01-09 11:00", "no_asistio", 99_000),
        (mateo, "2020-01-07 10:00", "completada", 50_000),
        // Semana anterior a la de todas: no debe sumar.
        (mateo, "2019-12-29 10:00", "completada", 77_000),
    ]
    .into_iter()
    .enumerate()
    {
        sqlx::query(AssertSqlSafe(format!(
            "INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo, estado,
                 precio, duracion_min, nombre, apellido, nota, clave, autorizacion_version)
             VALUES ('{mia}', '{ficha}', '{servicio}', '{cliente}',
                 tstzrange('{inicio}-05', '{inicio}-05'::timestamptz + interval '20 min'),
                 '{estado}', {precio}, 20, 'C{i}', 'P', '', gen_random_uuid(), 'v')"
        )))
        .execute(&dueno)
        .await
        .unwrap();
    }
    let api = PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
        .await
        .unwrap();
    let identidades = Arc::new(Identidades::new(
        Arc::new(Verificador),
        Arc::new(RepositorioPostgres::new(api.clone())),
        Arc::new(RelojSistema),
    ));
    let reportes = Reportes::new(identidades, Arc::new(RepositorioPostgres::new(api)));
    Prueba {
        app: api::reportes(Arc::new(reportes)),
        mia: format!("/v1/barberias/{mia}"),
        ajena: format!("/v1/barberias/{}", barberias[1]),
    }
}

impl Prueba {
    async fn pedir(
        &self,
        metodo: Method,
        quien: &str,
        ruta: &str,
        cuerpo: Value,
    ) -> (StatusCode, Value) {
        let peticion = Request::builder()
            .method(metodo)
            .uri(ruta)
            .header(header::AUTHORIZATION, format!("Bearer {quien}"))
            .header(header::CONTENT_TYPE, "application/json")
            .header("idempotency-key", Uuid::new_v4().to_string())
            .body(Body::from(cuerpo.to_string()))
            .unwrap();
        let respuesta = self.app.clone().oneshot(peticion).await.unwrap();
        let estado = respuesta.status();
        let bytes = respuesta.into_body().collect().await.unwrap().to_bytes();
        (
            estado,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn ver(&self, quien: &str, ruta: &str) -> (StatusCode, Value) {
        self.pedir(Method::GET, quien, ruta, Value::Null).await
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_dueno_ve_el_total_y_cada_barbero(_: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let (estado, r) = p
        .ver(
            ANA,
            &format!("{}/reportes?periodo=semana&fecha=2020-01-08", p.mia),
        )
        .await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(
        (&r["desde"], &r["hasta"]),
        (&json!("2020-01-06"), &json!("2020-01-12"))
    );
    assert_eq!(r["en_curso"], false);
    // 30 + 10 + 50 contra los 20 del 1 de enero.
    assert_eq!(
        r["total"],
        json!({ "total": 90_000, "citas": 3, "variacion": 350 })
    );
    assert_eq!(r["barberos"][0]["nombre"], "Mateo");
    assert_eq!(
        r["barberos"][0]["cifras"],
        json!({ "total": 50_000, "citas": 1 })
    );
    assert_eq!(
        r["barberos"][1]["cifras"],
        json!({ "total": 40_000, "citas": 2, "variacion": 100 })
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_barbero_solo_ve_lo_suyo(_: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let ruta = format!("{}/reportes?periodo=semana&fecha=2020-01-08", p.mia);
    let (estado, r) = p.ver(SANTI, &ruta).await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(
        r["total"],
        json!({ "total": 40_000, "citas": 2, "variacion": 100 })
    );
    assert_eq!(r["barberos"], json!([]));

    let ajena = format!("{}/reportes", p.ajena);
    assert_eq!(p.ver(SANTI, &ajena).await.0, StatusCode::NOT_FOUND);
    for mala in ["periodo=anio", "fecha=ayer"] {
        let ruta = format!("{}/reportes?{mala}", p.mia);
        assert_eq!(
            p.ver(ANA, &ruta).await.0,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{mala}"
        );
    }
}
