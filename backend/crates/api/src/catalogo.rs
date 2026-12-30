//! Rutas de servicios, barberos, perfil y ajustes. El permiso lo comprueba cada caso de uso.

use std::sync::Arc;

use application::{
    Ajustes, Barbero, Catalogo, DatosBarbero, DatosPerfil, DatosServicio, ErrorAcceso, Redes,
    Servicio,
};
use axum::{
    Json,
    body::Bytes,
    extract::{Path, State, rejection::BytesRejection},
    http::{StatusCode, header},
    response::IntoResponse,
};
use domain::{Jornada, leer_hora, texto_hora};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::admin::Cuerpo;
use crate::errores::ErrorApi;
use crate::identidad::Token;

type Casos = State<Arc<Catalogo>>;
type Archivo = Result<Bytes, BytesRejection>;

#[derive(Serialize, ToSchema)]
pub struct ServicioRespuesta {
    id: Uuid,
    nombre: String,
    duracion_min: i32,
    precio: i64,
    visible: bool,
    activo: bool,
}

impl From<Servicio> for ServicioRespuesta {
    fn from(s: Servicio) -> Self {
        Self {
            id: s.id,
            nombre: s.nombre,
            duracion_min: s.duracion_min,
            precio: s.precio,
            visible: s.visible,
            activo: s.activo,
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub struct ServicioPeticion {
    nombre: String,
    duracion_min: i32,
    precio: i64,
    visible: bool,
    activo: bool,
}

impl From<ServicioPeticion> for DatosServicio {
    fn from(p: ServicioPeticion) -> Self {
        Self {
            nombre: p.nombre,
            duracion_min: p.duracion_min,
            precio: p.precio,
            visible: p.visible,
            activo: p.activo,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct AccesoRespuesta {
    correo: String,
    activo: bool,
    es_dueno: bool,
}

/// Turno de un día, de 0 (lunes) a 6 (domingo). Las horas son `HH:MM`.
#[derive(Serialize, Deserialize, ToSchema)]
pub struct JornadaDato {
    dia: u8,
    entrada: String,
    salida: String,
    descanso_desde: Option<String>,
    descanso_hasta: Option<String>,
}

impl From<Jornada> for JornadaDato {
    fn from(j: Jornada) -> Self {
        Self {
            dia: j.dia,
            entrada: texto_hora(j.entrada),
            salida: texto_hora(j.salida),
            descanso_desde: j.descanso.map(|d| texto_hora(d.0)),
            descanso_hasta: j.descanso.map(|d| texto_hora(d.1)),
        }
    }
}

impl JornadaDato {
    fn leer(&self) -> Option<Jornada> {
        let descanso = match (&self.descanso_desde, &self.descanso_hasta) {
            (Some(desde), Some(hasta)) => Some((leer_hora(desde)?, leer_hora(hasta)?)),
            (None, None) => None,
            _ => return None,
        };
        Some(Jornada {
            dia: self.dia,
            entrada: leer_hora(&self.entrada)?,
            salida: leer_hora(&self.salida)?,
            descanso,
        })
    }
}

#[derive(Deserialize, ToSchema)]
pub struct HorarioPeticion {
    jornadas: Vec<JornadaDato>,
}

#[derive(Serialize, ToSchema)]
pub struct BarberoRespuesta {
    id: Uuid,
    nombre: String,
    color: i32,
    identificador: String,
    descripcion: String,
    especialidades: Vec<String>,
    instagram: Option<String>,
    tiktok: Option<String>,
    youtube: Option<String>,
    facebook: Option<String>,
    /// Ruta pública de la imagen.
    foto: Option<String>,
    activo: bool,
    servicios: Vec<Uuid>,
    acceso: Option<AccesoRespuesta>,
    es_mio: bool,
    horario: Vec<JornadaDato>,
}

impl From<Barbero> for BarberoRespuesta {
    fn from(b: Barbero) -> Self {
        Self {
            id: b.id,
            nombre: b.nombre,
            color: b.color,
            identificador: b.identificador,
            descripcion: b.descripcion,
            especialidades: b.especialidades,
            instagram: b.redes.instagram,
            tiktok: b.redes.tiktok,
            youtube: b.redes.youtube,
            facebook: b.redes.facebook,
            foto: b.foto.map(|nombre| format!("/v1/fotos/{nombre}")),
            activo: b.activo,
            servicios: b.servicios,
            acceso: b.acceso.map(|a| AccesoRespuesta {
                correo: a.correo,
                activo: a.activo,
                es_dueno: a.es_dueno,
            }),
            es_mio: b.es_mio,
            horario: b.horario.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub struct BarberoPeticion {
    nombre: String,
    color: i32,
    servicios: Vec<Uuid>,
    activo: bool,
    /// Solo al crear: liga la ficha a la cuenta de quien la pide.
    #[serde(default)]
    soy_yo: bool,
}

impl From<BarberoPeticion> for DatosBarbero {
    fn from(p: BarberoPeticion) -> Self {
        Self {
            nombre: p.nombre,
            color: p.color,
            servicios: p.servicios,
            activo: p.activo,
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub struct AccesoPeticion {
    correo: String,
}

#[derive(Deserialize, ToSchema)]
pub struct PerfilPeticion {
    descripcion: String,
    especialidades: Vec<String>,
    instagram: Option<String>,
    tiktok: Option<String>,
    youtube: Option<String>,
    facebook: Option<String>,
}

impl From<PerfilPeticion> for DatosPerfil {
    fn from(p: PerfilPeticion) -> Self {
        Self {
            descripcion: p.descripcion,
            especialidades: p.especialidades,
            redes: Redes {
                instagram: p.instagram,
                tiktok: p.tiktok,
                youtube: p.youtube,
                facebook: p.facebook,
            },
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub struct AjustesPeticion {
    nombre: String,
    whatsapp: Option<String>,
    intervalo_min: i32,
    confirma_sola: bool,
    plazo_cancelacion_h: i32,
    anticipacion_min: i32,
}

#[derive(Serialize, ToSchema)]
pub struct AjustesRespuesta {
    nombre: String,
    whatsapp: Option<String>,
    intervalo_min: i32,
    confirma_sola: bool,
    plazo_cancelacion_h: i32,
    anticipacion_min: i32,
}

impl From<Ajustes> for AjustesRespuesta {
    fn from(a: Ajustes) -> Self {
        Self {
            nombre: a.nombre,
            whatsapp: a.whatsapp,
            intervalo_min: a.intervalo_min,
            confirma_sola: a.confirma_sola,
            plazo_cancelacion_h: a.plazo_cancelacion_h,
            anticipacion_min: a.anticipacion_min,
        }
    }
}

type UnServicio = Result<Json<ServicioRespuesta>, ErrorApi>;
type UnBarbero = Result<Json<BarberoRespuesta>, ErrorApi>;
type UnosAjustes = Result<Json<AjustesRespuesta>, ErrorApi>;

#[utoipa::path(get, path = "/v1/barberias/{id}/servicios", params(("id" = Uuid, Path)),
    responses((status = 200, body = Vec<ServicioRespuesta>)))]
pub async fn servicios(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<ServicioRespuesta>>, ErrorApi> {
    let lista = casos.servicios(&token, id).await?;
    Ok(Json(lista.into_iter().map(Into::into).collect()))
}

#[utoipa::path(post, path = "/v1/barberias/{id}/servicios", params(("id" = Uuid, Path)),
    request_body = ServicioPeticion, responses((status = 201, body = ServicioRespuesta)))]
pub async fn crear_servicio(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Cuerpo(p): Cuerpo<ServicioPeticion>,
) -> Result<(StatusCode, Json<ServicioRespuesta>), ErrorApi> {
    let creado = casos.crear_servicio(&token, id, p.into()).await?;
    Ok((StatusCode::CREATED, Json(creado.into())))
}

#[utoipa::path(patch, path = "/v1/barberias/{id}/servicios/{sid}",
    params(("id" = Uuid, Path), ("sid" = Uuid, Path)),
    request_body = ServicioPeticion, responses((status = 200, body = ServicioRespuesta)))]
pub async fn cambiar_servicio(
    State(casos): Casos,
    Token(token): Token,
    Path((id, sid)): Path<(Uuid, Uuid)>,
    Cuerpo(p): Cuerpo<ServicioPeticion>,
) -> UnServicio {
    let cambiado = casos.cambiar_servicio(&token, id, sid, p.into()).await?;
    Ok(Json(cambiado.into()))
}

#[utoipa::path(get, path = "/v1/barberias/{id}/barberos", params(("id" = Uuid, Path)),
    responses((status = 200, body = Vec<BarberoRespuesta>)))]
pub async fn barberos(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<BarberoRespuesta>>, ErrorApi> {
    let lista = casos.barberos(&token, id).await?;
    Ok(Json(lista.into_iter().map(Into::into).collect()))
}

#[utoipa::path(post, path = "/v1/barberias/{id}/barberos", params(("id" = Uuid, Path)),
    request_body = BarberoPeticion, responses((status = 201, body = BarberoRespuesta)))]
pub async fn crear_barbero(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Cuerpo(p): Cuerpo<BarberoPeticion>,
) -> Result<(StatusCode, Json<BarberoRespuesta>), ErrorApi> {
    let soy_yo = p.soy_yo;
    let creado = casos.crear_barbero(&token, id, p.into(), soy_yo).await?;
    Ok((StatusCode::CREATED, Json(creado.into())))
}

#[utoipa::path(patch, path = "/v1/barberias/{id}/barberos/{bid}",
    params(("id" = Uuid, Path), ("bid" = Uuid, Path)),
    request_body = BarberoPeticion, responses((status = 200, body = BarberoRespuesta)))]
pub async fn cambiar_barbero(
    State(casos): Casos,
    Token(token): Token,
    Path((id, bid)): Path<(Uuid, Uuid)>,
    Cuerpo(p): Cuerpo<BarberoPeticion>,
) -> UnBarbero {
    let cambiado = casos.cambiar_barbero(&token, id, bid, p.into()).await?;
    Ok(Json(cambiado.into()))
}

#[utoipa::path(put, path = "/v1/barberias/{id}/barberos/{bid}/horario",
    params(("id" = Uuid, Path), ("bid" = Uuid, Path)),
    request_body = HorarioPeticion, responses((status = 200, body = BarberoRespuesta)))]
pub async fn cambiar_horario(
    State(casos): Casos,
    Token(token): Token,
    Path((id, bid)): Path<(Uuid, Uuid)>,
    Cuerpo(p): Cuerpo<HorarioPeticion>,
) -> UnBarbero {
    let semana = p
        .jornadas
        .iter()
        .map(JornadaDato::leer)
        .collect::<Option<Vec<_>>>()
        .ok_or(ErrorAcceso::DatoNoValido("horario"))?;
    let barbero = casos.cambiar_horario(&token, id, bid, semana).await?;
    Ok(Json(barbero.into()))
}

#[utoipa::path(put, path = "/v1/barberias/{id}/barberos/{bid}/acceso",
    params(("id" = Uuid, Path), ("bid" = Uuid, Path)),
    request_body = AccesoPeticion, responses((status = 200, body = BarberoRespuesta)))]
pub async fn dar_acceso(
    State(casos): Casos,
    Token(token): Token,
    Path((id, bid)): Path<(Uuid, Uuid)>,
    Cuerpo(p): Cuerpo<AccesoPeticion>,
) -> UnBarbero {
    let barbero = casos.dar_acceso(&token, id, bid, &p.correo).await?;
    Ok(Json(barbero.into()))
}

#[utoipa::path(delete, path = "/v1/barberias/{id}/barberos/{bid}/acceso",
    params(("id" = Uuid, Path), ("bid" = Uuid, Path)),
    responses((status = 200, body = BarberoRespuesta)))]
