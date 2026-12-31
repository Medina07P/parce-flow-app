//! Calificaciones del equipo. El permiso lo comprueba cada caso de uso.

use std::sync::Arc;

use application::{Calificaciones, ErrorAcceso};
use axum::{
    Json, Router,
    extract::{Path, Query, State, rejection::QueryRejection},
    http::StatusCode,
    routing::{get, patch},
};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::admin::Cuerpo;
use crate::errores::ErrorApi;
use crate::identidad::Token;

type Casos = State<Arc<Calificaciones>>;

#[derive(Serialize, ToSchema)]
pub struct CalificacionDelEquipo {
    cita_id: Uuid,
    barbero_id: Uuid,
    barbero: String,
    estrellas: u8,
    nombre: String,
    comentario: String,
    /// `AAAA-MM-DD`.
    fecha: String,
    oculta: bool,
}

#[derive(Serialize, ToSchema)]
pub struct CalificacionesRespuesta {
    promedio: Option<f64>,
    total: u32,
    hay_mas: bool,
    lista: Vec<CalificacionDelEquipo>,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Filtro {
    barbero: Option<Uuid>,
    #[serde(default)]
    pagina: u32,
}

#[derive(Deserialize, ToSchema)]
pub struct OcultarPeticion {
    oculta: bool,
}

#[utoipa::path(get, path = "/v1/barberias/{id}/calificaciones",
    params(("id" = Uuid, Path), Filtro),
    responses((status = 200, body = CalificacionesRespuesta)))]
pub async fn listar(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    filtro: Result<Query<Filtro>, QueryRejection>,
) -> Result<Json<CalificacionesRespuesta>, ErrorApi> {
    let Query(f) = filtro.map_err(|_| ErrorAcceso::DatoNoValido("consulta"))?;
    let p = casos.listar(&token, id, f.barbero, f.pagina).await?;
    Ok(Json(CalificacionesRespuesta {
        promedio: p.promedio,
        total: p.total,
        hay_mas: p.hay_mas,
        lista: p
            .lista
            .into_iter()
            .map(|c| CalificacionDelEquipo {
                cita_id: c.cita_id,
                barbero_id: c.barbero_id,
                barbero: c.barbero,
                estrellas: c.estrellas,
                nombre: c.nombre,
                comentario: c.comentario,
                fecha: c.fecha.to_string(),
                oculta: c.oculta,
            })
            .collect(),
    }))
}

#[utoipa::path(patch, path = "/v1/barberias/{id}/calificaciones/{cita}",
    params(("id" = Uuid, Path), ("cita" = Uuid, Path)), request_body = OcultarPeticion,
    responses((status = 204)))]
pub async fn ocultar(
    State(casos): Casos,
    Token(token): Token,
    Path((id, cita)): Path<(Uuid, Uuid)>,
    Cuerpo(c): Cuerpo<OcultarPeticion>,
) -> Result<StatusCode, ErrorApi> {
    casos.ocultar(&token, id, cita, c.oculta).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn calificaciones(casos: Arc<Calificaciones>) -> Router {
    Router::new()
        .route("/v1/barberias/{id}/calificaciones", get(listar))
        .route("/v1/barberias/{id}/calificaciones/{cita}", patch(ocultar))
        .with_state(casos)
}
