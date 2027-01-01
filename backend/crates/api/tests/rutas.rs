use std::sync::Arc;

use application::*;
use async_trait::async_trait;
use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use domain::Fecha;
use http_body_util::BodyExt;
use infrastructure::disco::AlmacenEnDisco;
use infrastructure::postgres::{RepositorioPostgres, conectar};
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

/// El token de prueba es el correo; `nulo` no es válido.
struct Verificador;

#[async_trait]
impl VerificadorIdentidad for Verificador {
    async fn verificar(&self, token: &str) -> Result<IdentidadExterna, TokenInvalido> {
        if token == "nulo" {
            return Err(TokenInvalido);
        }
        Ok(IdentidadExterna {
            uid: "uid".into(),
            correo: token.into(),
            nombre: "Ana".into(),
            correo_verificado: !token.starts_with("sin-verificar"),
        })
    }
}

struct Vacio;

#[async_trait]
impl RepositorioIdentidad for Vacio {
    async fn conocido(&self, correo: &str) -> Result<bool, ErrorRepositorio> {
        if correo == "caida@correo.com" {
            return Err(ErrorRepositorio("sin conexión".into()));
        }
        Ok(false)
    }
    async fn registrar(&self, _: &IdentidadExterna) -> Result<Usuario, ErrorRepositorio> {
        unreachable!()
    }
    async fn membresias(&self, _: Uuid) -> Result<Vec<Membresia>, ErrorRepositorio> {
        unreachable!()
    }
    async fn barberia_de(
        &self,
        _: Uuid,
        _: Uuid,
    ) -> Result<Option<BarberiaDeUsuario>, ErrorRepositorio> {
        unreachable!()
    }
}

impl Reloj for Vacio {
    fn ahora(&self, zona_horaria: &str, _: i32) -> (domain::Fecha, u16) {
        (self.hoy(zona_horaria), 0)
    }
    fn hoy(&self, _: &str) -> Fecha {
        Fecha::desde_dias(0)
    }
}

/// Sin permiso no se llega al repositorio.
#[async_trait]
impl RepositorioAdmin for Vacio {
    async fn listar(&self) -> Result<Vec<DatosBarberia>, ErrorRepositorio> {
        unreachable!()
    }
    async fn ver(&self, _: Uuid) -> Result<Option<Expediente>, ErrorRepositorio> {
        unreachable!()
    }
    async fn crear(&self, _: Uuid, _: &NuevaBarberia) -> Result<Alta, ErrorRepositorio> {
        unreachable!()
    }
    async fn cambiar(&self, _: Uuid, _: Uuid, _: &Cambios) -> Result<bool, ErrorRepositorio> {
        unreachable!()
    }
    async fn agregar_dueno(&self, _: Uuid, _: Uuid, _: &str) -> Result<bool, ErrorRepositorio> {
        unreachable!()
    }
    async fn quitar_dueno(&self, _: Uuid, _: Uuid, _: Uuid) -> Result<Retiro, ErrorRepositorio> {
        unreachable!()
    }
    async fn registrar_pago(
        &self,
        _: Uuid,
        _: Uuid,
        _: &PagoNuevo,
    ) -> Result<bool, ErrorRepositorio> {
        unreachable!()
    }
}

async fn pedir(ruta: &str, token: Option<&str>) -> (StatusCode, Value) {
    enviar(Method::GET, ruta, token, String::new()).await
}

async fn enviar(
    metodo: Method,
    ruta: &str,
    token: Option<&str>,
    cuerpo: String,
) -> (StatusCode, Value) {
    let casos = Arc::new(Identidades::new(
        Arc::new(Verificador),
        Arc::new(Vacio),
        Arc::new(Vacio),
    ));
    let administracion = Administracion::new(casos.clone(), Arc::new(Vacio), Arc::new(Vacio));
    let sin_uso = conectar("postgres://nadie@localhost/nada").unwrap();
    let catalogo = Catalogo::new(
        casos.clone(),
        Arc::new(RepositorioPostgres::new(sin_uso)),
        Arc::new(AlmacenEnDisco::new(std::env::temp_dir())),
    );
    let mut peticion = Request::builder()
        .method(metodo)
        .uri(ruta)
        .header(header::CONTENT_TYPE, "application/json")
        .header("idempotency-key", Uuid::nil().to_string());
    if let Some(token) = token {
        peticion = peticion.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let respuesta = api::app(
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
                conectar("postgres://nadie@localhost/nada").unwrap(),
            )),
        )),
    )
    .oneshot(peticion.body(Body::from(cuerpo)).unwrap())
    .await
    .unwrap();
    let estado = respuesta.status();
    let cuerpo = respuesta.into_body().collect().await.unwrap().to_bytes();
    (estado, serde_json::from_slice(&cuerpo).unwrap())
}

