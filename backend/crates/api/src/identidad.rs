use std::sync::Arc;

use application::{ErrorAcceso, Identidades};
use axum::{
    Json,
    extract::{FromRequestParts, Path, State},
    http::{header, request::Parts},
};
use serde::Serialize;
use uuid::Uuid;

use crate::errores::ErrorApi;

/// Token de la cabecera `Authorization: Bearer`. Sin él no hay acceso.
pub struct Token(String);

impl<S: Send + Sync> FromRequestParts<S> for Token {
    type Rejection = ErrorApi;

    async fn from_request_parts(partes: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        partes
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .map(|t| Token(t.to_owned()))
            .ok_or_else(|| ErrorAcceso::SinSesion.into())
    }
}

#[derive(Serialize)]
pub struct BarberiaResumen {
    id: Uuid,
    slug: String,
    nombre: String,
    rol: &'static str,
}

#[derive(Serialize)]
pub struct YoRespuesta {
    correo: String,
    es_superadmin: bool,
    barberias: Vec<BarberiaResumen>,
}

#[derive(Serialize)]
pub struct PanelRespuesta {
    id: Uuid,
    slug: String,
    nombre: String,
    rol: &'static str,
    estado: &'static str,
}

pub async fn yo(
    State(casos): State<Arc<Identidades>>,
    Token(token): Token,
) -> Result<Json<YoRespuesta>, ErrorApi> {
    let yo = casos.yo(&token).await?;
    let barberias = yo
        .barberias
        .into_iter()
        .map(|m| BarberiaResumen {
            id: m.barberia_id,
            slug: m.slug,
            nombre: m.nombre,
            rol: m.rol.codigo(),
        })
        .collect();
    Ok(Json(YoRespuesta {
        correo: yo.correo,
        es_superadmin: yo.es_superadmin,
        barberias,
    }))
}

pub async fn panel(
    State(casos): State<Arc<Identidades>>,
    token: Token,
    Path(id): Path<Uuid>,
) -> Result<Json<PanelRespuesta>, ErrorApi> {
    let p = casos.panel(&token.0, id).await?;
    Ok(Json(PanelRespuesta {
        id: p.id,
        slug: p.slug,
        nombre: p.nombre,
        rol: p.rol.codigo(),
        estado: p.estado.codigo(),
    }))
}
