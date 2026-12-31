//! RS-01 por ruta, con PostgreSQL real y el rol de la API.

use std::sync::Arc;

use application::{
    Administracion, Agenda, Catalogo, IdentidadExterna, Identidades, Permisos, TokenInvalido,
    VerificadorIdentidad,
};
use async_trait::async_trait;
use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use infrastructure::disco::AlmacenEnDisco;
use infrastructure::postgres::{RepositorioPostgres, conectar};
use infrastructure::reloj::RelojSistema;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use tower::ServiceExt;
use uuid::Uuid;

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

async fn crear(dueno: &PgPool, slug: &str, correo: &str) -> Uuid {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
         VALUES ($1, $1, 'America/Bogota', 'COP', current_date + 7) RETURNING id",
    )
    .bind(slug)
    .fetch_one(dueno)
    .await
    .unwrap();
    sqlx::query("INSERT INTO membresia (barberia_id, correo, rol) VALUES ($1, $2, 'dueno')")
        .bind(id)
        .bind(correo)
        .execute(dueno)
        .await
        .unwrap();
    id
}

/// Solo se usan las rutas de identidad; los demás repositorios no llegan a conectarse.
fn aplicacion(casos: &Arc<Identidades>) -> axum::Router {
    let sin_uso = infrastructure::postgres::conectar("postgres://nadie@localhost/nada").unwrap();
    let administracion = Administracion::new(
        casos.clone(),
        Arc::new(RepositorioPostgres::new(sin_uso.clone())),
        Arc::new(RelojSistema),
    );
    let catalogo = Catalogo::new(
        casos.clone(),
        Arc::new(RepositorioPostgres::new(sin_uso)),
        Arc::new(AlmacenEnDisco::new(std::env::temp_dir())),
    );
    api::app(
        casos.clone(),
        Arc::new(administracion),
        Arc::new(catalogo),
        Arc::new(Permisos::new(
            casos.clone(),
            Arc::new(RepositorioPostgres::new(
                conectar("postgres://nadie@localhost/nada").unwrap(),
            )),
        )),
        Arc::new(Agenda::new(
            casos.clone(),
            Arc::new(RepositorioPostgres::new(
                sqlx::PgPool::connect_lazy("postgres://nadie@localhost/nada").unwrap(),
            )),
        )),
    )
}

async fn pedir(casos: &Arc<Identidades>, ruta: String) -> (StatusCode, Value) {
    let peticion = Request::get(ruta)
        .header(header::AUTHORIZATION, "Bearer ana@correo.com")
        .body(Body::empty())
        .unwrap();
    let respuesta = aplicacion(casos).oneshot(peticion).await.unwrap();
    let estado = respuesta.status();
    let cuerpo = respuesta.into_body().collect().await.unwrap().to_bytes();
    (estado, serde_json::from_slice(&cuerpo).unwrap())
}

#[sqlx::test(migrations = "../../migrations")]
async fn ninguna_ruta_entrega_datos_de_otra_barberia(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let mia = crear(&dueno, "la-mia", "ana@correo.com").await;
    let ajena = crear(&dueno, "la-ajena", "luis@correo.com").await;
    let api = PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
        .await
        .unwrap();
    let casos = Arc::new(Identidades::new(
        Arc::new(Verificador),
        Arc::new(RepositorioPostgres::new(api)),
        Arc::new(RelojSistema),
    ));

    let (_, yo) = pedir(&casos, "/v1/yo".into()).await;
    assert_eq!(yo["barberias"].as_array().unwrap().len(), 1);
    assert_eq!(yo["barberias"][0]["slug"], json!("la-mia"));

    let (estado, panel) = pedir(&casos, format!("/v1/barberias/{mia}")).await;
    assert_eq!(
        (estado, &panel["estado"]),
        (StatusCode::OK, &json!("al_dia"))
    );
    assert_eq!(panel["moneda"], "COP");

    let (estado, cuerpo) = pedir(&casos, format!("/v1/barberias/{ajena}")).await;
    assert_eq!(estado, StatusCode::NOT_FOUND);
    assert!(!cuerpo.to_string().contains("la-ajena"));
}
