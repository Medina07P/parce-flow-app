//! «Mi corte» visto desde la barbería, y la forma común de responderlo.

use std::sync::Arc;

use application::{Corte, CorteDeCita, TipoFoto};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::header,
    response::IntoResponse,
    routing::get,
};
use domain::TipoImagen;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::errores::ErrorApi;
use crate::identidad::Token;

#[derive(Serialize, ToSchema)]
pub struct CorteRespuesta {
    nota: String,
    mostrar: bool,
    perfil: Option<Uuid>,
    fotos: Vec<Uuid>,
}

impl From<Corte> for CorteRespuesta {
    fn from(c: Corte) -> Self {
        let de = |tipo: TipoFoto| c.fotos.iter().filter(move |f| f.tipo == tipo).map(|f| f.id);
        Self {
            perfil: de(TipoFoto::Perfil).next(),
            fotos: de(TipoFoto::Corte).collect(),
            nota: c.nota,
            mostrar: c.mostrar,
        }
    }
}

/// Solo con sesión y sin copias: ni el navegador ni un intermediario la guardan.
pub(crate) fn privada((tipo, bytes): (TipoImagen, Vec<u8>)) -> impl IntoResponse {
    let cabeceras = [
        (header::CONTENT_TYPE, tipo.mime()),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::CACHE_CONTROL, "private, no-store"),
    ];
    (cabeceras, bytes)
}

type Casos = State<Arc<CorteDeCita>>;

#[utoipa::path(get, path = "/v1/barberias/{id}/citas/{cita}/corte",
    params(("id" = Uuid, Path), ("cita" = Uuid, Path)),
    responses((status = 200, body = CorteRespuesta)))]
pub async fn ver(
    State(casos): Casos,
    Token(token): Token,
    Path((id, cita)): Path<(Uuid, Uuid)>,
) -> Result<Json<CorteRespuesta>, ErrorApi> {
    Ok(Json(casos.ver(&token, id, cita).await?.into()))
}

#[utoipa::path(get, path = "/v1/barberias/{id}/citas/{cita}/corte/fotos/{foto}",
    params(("id" = Uuid, Path), ("cita" = Uuid, Path), ("foto" = Uuid, Path)),
    responses((status = 200, description = "La imagen")))]
pub async fn foto(
    State(casos): Casos,
    Token(token): Token,
    Path((id, cita, foto)): Path<(Uuid, Uuid, Uuid)>,
) -> Result<impl IntoResponse, ErrorApi> {
    Ok(privada(casos.foto(&token, id, cita, foto).await?))
}

pub fn corte(casos: Arc<CorteDeCita>) -> Router {
    Router::new()
        .route("/v1/barberias/{id}/citas/{cita}/corte", get(ver))
        .route(
            "/v1/barberias/{id}/citas/{cita}/corte/fotos/{foto}",
            get(foto),
        )
        .with_state(casos)
}
