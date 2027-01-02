//! La lista de espera del equipo.

use std::sync::Arc;

use application::Agenda;
use axum::{
    Json,
    extract::{Path, Query, State},
};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::errores::ErrorApi;
use crate::identidad::Token;

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct DiaDeEspera {
    fecha: String,
}

#[derive(Serialize, ToSchema)]
pub struct EnEsperaRespuesta {
    id: Uuid,
    nombre: String,
    celular: Option<String>,
    servicio: String,
    /// Vacío es «cualquiera».
    barbero: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct QuitadaRespuesta {
    quitada: bool,
}

#[utoipa::path(get, path = "/v1/barberias/{id}/espera",
    params(("id" = Uuid, Path), DiaDeEspera),
    responses((status = 200, body = [EnEsperaRespuesta])))]
pub async fn lista(
    State(casos): State<Arc<Agenda>>,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Query(dia): Query<DiaDeEspera>,
) -> Result<Json<Vec<EnEsperaRespuesta>>, ErrorApi> {
    let lista = casos.espera(&token, id, &dia.fecha).await?;
    Ok(Json(
        lista
            .into_iter()
            .map(|e| EnEsperaRespuesta {
                id: e.id,
                nombre: e.nombre,
                celular: e.celular,
                servicio: e.servicio,
                barbero: e.barbero,
            })
            .collect(),
    ))
}

#[utoipa::path(delete, path = "/v1/barberias/{id}/espera/{entrada}",
    params(("id" = Uuid, Path), ("entrada" = Uuid, Path)),
    responses((status = 200, body = QuitadaRespuesta)))]
pub async fn quitar(
    State(casos): State<Arc<Agenda>>,
    Token(token): Token,
    Path((id, entrada)): Path<(Uuid, Uuid)>,
) -> Result<Json<QuitadaRespuesta>, ErrorApi> {
    casos.quitar_espera(&token, id, entrada).await?;
    Ok(Json(QuitadaRespuesta { quitada: true }))
}
