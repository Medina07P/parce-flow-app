//! Los fallos del navegador de punta a punta. PostgreSQL real.

use std::sync::{Arc, Mutex};

use application::*;
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use domain::Fecha;
use http_body_util::BodyExt;
use infrastructure::postgres::{RepositorioPostgres, RepositorioPublico};
use infrastructure::reloj::RelojSistema;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use tower::ServiceExt;

const ADMIN: &str = "admin@b.co";
const ANA: &str = "ana@b.co";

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

#[derive(Default)]
struct Enviados(Mutex<Vec<(String, Aviso)>>);

#[async_trait]
impl EnviadorDeAvisos for Enviados {
    async fn enviar(&self, token: &str, aviso: &Aviso) -> Result<Entrega, ErrorAviso> {
        self.0.lock().unwrap().push((token.into(), aviso.clone()));
        Ok(Entrega::Entregada)
    }
}

struct SinTareas;

#[async_trait]
impl ProgramadorDeFinDePrueba for SinTareas {
    async fn programar_fin(&self, _: uuid::Uuid, _: Fecha, _: i64) -> Result<(), ErrorAviso> {
        Ok(())
    }
}

struct Prueba {
    app: Router,
    enviados: Arc<Enviados>,
    dueno: PgPool,
}

async fn preparar(opciones: PgConnectOptions) -> Prueba {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    sqlx::raw_sql(
        "INSERT INTO usuario (correo, es_superadmin) VALUES ('admin@b.co', true);
         INSERT INTO usuario (correo) VALUES ('ana@b.co');
         INSERT INTO aviso_admin (usuario_id, token)
           SELECT id, 'celular-del-admin' FROM usuario WHERE es_superadmin;",
    )
    .execute(&dueno)
    .await
    .unwrap();
    let con = |usuario: &str, clave: &str| {
        PgPool::connect_with(opciones.clone().username(usuario).password(clave))
    };
    let api = con("parce_app", "parce_app_local").await.unwrap();
    let publico = Arc::new(RepositorioPublico::new(
        con("parce_publico", "parce_publico_local").await.unwrap(),
    ));
    let identidades = Arc::new(Identidades::new(
        Arc::new(Verificador),
        Arc::new(RepositorioPostgres::new(api.clone())),
        Arc::new(RelojSistema),
    ));
    let enviados = Arc::new(Enviados::default());
    let negocio = Arc::new(AvisosDeNegocio::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(api.clone())),
        publico.clone(),
        enviados.clone(),
        Arc::new(SinTareas),
        Arc::new(RelojSistema),
    ));
    let casos = ErroresDelNavegador::new(
        identidades,
        publico,
        Arc::new(RepositorioPostgres::new(api)),
        negocio,
    );
    Prueba {
        app: api::errores_navegador(Arc::new(casos), None),
        enviados,
        dueno,
    }
}

fn error(mensaje: &str, pantalla: &str) -> Value {
    json!({
        "mensaje": mensaje, "traza": "at f (a.js:1:2)", "pantalla": pantalla,
        "version": "v9", "equipo": "Android, Chrome"
    })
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

    async fn anotar(&self, cuerpo: Value) -> StatusCode {
        self.pedir(Method::POST, "", "/v1/publico/errores", cuerpo)
            .await
            .0
    }

    async fn lista(&self) -> Vec<Value> {
        let (estado, lista) = self
            .pedir(Method::GET, ADMIN, "/v1/admin/errores", Value::Null)
            .await;
        assert_eq!(estado, StatusCode::OK);
        lista.as_array().unwrap().clone()
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_mismo_error_queda_agrupado(_: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    for pantalla in ["/c", "/c", "/mi"] {
        assert_eq!(
            p.anotar(error("Falló", pantalla)).await,
            StatusCode::NO_CONTENT
        );
    }
    let lista = p.lista().await;
    assert_eq!(lista.len(), 2);
    assert_eq!(lista[0]["pantalla"], "/mi");
    assert_eq!(lista[1]["veces"], 2);
    assert_eq!(
        p.anotar(error("  ", "/c")).await,
        StatusCode::UNPROCESSABLE_ENTITY
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn llega_tachado(_: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    p.anotar(error("no va ana@b.co ni 300 123 4567", "/c#AbC123"))
        .await;
    let lista = p.lista().await;
    assert_eq!(lista[0]["mensaje"], "no va [correo] ni [número]");
    assert_eq!(lista[0]["pantalla"], "/c");
}

#[sqlx::test(migrations = "../../migrations")]
async fn solo_el_superadmin_ve_y_resuelve(_: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    p.anotar(error("Falló", "/c")).await;
    p.anotar(error("Falló", "/c")).await;
    let ruta = format!(
        "/v1/admin/errores/{}",
        p.lista().await[0]["id"].as_str().unwrap()
    );

    for (metodo, ruta) in [
        (Method::GET, "/v1/admin/errores"),
        (Method::DELETE, ruta.as_str()),
    ] {
        let (estado, _) = p.pedir(metodo, ANA, ruta, Value::Null).await;
        assert_eq!(estado, StatusCode::FORBIDDEN);
    }
    let (estado, _) = p.pedir(Method::DELETE, ADMIN, &ruta, Value::Null).await;
    assert_eq!(estado, StatusCode::NO_CONTENT);
    assert!(p.lista().await.is_empty());

    // Si vuelve a pasar, reaparece de cero.
    p.anotar(error("Falló", "/c")).await;
    assert_eq!(p.lista().await[0]["veces"], 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn pasado_el_tope_no_se_guardan_mas(_: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    sqlx::query(
        "INSERT INTO error_navegador (mensaje, traza, pantalla, version, equipo)
         SELECT 'Error ' || i, '', '/c', 'v9', '' FROM generate_series(1, 200) i",
    )
    .execute(&p.dueno)
    .await
    .unwrap();
    for _ in 0..20 {
        assert_eq!(p.anotar(error("Otro", "/c")).await, StatusCode::NO_CONTENT);
    }
    assert_eq!(p.lista().await.len(), 200);
    assert_eq!(
        p.anotar(error("Otro", "/c")).await,
        StatusCode::TOO_MANY_REQUESTS
    );
    assert!(p.enviados.0.lock().unwrap().is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_aviso_sale_con_uno_nuevo_y_no_con_repeticion(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    for mensaje in ["Falló", "Falló", "Otro distinto en la misma hora"] {
        p.anotar(error(mensaje, "/mi")).await;
    }
    let enviados = p.enviados.0.lock().unwrap().clone();
    assert_eq!(enviados.len(), 1);
    assert_eq!(enviados[0].0, "celular-del-admin");
    assert_eq!(enviados[0].1.cuerpo, "/mi");
    assert_eq!(enviados[0].1.ruta.as_deref(), Some("/admin/errores"));
}
