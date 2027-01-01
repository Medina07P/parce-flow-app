//! «Por invitar» (spec 18).

use std::sync::Arc;

use application::{Invitar, Lista};
use axum::{
    Json, Router,
    extract::{Path, State},
    routing::{get, post},
};
use domain::Bloqueo;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::admin::Cuerpo;
use crate::errores::ErrorApi;
use crate::identidad::Token;

#[derive(Serialize, ToSchema)]
pub struct PorInvitarDato {
    id: Uuid,
    nombre: String,
    celular: String,
    ultima_visita: String,
    cada_dias: i32,
    /// `horario`, `reciente` o `enviado`.
    bloqueo: Option<&'static str>,
    codigo: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct InvitarRespuesta {
    activo: bool,
    avisos_mes: i64,
    reservaron_mes: i64,
    clientes: Vec<PorInvitarDato>,
}

#[derive(Deserialize, ToSchema)]
pub struct InvitarPeticion {
    activo: bool,
}

impl From<Lista> for InvitarRespuesta {
    fn from(l: Lista) -> Self {
        Self {
            activo: l.activo,
            avisos_mes: l.avisos_mes,
            reservaron_mes: l.reservaron_mes,
            clientes: l
                .clientes
                .into_iter()
                .map(|c| PorInvitarDato {
                    id: c.cliente,
                    nombre: c.nombre,
                    celular: c.celular,
                    ultima_visita: c.ultima_visita.to_string(),
                    cada_dias: c.cada_dias,
                    bloqueo: c.bloqueo.map(|b| match b {
                        Bloqueo::Horario => "horario",
                        Bloqueo::Reciente => "reciente",
                        Bloqueo::Enviado => "enviado",
                    }),
                    codigo: c.codigo,
                })
                .collect(),
        }
    }
}

type Casos = State<Arc<Invitar>>;

#[utoipa::path(get, path = "/v1/barberias/{id}/volver", params(("id" = Uuid, Path)),
    responses((status = 200, body = InvitarRespuesta)))]
pub async fn lista(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> Result<Json<InvitarRespuesta>, ErrorApi> {
    Ok(Json(casos.lista(&token, id).await?.into()))
}

#[utoipa::path(put, path = "/v1/barberias/{id}/volver", params(("id" = Uuid, Path)),
    request_body = InvitarPeticion, responses((status = 200, body = InvitarRespuesta)))]
pub async fn encender(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Cuerpo(p): Cuerpo<InvitarPeticion>,
) -> Result<Json<InvitarRespuesta>, ErrorApi> {
    Ok(Json(casos.encender(&token, id, p.activo).await?.into()))
}

#[utoipa::path(post, path = "/v1/barberias/{id}/volver/{cliente}",
    params(("id" = Uuid, Path), ("cliente" = Uuid, Path)),
    responses((status = 200, body = InvitarRespuesta)))]
pub async fn escribir(
    State(casos): Casos,
    Token(token): Token,
    Path((id, cliente)): Path<(Uuid, Uuid)>,
) -> Result<Json<InvitarRespuesta>, ErrorApi> {
    Ok(Json(casos.escribir(&token, id, cliente).await?.into()))
}

#[utoipa::path(delete, path = "/v1/barberias/{id}/volver/{cliente}",
    params(("id" = Uuid, Path), ("cliente" = Uuid, Path)),
    responses((status = 200, body = InvitarRespuesta)))]
pub async fn quitar(
    State(casos): Casos,
    Token(token): Token,
    Path((id, cliente)): Path<(Uuid, Uuid)>,
) -> Result<Json<InvitarRespuesta>, ErrorApi> {
    Ok(Json(casos.quitar(&token, id, cliente).await?.into()))
}

pub fn invitar(casos: Arc<Invitar>) -> Router {
    Router::new()
        .route("/v1/barberias/{id}/volver", get(lista).put(encender))
        .route(
            "/v1/barberias/{id}/volver/{cliente}",
            post(escribir).delete(quitar),
        )
        .with_state(casos)
}