pub async fn quitar_acceso(
    State(casos): Casos,
    Token(token): Token,
    Path((id, bid)): Path<(Uuid, Uuid)>,
) -> UnBarbero {
    Ok(Json(casos.quitar_acceso(&token, id, bid).await?.into()))
}

#[utoipa::path(patch, path = "/v1/barberias/{id}/barberos/{bid}/perfil",
    params(("id" = Uuid, Path), ("bid" = Uuid, Path)),
    request_body = PerfilPeticion, responses((status = 200, body = BarberoRespuesta)))]
pub async fn cambiar_perfil(
    State(casos): Casos,
    Token(token): Token,
    Path((id, bid)): Path<(Uuid, Uuid)>,
    Cuerpo(p): Cuerpo<PerfilPeticion>,
) -> UnBarbero {
    let barbero = casos.cambiar_perfil(&token, id, bid, p.into()).await?;
    Ok(Json(barbero.into()))
}

#[utoipa::path(put, path = "/v1/barberias/{id}/barberos/{bid}/foto",
    params(("id" = Uuid, Path), ("bid" = Uuid, Path)),
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = 200, body = BarberoRespuesta)))]
pub async fn poner_foto(
    State(casos): Casos,
    Token(token): Token,
    Path((id, bid)): Path<(Uuid, Uuid)>,
    archivo: Archivo,
) -> UnBarbero {
    // Un archivo que pasa del límite llega vacío: el caso de uso lo rechaza igual,
    // después de comprobar el permiso.
    let bytes = archivo.unwrap_or_default();
    Ok(Json(
        casos.poner_foto(&token, id, bid, &bytes).await?.into(),
    ))
}