const PRIVADAS: [&str; 11] = [
    "/v1/yo",
    "/v1/barberias/00000000-0000-0000-0000-000000000000",
    "/v1/admin/barberias",
    "/v1/admin/barberias/00000000-0000-0000-0000-000000000000",
    "/v1/barberias/00000000-0000-0000-0000-000000000000/servicios",
    "/v1/barberias/00000000-0000-0000-0000-000000000000/barberos",
    "/v1/barberias/00000000-0000-0000-0000-000000000000/ajustes",
    "/v1/barberias/00000000-0000-0000-0000-000000000000/permisos",
    "/v1/barberias/00000000-0000-0000-0000-000000000000/permisos/00000000-0000-0000-0000-000000000000/citas",
    "/v1/barberias/00000000-0000-0000-0000-000000000000/agenda",
    "/v1/barberias/00000000-0000-0000-0000-000000000000/solicitudes",
];

#[tokio::test]
async fn salud_es_publica() {
    assert_eq!(
        pedir("/v1/salud", None).await,
        (StatusCode::OK, json!({"estado": "ok"}))
    );
}

#[tokio::test]
async fn toda_ruta_privada_exige_un_token_valido() {
    for ruta in PRIVADAS {
        for token in [None, Some("nulo")] {
            let (estado, cuerpo) = pedir(ruta, token).await;
            assert_eq!(estado, StatusCode::UNAUTHORIZED, "{ruta}");
            assert_eq!(cuerpo["codigo"], "sin_sesion", "{ruta}");
        }
        let (estado, cuerpo) = pedir(ruta, Some("sin-verificar@correo.com")).await;
        assert_eq!(estado, StatusCode::FORBIDDEN, "{ruta}");
        assert_eq!(cuerpo["codigo"], "correo_sin_verificar", "{ruta}");
    }
}

#[tokio::test]
async fn agendar_y_mover_exigen_un_token_valido() {
    let cero = Uuid::nil();
    let alta = json!({"barbero_id": cero, "servicio_id": cero, "fecha": "2026-12-28",
                      "hora": "10:00", "nombre": "Julián"});
    let mut movida = alta.clone();
    movida["visto"] = json!({"estado": "confirmada", "barbero_id": cero, "fecha": "2026-12-28",
                             "hora": "10:00"});
    let base = format!("/v1/barberias/{cero}/citas");
    for (metodo, ruta, cuerpo) in [
        (Method::POST, base.clone(), alta),
        (Method::PUT, format!("{base}/{cero}"), movida),
        (
            Method::POST,
            format!("/v1/barberias/{cero}/clientes/inasistencias"),
            json!({"celular": "3000000000"}),
        ),
    ] {
        for token in [None, Some("nulo")] {
            let (estado, error) = enviar(metodo.clone(), &ruta, token, cuerpo.to_string()).await;
            assert_eq!(estado, StatusCode::UNAUTHORIZED, "{ruta}");
            assert_eq!(error["codigo"], "sin_sesion", "{ruta}");
        }
    }
}

#[tokio::test]
async fn un_desconocido_no_tiene_barberias_ni_panel() {
    let (estado, cuerpo) = pedir(PRIVADAS[0], Some("nadie@correo.com")).await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(cuerpo["barberias"], json!([]));
    let (estado, cuerpo) = pedir(PRIVADAS[1], Some("nadie@correo.com")).await;
    assert_eq!(estado, StatusCode::NOT_FOUND);
    assert_eq!(cuerpo["codigo"], "no_encontrada");
}

#[tokio::test]
async fn si_la_base_falla_responde_503_sin_detalles() {
    let (estado, cuerpo) = pedir(PRIVADAS[0], Some("caida@correo.com")).await;
    assert_eq!(estado, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(cuerpo["codigo"], "no_disponible");
    assert!(!cuerpo.to_string().contains("conexión"));
}
