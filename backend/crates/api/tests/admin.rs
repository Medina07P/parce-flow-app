//! Rutas de administración de punta a punta, con PostgreSQL real y el rol de la API.

use std::sync::Arc;

use application::{
    Administracion, Agenda, Catalogo, IdentidadExterna, Identidades, Permisos, TokenInvalido,
    VerificadorIdentidad,
};
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use infrastructure::disco::AlmacenEnDisco;
use infrastructure::postgres::{RepositorioPostgres, agregar_superadmin};
use infrastructure::reloj::RelojSistema;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use tower::ServiceExt;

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

async fn aplicacion(opciones: PgConnectOptions) -> Router {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    agregar_superadmin(&dueno, "jefe@b.co").await.unwrap();
    let api = PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
        .await
        .unwrap();
    let identidades = Arc::new(Identidades::new(
        Arc::new(Verificador),
        Arc::new(RepositorioPostgres::new(api.clone())),
        Arc::new(RelojSistema),
    ));
    let administracion = Administracion::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(api.clone())),
        Arc::new(RelojSistema),
    );
    let catalogo = Catalogo::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(api.clone())),
        Arc::new(AlmacenEnDisco::new(std::env::temp_dir())),
    );
    let permisos = Permisos::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(api.clone())),
    );
    api::app(
        identidades.clone(),
        Arc::new(administracion),
        Arc::new(catalogo),
        Arc::new(permisos),
        Arc::new(Agenda::new(
            identidades.clone(),
            Arc::new(RepositorioPostgres::new(api.clone())),
        )),
    )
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
        .header("idempotency-key", "00000000-0000-0000-0000-000000000001")
        .body(Body::from(cuerpo.to_string()))
        .unwrap();
    let respuesta = app.clone().oneshot(peticion).await.unwrap();
    let estado = respuesta.status();
    let cuerpo = respuesta.into_body().collect().await.unwrap().to_bytes();
    (
        estado,
        serde_json::from_slice(&cuerpo).unwrap_or(Value::Null),
    )
}

fn alta() -> Value {
    json!({
        "slug": "el-corte", "nombre": "El Corte", "zona_horaria": "America/Bogota",
        "moneda": "COP", "correo_dueno": "ana@b.co", "paga_hasta": null
    })
}

#[sqlx::test(migrations = "../../migrations")]
async fn crear_pagar_suspender_y_reactivar(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let app = aplicacion(opciones).await;
    let jefe = "jefe@b.co";

    let (estado, creada) = pedir(&app, Method::POST, "/v1/admin/barberias", jefe, alta()).await;
    assert_eq!(estado, StatusCode::CREATED, "{creada}");
    assert_eq!(creada["estado"], "al_dia");
    let ruta = format!("/v1/admin/barberias/{}", creada["id"].as_str().unwrap());
    let panel = format!("/v1/barberias/{}", creada["id"].as_str().unwrap());

    let (estado, repetida) = pedir(&app, Method::POST, "/v1/admin/barberias", jefe, alta()).await;
    assert_eq!(
        (estado, &repetida["codigo"]),
        (StatusCode::CONFLICT, &json!("enlace_ocupado"))
    );

    let pago = json!({
        "fecha": "2026-12-26", "valor": 40000, "medio": "nequi", "paga_hasta": "2099-01-01"
    });
    for _ in 0..2 {
        let (estado, detalle) = pedir(
            &app,
            Method::POST,
            &format!("{ruta}/pagos"),
            jefe,
            pago.clone(),
        )
        .await;
        assert_eq!(estado, StatusCode::OK, "{detalle}");
        assert_eq!(detalle["pagos"].as_array().unwrap().len(), 1);
        assert_eq!(detalle["siguiente_paga_hasta"], "2099-02-01");
    }

    let suspender = json!({"suspendida": true});
    let (_, detalle) = pedir(&app, Method::PATCH, &ruta, jefe, suspender).await;
    assert_eq!(detalle["estado"], "suspendida");
    let (estado, cuerpo) = pedir(&app, Method::GET, &panel, "ana@b.co", Value::Null).await;
    assert_eq!(
        (estado, &cuerpo["codigo"]),
        (StatusCode::FORBIDDEN, &json!("barberia_suspendida"))
    );

    let reactivar = json!({"suspendida": false});
    let (_, detalle) = pedir(&app, Method::PATCH, &ruta, jefe, reactivar).await;
    assert_eq!(detalle["estado"], "al_dia");
    let (estado, _) = pedir(&app, Method::GET, &panel, "ana@b.co", Value::Null).await;
    assert_eq!(estado, StatusCode::OK);

    let dueno = detalle["duenos"][0]["id"].as_str().unwrap();
    let (estado, cuerpo) = pedir(
        &app,
        Method::DELETE,
        &format!("{ruta}/duenos/{dueno}"),
        jefe,
        Value::Null,
    )
    .await;
    assert_eq!(
        (estado, &cuerpo["codigo"]),
        (StatusCode::CONFLICT, &json!("ultimo_dueno"))
    );
    let (estado, detalle) = pedir(
        &app,
        Method::POST,
        &format!("{ruta}/duenos"),
        jefe,
        json!({"correo": "luis@b.co"}),
    )
    .await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(detalle["duenos"].as_array().unwrap().len(), 2);

    let (_, lista) = pedir(&app, Method::GET, "/v1/admin/barberias", jefe, Value::Null).await;
    assert_eq!(lista[0]["slug"], "el-corte");
}

#[sqlx::test(migrations = "../../migrations")]
async fn un_dueno_no_entra_a_ninguna_ruta_de_administracion(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let app = aplicacion(opciones).await;
    let (_, creada) = pedir(
        &app,
        Method::POST,
        "/v1/admin/barberias",
        "jefe@b.co",
        alta(),
    )
    .await;
    let ruta = format!("/v1/admin/barberias/{}", creada["id"].as_str().unwrap());
    let dueno = creada["duenos"][0]["id"].as_str().unwrap();
    let pago = json!({
        "fecha": "2026-12-26", "valor": 1, "medio": "otro", "paga_hasta": "2099-01-01"
    });

    let intentos = [
        (Method::GET, "/v1/admin/barberias".to_owned(), Value::Null),
        (Method::POST, "/v1/admin/barberias".to_owned(), alta()),
        (Method::GET, ruta.clone(), Value::Null),
        (Method::PATCH, ruta.clone(), json!({"suspendida": true})),
        (
            Method::POST,
            format!("{ruta}/duenos"),
            json!({"correo": "x@y.co"}),
        ),
        (
            Method::DELETE,
            format!("{ruta}/duenos/{dueno}"),
            Value::Null,
        ),
        (Method::POST, format!("{ruta}/pagos"), pago),
    ];
    for (metodo, ruta, cuerpo) in intentos {
        let (estado, respuesta) = pedir(&app, metodo.clone(), &ruta, "ana@b.co", cuerpo).await;
        assert_eq!(estado, StatusCode::FORBIDDEN, "{metodo} {ruta}");
        assert_eq!(respuesta["codigo"], "sin_permiso", "{metodo} {ruta}");
    }
}
