//! «Mi página»: la marca de la barbería. El permiso lo comprueba cada caso de uso.

use std::sync::Arc;

use application::{DatosPagina, ImagenLocal, MiPagina, PaginaLocal, Redes};
use axum::{
    Json, Router,
    body::Bytes,
    extract::{DefaultBodyLimit, Path, State, rejection::BytesRejection},
    routing::{get, put},
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::MAX_CUERPO_FOTO;
use crate::errores::ErrorApi;
use crate::identidad::Token;

type Casos = State<Arc<PaginaLocal>>;
type UnaPagina = Result<Json<PaginaRespuesta>, ErrorApi>;
type Archivo = Result<Bytes, BytesRejection>;

#[derive(Serialize, ToSchema)]
pub struct PaginaRespuesta {
    descripcion: String,
    direccion: String,
    mapa: Option<String>,
    instagram: Option<String>,
    tiktok: Option<String>,
    youtube: Option<String>,
    facebook: Option<String>,
    paleta: String,
    fondo: Option<String>,
    /// Ruta pública de la imagen.
    logo: Option<String>,
    /// Ruta pública de la imagen.
    portada: Option<String>,
}

impl From<MiPagina> for PaginaRespuesta {
    fn from(p: MiPagina) -> Self {
        let ruta = |nombre: String| format!("/v1/fotos/{nombre}");
        Self {
            descripcion: p.datos.descripcion,
            direccion: p.datos.direccion,
            mapa: p.datos.mapa,
            instagram: p.datos.redes.instagram,
            tiktok: p.datos.redes.tiktok,
            youtube: p.datos.redes.youtube,
            facebook: p.datos.redes.facebook,
            paleta: p.datos.paleta,
            fondo: p.datos.fondo,
            logo: p.logo.map(ruta),
            portada: p.portada.map(ruta),
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub struct PaginaPeticion {
    descripcion: String,
    direccion: String,
    mapa: Option<String>,
    instagram: Option<String>,
    tiktok: Option<String>,
    youtube: Option<String>,
    facebook: Option<String>,
    paleta: String,
    fondo: Option<String>,
}

#[utoipa::path(get, path = "/v1/barberias/{id}/pagina", params(("id" = Uuid, Path)),
    responses((status = 200, body = PaginaRespuesta)))]
pub async fn ver(State(casos): Casos, Token(token): Token, Path(id): Path<Uuid>) -> UnaPagina {
    Ok(Json(casos.ver(&token, id).await?.into()))
}

#[utoipa::path(patch, path = "/v1/barberias/{id}/pagina", params(("id" = Uuid, Path)),
    request_body = PaginaPeticion, responses((status = 200, body = PaginaRespuesta)))]
pub async fn guardar(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Json(p): Json<PaginaPeticion>,
) -> UnaPagina {
    let datos = DatosPagina {
        descripcion: p.descripcion,
        direccion: p.direccion,
        mapa: p.mapa,
        redes: Redes {
            instagram: p.instagram,
            tiktok: p.tiktok,
            youtube: p.youtube,
            facebook: p.facebook,
        },
        paleta: p.paleta,
        fondo: p.fondo,
    };
    Ok(Json(casos.guardar(&token, id, datos).await?.into()))
}

/// Un archivo que pasa del límite llega vacío: el caso de uso lo rechaza igual,
/// después de comprobar el permiso.
async fn poner(
    casos: &PaginaLocal,
    token: &str,
    id: Uuid,
    cual: ImagenLocal,
    archivo: Archivo,
) -> UnaPagina {
    let bytes = archivo.unwrap_or_default();
    Ok(Json(casos.poner(token, id, cual, &bytes).await?.into()))
}

#[utoipa::path(put, path = "/v1/barberias/{id}/pagina/logo", params(("id" = Uuid, Path)),
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = 200, body = PaginaRespuesta)))]
pub async fn poner_logo(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    archivo: Archivo,
) -> UnaPagina {
    poner(&casos, &token, id, ImagenLocal::Logo, archivo).await
}

#[utoipa::path(put, path = "/v1/barberias/{id}/pagina/portada", params(("id" = Uuid, Path)),
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = 200, body = PaginaRespuesta)))]
pub async fn poner_portada(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    archivo: Archivo,
) -> UnaPagina {
    poner(&casos, &token, id, ImagenLocal::Portada, archivo).await
}

#[utoipa::path(delete, path = "/v1/barberias/{id}/pagina/logo", params(("id" = Uuid, Path)),
    responses((status = 200, body = PaginaRespuesta)))]
pub async fn quitar_logo(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> UnaPagina {
    Ok(Json(
        casos.quitar(&token, id, ImagenLocal::Logo).await?.into(),
    ))
}

#[utoipa::path(delete, path = "/v1/barberias/{id}/pagina/portada", params(("id" = Uuid, Path)),
    responses((status = 200, body = PaginaRespuesta)))]
pub async fn quitar_portada(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> UnaPagina {
    Ok(Json(
        casos.quitar(&token, id, ImagenLocal::Portada).await?.into(),
    ))
}

pub fn pagina(casos: Arc<PaginaLocal>) -> Router {
    let imagen = || DefaultBodyLimit::max(MAX_CUERPO_FOTO);
    Router::new()
        .route("/v1/barberias/{id}/pagina", get(ver).patch(guardar))
        .route(
            "/v1/barberias/{id}/pagina/logo",
            put(poner_logo).delete(quitar_logo).layer(imagen()),
        )
        .route(
            "/v1/barberias/{id}/pagina/portada",
            put(poner_portada).delete(quitar_portada).layer(imagen()),
        )
        .with_state(casos)
}
