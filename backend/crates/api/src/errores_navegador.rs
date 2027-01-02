//! Los fallos del navegador (spec 28): una ruta pública para anotar y las del superadministrador.

use std::sync::Arc;
use std::time::{Duration, Instant};

use application::{ErrorAcceso, ErrorAnotado, ErrorNuevo, ErroresDelNavegador};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, State},
    http::{Extensions, HeaderMap, StatusCode},
    routing::{delete, get, post},
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::admin::Cuerpo;
use crate::errores::ErrorApi;
use crate::identidad::Token;
use crate::limite::Limitador;
use crate::publico::ip_de;

const MAX_CUERPO: usize = 8 * 1024;

pub struct Rutas {
    casos: Arc<ErroresDelNavegador>,
    cabecera_ip: Option<String>,
    envios: Limitador,
}

type Estado = State<Arc<Rutas>>;

#[derive(Deserialize, ToSchema)]
pub struct ErrorPeticion {
    mensaje: String,
    traza: String,
    /// El patrón de la ruta, nunca la dirección.
    pantalla: String,
    version: String,
    equipo: String,
}

#[derive(Serialize, ToSchema)]
pub struct ErrorRespuesta {
    id: Uuid,
    mensaje: String,
    traza: String,
    pantalla: String,
    version: String,
    equipo: String,
    veces: i32,
    primera: String,
    ultima: String,
}

impl From<ErrorAnotado> for ErrorRespuesta {
    fn from(e: ErrorAnotado) -> Self {
        Self {
            id: e.id,
            mensaje: e.mensaje,
            traza: e.traza,
            pantalla: e.pantalla,
            version: e.version,
            equipo: e.equipo,
            veces: e.veces,
            primera: e.primera,
            ultima: e.ultima,
        }
    }
}

#[utoipa::path(post, path = "/v1/publico/errores", request_body = ErrorPeticion,
    responses((status = 204)))]
pub async fn anotar(
    State(rutas): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Cuerpo(p): Cuerpo<ErrorPeticion>,
) -> Result<StatusCode, ErrorApi> {
    // La IP solo cuenta envíos, en memoria: no se guarda.
    let ip = ip_de(rutas.cabecera_ip.as_deref(), &cabeceras, &extensiones);
    if !rutas.envios.permitir(&ip, Instant::now()) {
        return Err(ErrorAcceso::DemasiadasPeticiones.into());
    }
    rutas
        .casos
        .anotar(ErrorNuevo {
            mensaje: p.mensaje,
            traza: p.traza,
            pantalla: p.pantalla,
            version: p.version,
            equipo: p.equipo,
        })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(get, path = "/v1/admin/errores",
    responses((status = 200, body = Vec<ErrorRespuesta>)))]
pub async fn listar(
    State(rutas): Estado,
    Token(token): Token,
) -> Result<Json<Vec<ErrorRespuesta>>, ErrorApi> {
    let errores = rutas.casos.listar(&token).await?;
    Ok(Json(errores.into_iter().map(Into::into).collect()))
}

#[utoipa::path(delete, path = "/v1/admin/errores/{id}", params(("id" = Uuid, Path)),
    responses((status = 204)))]
pub async fn resolver(
    State(rutas): Estado,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ErrorApi> {
    rutas.casos.resolver(&token, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Se une a la aplicación aparte, como las rutas públicas.
pub fn errores_navegador(casos: Arc<ErroresDelNavegador>, cabecera_ip: Option<String>) -> Router {
    Router::new()
        .route(
            "/v1/publico/errores",
            post(anotar).layer(DefaultBodyLimit::max(MAX_CUERPO)),
        )
        .route("/v1/admin/errores", get(listar))
        .route("/v1/admin/errores/{id}", delete(resolver))
        .with_state(Arc::new(Rutas {
            casos,
            cabecera_ip,
            envios: Limitador::new(20, Duration::from_secs(600)),
        }))
}
