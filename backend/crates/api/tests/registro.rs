//! Registro propio de punta a punta, con PostgreSQL real y el rol de la API.

use std::sync::Arc;

use application::{
    IdentidadExterna, Registro, TokenInvalido, VerificadorHumano, VerificadorIdentidad,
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
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use tower::ServiceExt;

struct Verificador;

#[async_trait]
impl VerificadorIdentidad for Verificador {
    async fn verificar(&self, token: &str) -> Result<IdentidadExterna, TokenInvalido> {
        Ok(IdentidadExterna {
            uid: token.into(),
            correo: token.into(),
            nombre: "Ana".into(),
            correo_verificado: !token.starts_with("sin"),
        })
    }
}

struct Humano;

#[async_trait]
impl VerificadorHumano for Humano {
    async fn verificar(&self, comprobante: &str, _: &str) -> bool {
        comprobante == "ok"
    }
}

async fn aplicacion(opciones: PgConnectOptions) -> Router {
    let base = PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
        .await
        .unwrap();
    let identidades = Arc::new(application::Identidades::new(
        Arc::new(Verificador),
        Arc::new(RepositorioPostgres::new(base.clone())),
        Arc::new(RelojSistema),
    ));
    let registro = Registro::new(
        identidades,
        Arc::new(Verificador),
        Arc::new(Humano),
        Arc::new(RepositorioPostgres::new(base)),
        Arc::new(RelojSistema),
    );
    api::registro(Arc::new(registro), None)
}

async fn pedir(
    app: &Router,
    metodo: Method,
    ruta: &str,
    token: &str,
    cuerpo: Value,
) -> (StatusCode, Value) {
    let peticion = Request::builder()
        .method(metodo)
        .uri(ruta)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .extension(axum::extract::ConnectInfo(std::net::SocketAddr::from((
            [1, 1, 1, 1],
            1,
        ))))
        .body(Body::from(cuerpo.to_string()))
        .unwrap();
    let respuesta = app.clone().oneshot(peticion).await.unwrap();
    let estado = respuesta.status();
    let bytes = respuesta.into_body().collect().await.unwrap().to_bytes();
    (
        estado,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn alta() -> Value {
    json!({ "nombre": "El Corte", "slug": "el-corte", "celular": "300 111 2233",
            "barbero": "Ana", "acepta": true, "turnstile": "ok" })
}

#[sqlx::test(migrations = "../../migrations")]
async fn crea_la_barberia_y_no_dos(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let app = aplicacion(opciones).await;
    let ruta = "/v1/registro/enlace/el-corte";
    assert_eq!(
        pedir(&app, Method::GET, ruta, "a@b.co", json!(null))
            .await
            .1["libre"],
        true
    );

    let (estado, cuerpo) = pedir(&app, Method::POST, "/v1/registro", "a@b.co", alta()).await;
    assert_eq!(
        (estado, &cuerpo["slug"]),
        (StatusCode::CREATED, &json!("el-corte"))
    );
    assert_eq!(
        pedir(&app, Method::GET, ruta, "a@b.co", json!(null))
            .await
            .1["libre"],
        false
    );

    let (estado, cuerpo) = pedir(&app, Method::POST, "/v1/registro", "a@b.co", alta()).await;
    assert_eq!(
        (estado, &cuerpo["codigo"]),
        (StatusCode::CONFLICT, &json!("prueba_usada"))
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn rechaza_lo_que_no_sirve(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let app = aplicacion(opciones).await;
    for (campo, valor, codigo) in [
        ("acepta", json!(false), "dato_no_valido"),
        ("celular", json!("123"), "dato_no_valido"),
        ("slug", json!("crear"), "dato_no_valido"),
        ("turnstile", json!("robot"), "verificacion_fallida"),
    ] {
        let mut cuerpo = alta();
        cuerpo[campo] = valor;
        let respuesta = pedir(&app, Method::POST, "/v1/registro", "a@b.co", cuerpo).await;
        assert_eq!(respuesta.1["codigo"], codigo, "{campo}");
    }
    let respuesta = pedir(&app, Method::POST, "/v1/registro", "sin@b.co", alta()).await;
    assert_eq!(respuesta.1["codigo"], "correo_sin_verificar");
}