#[utoipa::path(delete, path = "/v1/barberias/{id}/barberos/{bid}/foto",
    params(("id" = Uuid, Path), ("bid" = Uuid, Path)),
    responses((status = 200, body = BarberoRespuesta)))]
pub async fn quitar_foto(
    State(casos): Casos,
    Token(token): Token,
    Path((id, bid)): Path<(Uuid, Uuid)>,
) -> UnBarbero {
    Ok(Json(casos.quitar_foto(&token, id, bid).await?.into()))
}

#[utoipa::path(get, path = "/v1/fotos/{nombre}", params(("nombre" = String, Path)),
    responses((status = 200, description = "La imagen")))]
pub async fn foto(
    State(casos): Casos,
    Path(nombre): Path<String>,
) -> Result<impl IntoResponse, ErrorApi> {
    let (tipo, bytes) = casos.foto(&nombre).await?;
    // El nombre cambia con cada foto, así que se puede guardar para siempre.
    let cabeceras = [
        (header::CONTENT_TYPE, tipo.mime()),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
    ];
    Ok((cabeceras, bytes))
}

#[utoipa::path(get, path = "/v1/barberias/{id}/ajustes", params(("id" = Uuid, Path)),
    responses((status = 200, body = AjustesRespuesta)))]
pub async fn ajustes(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> UnosAjustes {
    Ok(Json(casos.ajustes(&token, id).await?.into()))
}

#[utoipa::path(patch, path = "/v1/barberias/{id}/ajustes", params(("id" = Uuid, Path)),
    request_body = AjustesPeticion, responses((status = 200, body = AjustesRespuesta)))]
pub async fn cambiar_ajustes(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Cuerpo(p): Cuerpo<AjustesPeticion>,
) -> UnosAjustes {
    let ajustes = Ajustes {
        nombre: p.nombre,
        whatsapp: p.whatsapp,
        intervalo_min: p.intervalo_min,
        confirma_sola: p.confirma_sola,
        plazo_cancelacion_h: p.plazo_cancelacion_h,
        anticipacion_min: p.anticipacion_min,
    };
    Ok(Json(
        casos.cambiar_ajustes(&token, id, ajustes).await?.into(),
    ))
}
