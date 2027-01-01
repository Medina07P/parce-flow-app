//! «Por invitar» de punta a punta. PostgreSQL real.

use std::sync::Arc;

use application::{
    Aviso, Entrega, EnviadorDeAvisos, ErrorAviso, IdentidadExterna, Identidades, Invitar,
    ProgramadorDeVolver, TokenInvalido, VerificadorIdentidad, Volver,
};
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use infrastructure::enlace::FirmaHmac;
use infrastructure::postgres::{RepositorioPostgres, RepositorioPublico};
use infrastructure::reloj::RelojSistema;
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use tower::ServiceExt;
use uuid::Uuid;

const ANA: &str = "ana@b.co";
const SANTI: &str = "santi@b.co";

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

/// Sin cola ni teléfonos: aquí no se envía nada.
struct SinAvisos;

#[async_trait]
impl EnviadorDeAvisos for SinAvisos {
    async fn enviar(&self, _: &str, _: &Aviso) -> Result<Entrega, ErrorAviso> {
        Err(ErrorAviso("sin avisos".into()))
    }
}

#[async_trait]
impl ProgramadorDeVolver for SinAvisos {
    async fn programar_volver(&self, _: Uuid, _: Uuid, _: i64) -> Result<(), ErrorAviso> {
        Ok(())
    }
}

struct Prueba {
    app: Router,
    barberia: Uuid,
    cliente: Uuid,
}

/// Dueña y barbero, y un cliente que autorizó y vino cada 14 días.
async fn preparar(opciones: PgConnectOptions) -> Prueba {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let barberia = id(
        &dueno,
        "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
         VALUES ('el-corte', 'El Corte', 'America/Bogota', 'COP', current_date + 30) RETURNING id"
            .into(),
    )
    .await;
    for (correo, rol) in [(ANA, "dueno"), (SANTI, "barbero")] {
        id(
            &dueno,
            format!(
                "INSERT INTO membresia (barberia_id, correo, rol)
                 VALUES ('{barberia}', '{correo}', '{rol}') RETURNING id"
            ),
        )
        .await;
    }
    let barbero = id(
        &dueno,
        format!(
            "WITH s AS (INSERT INTO sede (barberia_id, nombre) VALUES ('{barberia}', 'S') RETURNING id)
             INSERT INTO barbero (barberia_id, sede_id, nombre, color)
             SELECT '{barberia}', s.id, 'Santi', 0 FROM s RETURNING id"
        ),
    )
    .await;
    let servicio = id(
        &dueno,
        format!(
            "INSERT INTO servicio (barberia_id, nombre, duracion_min, precio)
             VALUES ('{barberia}', 'Corte', 30, 20000) RETURNING id"
        ),
    )
    .await;
    let cliente = id(
        &dueno,
        format!(
            "INSERT INTO cliente (barberia_id, nombre, apellido, celular, volver)
             VALUES ('{barberia}', 'Mateo', 'Gómez', '+573000000001', true) RETURNING id"
        ),
    )
    .await;
    for hace in [42, 28, 14] {
        id(
            &dueno,
            format!(
                "INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo,
                                   estado, precio, duracion_min, nombre, apellido, clave,
                                   autorizacion_version)
                 VALUES ('{barberia}', '{barbero}', '{servicio}', '{cliente}',
                   tstzrange(now() - interval '{hace} days',
                             now() - interval '{hace} days' + interval '30 minutes'),
                   'completada', 20000, 30, 'Mateo', 'Gómez', gen_random_uuid(), 'v')
                 RETURNING id"
            ),
        )
        .await;
    }
    let api_pool = PgPool::connect_with(
        opciones
            .clone()
            .username("parce_app")
            .password("parce_app_local"),
    )
    .await
    .unwrap();
    let publico = Arc::new(RepositorioPublico::new(
        PgPool::connect_with(
            opciones
                .username("parce_publico")
                .password("parce_publico_local"),
        )
        .await
        .unwrap(),
    ));
    let identidades = Arc::new(Identidades::new(
        Arc::new(Verificador),
        Arc::new(RepositorioPostgres::new(api_pool.clone())),
        Arc::new(RelojSistema),
    ));
    let volver = Volver::new(
        publico.clone(),
        publico,
        Arc::new(SinAvisos),
        Arc::new(SinAvisos),
        Arc::new(RelojSistema),
    );
    let casos = Invitar::new(
        identidades,
        Arc::new(RepositorioPostgres::new(api_pool)),
        Arc::new(volver),
        Arc::new(FirmaHmac::new("un-secreto-de-prueba-bien-largo-123456").unwrap()),
        Arc::new(RelojSistema),
    );
    Prueba {
        app: api::invitar(Arc::new(casos)),
        barberia,
        cliente,
    }
}

impl Prueba {
    async fn pedir(
        &self,
        metodo: Method,
        quien: &str,
        cola: &str,
        cuerpo: Option<Value>,
    ) -> (StatusCode, Value) {
        let peticion = Request::builder()
            .method(metodo)
            .uri(format!("/v1/barberias/{}/volver{cola}", self.barberia))
            .header(header::AUTHORIZATION, format!("Bearer {quien}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(cuerpo.map_or_else(Body::empty, |c| Body::from(c.to_string())))
            .unwrap();
        let respuesta = self.app.clone().oneshot(peticion).await.unwrap();
        let estado = respuesta.status();
        let bytes = respuesta.into_body().collect().await.unwrap().to_bytes();
        (
            estado,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn solo_el_dueno(_g: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let (estado, _) = p.pedir(Method::GET, SANTI, "", None).await;
    assert_eq!(estado, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrations = "../../migrations")]
async fn lista_apaga_y_quita(_g: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let (estado, r) = p.pedir(Method::GET, ANA, "", None).await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(r["clientes"][0]["nombre"], "Mateo");
    assert_eq!(r["clientes"][0]["cada_dias"], 14);
    assert!(r["clientes"][0]["codigo"].is_string());

    let (_, r) = p
        .pedir(Method::PUT, ANA, "", Some(json!({"activo": false})))
        .await;
    assert_eq!(r["activo"], false);
    assert_eq!(r["clientes"], json!([]));
    p.pedir(Method::PUT, ANA, "", Some(json!({"activo": true})))
        .await;

    let (_, r) = p
        .pedir(Method::DELETE, ANA, &format!("/{}", p.cliente), None)
        .await;
    assert_eq!(r["clientes"], json!([]));
    let (estado, _) = p
        .pedir(Method::DELETE, ANA, &format!("/{}", Uuid::new_v4()), None)
        .await;
    assert_eq!(estado, StatusCode::NOT_FOUND);
}
