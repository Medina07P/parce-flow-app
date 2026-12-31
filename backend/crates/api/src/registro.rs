//! Registro propio y «Pedir premium» (spec 20).

use std::sync::Arc;
use std::time::{Duration, Instant};

use application::{ErrorAcceso, Registro, SolicitudRegistro};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{Extensions, HeaderMap, StatusCode},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::admin::Cuerpo;
use crate::errores::ErrorApi;
use crate::identidad::Token;
use crate::limite::Limitador;
use crate::publico::ip_de;

pub struct Rutas {
    casos: Arc<Registro>,
    cabecera_ip: Option<String>,
    consultas: Limitador,
    altas: Limitador,
}

type Estado = State<Arc<Rutas>>;

#[derive(Serialize, ToSchema)]
pub struct EnlaceLibre {
    libre: bool,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RegistroPeticion {
    nombre: String,
    slug: String,
    celular: String,
    barbero: Option<String>,
    acepta: bool,
    turnstile: String,
}

#[derive(Serialize, ToSchema)]
pub struct RegistroRespuesta {
    slug: String,
}

impl Rutas {
    fn contar(
        &self,
        limite: &Limitador,
        cabeceras: &HeaderMap,
        extensiones: &Extensions,
    ) -> Result<String, ErrorApi> {
        let ip = ip_de(self.cabecera_ip.as_deref(), cabeceras, extensiones);
        if limite.permitir(&ip, Instant::now()) {
            Ok(ip)
        } else {
            Err(ErrorAcceso::DemasiadasPeticiones.into())
        }
    }
}

pub fn registro(casos: Arc<Registro>, cabecera_ip: Option<String>) -> Router {
    Router::new()
        .route("/v1/registro", post(crear))
        .route("/v1/registro/enlace/{slug}", get(enlace))
        .route("/v1/barberias/{id}/premium", post(premium))
        .with_state(Arc::new(Rutas {
            casos,
            cabecera_ip,
            consultas: Limitador::new(60, Duration::from_secs(60)),
            altas: Limitador::new(10, Duration::from_secs(3600)),
        }))
}

#[utoipa::path(get, path = "/v1/registro/enlace/{slug}", params(("slug" = String, Path)),
    responses((status = 200, body = EnlaceLibre)))]
pub async fn enlace(
    State(rutas): Estado,
    Token(token): Token,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Path(slug): Path<String>,
) -> Result<Json<EnlaceLibre>, ErrorApi> {
    rutas.contar(&rutas.consultas, &cabeceras, &extensiones)?;
    let libre = rutas.casos.enlace_libre(&token, &slug).await?;
    Ok(Json(EnlaceLibre { libre }))
}

#[utoipa::path(post, path = "/v1/registro", request_body = RegistroPeticion,
    responses((status = 201, body = RegistroRespuesta)))]
pub async fn crear(
    State(rutas): Estado,
    Token(token): Token,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Cuerpo(p): Cuerpo<RegistroPeticion>,
) -> Result<(StatusCode, Json<RegistroRespuesta>), ErrorApi> {
    let ip = rutas.contar(&rutas.altas, &cabeceras, &extensiones)?;
    let solicitud = SolicitudRegistro {
        nombre: p.nombre,
        slug: p.slug,
        celular: p.celular,
        barbero: p.barbero,
        acepta: p.acepta,
        comprobante: p.turnstile,
    };
    let slug = rutas.casos.crear(&token, solicitud, &ip).await?;
    Ok((StatusCode::CREATED, Json(RegistroRespuesta { slug })))
}

#[utoipa::path(post, path = "/v1/barberias/{id}/premium", params(("id" = Uuid, Path)),
    responses((status = 204)))]
pub async fn premium(
    State(rutas): Estado,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ErrorApi> {
    rutas.casos.pedir_premium(&token, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
