//! El portafolio del barbero. El permiso lo comprueba cada caso de uso.

use std::sync::Arc;

use application::{Album, Envio, ErrorAcceso, Medio, Portafolio, Publicacion, Reproductor};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Multipart, Path, State, multipart::MultipartRejection},
    http::StatusCode,
    routing::{delete, get},
};
use domain::MAX_PUBLICACIONES;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::MAX_CUERPO_FOTO;
use crate::errores::ErrorApi;
use crate::identidad::Token;

type Casos = State<Arc<Portafolio>>;
type UnAlbum = Result<Json<AlbumRespuesta>, ErrorApi>;
type Formulario = Result<Multipart, MultipartRejection>;

#[derive(Serialize, ToSchema)]
pub struct PublicacionDato {
    id: Uuid,
    /// `youtube`, `tiktok`, `instagram`, `facebook`, `drive` o `web`; vacía en una foto.
    red: Option<String>,
    enlace: Option<String>,
    /// Lo que va en el reproductor; vacío en una foto o si del enlace no sale uno.
    reproductor: Option<String>,
    /// El reproductor es un archivo de video, no una página.
    archivo: bool,
    /// Ruta pública de la imagen.
    portada: String,
    texto: String,
}

impl From<Publicacion> for PublicacionDato {
    fn from(p: Publicacion) -> Self {
        let (red, enlace, reproductor, archivo) = match p.medio {
            Medio::Foto => (None, None, None, false),
            Medio::Video { red, enlace } => {
                let reproductor = domain::reproductor(red, &enlace);
                let red = Some(red.codigo().to_owned());
                (red, Some(enlace), reproductor, false)
            }
            Medio::Web {
                enlace,
                reproductor,
            } => {
                let (reproductor, archivo) = match reproductor {
                    Some(Reproductor::Archivo(r)) => (Some(r), true),
                    Some(Reproductor::Marco(r)) => (Some(r), false),
                    None => (None, false),
                };
                let red = Some("web".to_owned());
                (red, Some(enlace), reproductor, archivo)
            }
        };
        Self {
            id: p.id,
            red,
            enlace,
            reproductor,
            archivo,
            portada: format!("/v1/fotos/{}", p.portada),
            texto: p.texto,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct AlbumRespuesta {
    publicaciones: Vec<PublicacionDato>,
    permiso_confirmado: bool,
    maximo: usize,
}

impl From<Album> for AlbumRespuesta {
    fn from(a: Album) -> Self {
        Self {
            publicaciones: a.publicaciones.into_iter().map(Into::into).collect(),
            permiso_confirmado: a.permiso_confirmado,
            maximo: MAX_PUBLICACIONES,
        }
    }
}

/// Solo para el contrato: los campos del formulario.
#[derive(ToSchema)]
#[allow(dead_code)]
pub struct PublicacionPeticion {
    /// La foto, o la portada de un video.
    #[schema(value_type = Option<String>, format = Binary)]
    imagen: Option<Vec<u8>>,
    enlace: Option<String>,
    texto: Option<String>,
    /// `si` al confirmar el permiso de las personas que aparecen.
    acepta: Option<String>,
}

/// Lo que no se pueda leer llega vacío: el caso de uso lo rechaza igual, después de
/// comprobar el permiso.
async fn leer(mut formulario: Multipart) -> Envio {
    let mut envio = Envio {
        enlace: None,
        imagen: None,
        texto: String::new(),
        acepta: false,
    };
    loop {
        let campo = match formulario.next_field().await {
            Ok(Some(campo)) => campo,
            Ok(None) => break,
            // Casi siempre es el cuerpo que pasó del límite, y puede fallar
            // antes de llegar al campo de la imagen.
            Err(_) => {
                envio.imagen = Some(Vec::new());
                break;
            }
        };
        match campo.name() {
            Some("imagen") => match campo.bytes().await {
                Ok(bytes) => envio.imagen = Some(bytes.to_vec()),
                Err(_) => {
                    envio.imagen = Some(Vec::new());
                    break;
                }
            },
            Some("enlace") => envio.enlace = campo.text().await.ok(),
            Some("texto") => envio.texto = campo.text().await.unwrap_or_default(),
            Some("acepta") => envio.acepta = campo.text().await.is_ok_and(|v| v == "si"),
            _ => {}
        }
    }
    envio
}

#[utoipa::path(get, path = "/v1/barberias/{id}/barberos/{bid}/portafolio",
    params(("id" = Uuid, Path), ("bid" = Uuid, Path)),
    responses((status = 200, body = AlbumRespuesta)))]
pub async fn album(
    State(casos): Casos,
    Token(token): Token,
    Path((id, bid)): Path<(Uuid, Uuid)>,
) -> UnAlbum {
    Ok(Json(casos.album(&token, id, bid).await?.into()))
}

#[utoipa::path(post, path = "/v1/barberias/{id}/barberos/{bid}/portafolio",
    params(("id" = Uuid, Path), ("bid" = Uuid, Path)),
    request_body(content = PublicacionPeticion, content_type = "multipart/form-data"),
    responses((status = 201, body = AlbumRespuesta)))]
pub async fn publicar(
    State(casos): Casos,
    Token(token): Token,
    Path((id, bid)): Path<(Uuid, Uuid)>,
    formulario: Formulario,
) -> Result<(StatusCode, Json<AlbumRespuesta>), ErrorApi> {
    let formulario = formulario.map_err(|_| ErrorAcceso::DatoNoValido("formulario"))?;
    let envio = leer(formulario).await;
    let album = casos.publicar(&token, id, bid, envio).await?;
    Ok((StatusCode::CREATED, Json(album.into())))
}

#[utoipa::path(delete, path = "/v1/barberias/{id}/barberos/{bid}/portafolio/{pid}",
    params(("id" = Uuid, Path), ("bid" = Uuid, Path), ("pid" = Uuid, Path)),
    responses((status = 200, body = AlbumRespuesta)))]
pub async fn quitar(
    State(casos): Casos,
    Token(token): Token,
    Path((id, bid, pid)): Path<(Uuid, Uuid, Uuid)>,
) -> UnAlbum {
    Ok(Json(casos.quitar(&token, id, bid, pid).await?.into()))
}

pub fn portafolio(casos: Arc<Portafolio>) -> Router {
    Router::new()
        .route(
            "/v1/barberias/{id}/barberos/{bid}/portafolio",
            get(album)
                .post(publicar)
                .layer(DefaultBodyLimit::max(MAX_CUERPO_FOTO)),
        )
        .route(
            "/v1/barberias/{id}/barberos/{bid}/portafolio/{pid}",
            delete(quitar),
        )
        .with_state(casos)
}
