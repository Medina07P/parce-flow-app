//! «Mi página» de punta a punta, con PostgreSQL real y el rol de la API.

use std::sync::Arc;

use application::{
    IdentidadExterna, Identidades, PaginaLocal, TokenInvalido, VerificadorIdentidad,
};
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use infrastructure::disco::AlmacenEnDisco;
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
const JPEG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 1, 2, 3];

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

async fn preparar(opciones: PgConnectOptions) -> (Router, String) {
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
    sqlx::raw_sql(AssertSqlSafe(format!(
        "INSERT INTO membresia (barberia_id, correo, rol)
         VALUES ('{barberia}', '{SANTI}', 'barbero')"
    )))
    .execute(&pool)
    .await
    .unwrap();
    let api = PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
        .await
        .unwrap();
    let identidades = Arc::new(Identidades::new(
        Arc::new(Verificador),
        Arc::new(RepositorioPostgres::new(api.clone())),
        Arc::new(RelojSistema),
    ));
    let carpeta = std::env::temp_dir().join(format!("parce-pagina-{}", Uuid::new_v4()));
    let casos = PaginaLocal::new(
        identidades,
        Arc::new(RepositorioPostgres::new(api)),
        Arc::new(AlmacenEnDisco::new(carpeta)),
    );
    let app = api::pagina(Arc::new(casos));
    (app, format!("/v1/barberias/{barberia}/pagina"))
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

fn datos() -> Value {
    json!({
        "descripcion": "Sin afán.", "direccion": "Calle 5", "mapa": null,
        "instagram": "https://instagram.com/c", "tiktok": null, "youtube": null,
        "facebook": null, "paleta": "mora", "fondo": "#1A2B3C"
    })
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_dueno_guarda_y_lee_su_pagina(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let (app, ruta) = preparar(opciones).await;
    let cuerpo = Body::from(datos().to_string());
    let (estado, _) = pedir(&app, Method::PATCH, &ruta, ANA, cuerpo).await;
    assert_eq!(estado, StatusCode::OK);
    let logo = format!("{ruta}/logo");
    let (estado, pagina) = pedir(&app, Method::PUT, &logo, ANA, Body::from(JPEG)).await;
    assert_eq!(estado, StatusCode::OK, "{pagina}");
    assert!(pagina["logo"].as_str().unwrap().starts_with("/v1/fotos/"));

    let (_, pagina) = pedir(&app, Method::GET, &ruta, ANA, Body::empty()).await;
    assert_eq!(pagina["paleta"], "mora");
    assert_eq!(pagina["fondo"], "#1a2b3c");
    assert_eq!(pagina["descripcion"], "Sin afán.");
    assert_eq!(pagina["portada"], Value::Null);

    let (_, pagina) = pedir(&app, Method::DELETE, &logo, ANA, Body::empty()).await;
    assert_eq!(pagina["logo"], Value::Null);
}

#[sqlx::test(migrations = "../../migrations")]
async fn nadie_mas_la_toca(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let (app, ruta) = preparar(opciones).await;
    // Para la dueña de otra barbería, esta no existe.
    for (token, esperado) in [
        (SANTI, StatusCode::FORBIDDEN),
        (LUIS, StatusCode::NOT_FOUND),
    ] {
        for metodo in [Method::GET, Method::PATCH] {
            let cuerpo = Body::from(datos().to_string());
            let (estado, respuesta) = pedir(&app, metodo.clone(), &ruta, token, cuerpo).await;
            assert_eq!(estado, esperado, "{token} {metodo} {respuesta}");
        }
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn dice_que_dato_no_sirvio(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let (app, ruta) = preparar(opciones).await;
    let mut pedido = datos();
    pedido["mapa"] = json!("https://malo.co/x");
    let cuerpo = Body::from(pedido.to_string());
    let (estado, respuesta) = pedir(&app, Method::PATCH, &ruta, ANA, cuerpo).await;
    assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(respuesta["campo"], "mapa");

    let mut pedido = datos();
    pedido["fondo"] = json!("rojo");
    let cuerpo = Body::from(pedido.to_string());
    let (estado, respuesta) = pedir(&app, Method::PATCH, &ruta, ANA, cuerpo).await;
    assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(respuesta["campo"], "fondo");

    let grande = Body::from(vec![0xFF; 700_000]);
    let portada = format!("{ruta}/portada");
    let (estado, respuesta) = pedir(&app, Method::PUT, &portada, ANA, grande).await;
    assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(respuesta["codigo"], "imagen_no_valida");
}
