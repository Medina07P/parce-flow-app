//! Rutas de días libres y permisos. El permiso de acceso lo comprueba cada caso de uso.

use std::sync::Arc;

use application::{DatosPermiso, ErrorAcceso, Permiso, Permisos};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use domain::{AccionPermiso, EstadoPermiso, Fecha, Periodo, leer_hora, texto_hora};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::admin::Cuerpo;
use crate::errores::ErrorApi;
use crate::identidad::Token;

type Casos = State<Arc<Permisos>>;

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
#[allow(dead_code)]
enum EstadoPermisoCodigo {
    Pendiente,
    Aprobado,
    Rechazado,
    Anulado,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Accion {
    Aprobar,
    Rechazar,
    Anular,
    Retirar,
}

/// Fechas `AAAA-MM-DD` y horas `HH:MM`; instantes en UTC.
#[derive(Serialize, ToSchema)]
pub struct PermisoRespuesta {
    id: Uuid,
    barbero_id: Option<Uuid>,
    /// Nombre del barbero; sin él, es toda la barbería.
    barbero: Option<String>,
    desde: String,
    hasta: String,
    hora_desde: Option<String>,
    hora_hasta: Option<String>,
    motivo: String,
    #[schema(value_type = EstadoPermisoCodigo)]
    estado: &'static str,
    respuesta: String,
    es_mio: bool,
    pedido_por_dueno: bool,
    solicitado_en: String,
    respondido_en: Option<String>,
    anulado_en: Option<String>,
}

impl From<Permiso> for PermisoRespuesta {
    fn from(p: Permiso) -> Self {
        let (barbero_id, barbero) = p.barbero.unzip();
        Self {
            id: p.id,
            barbero_id,
            barbero,
            desde: p.periodo.desde.to_string(),
            hasta: p.periodo.hasta.to_string(),
            hora_desde: p.periodo.horas.map(|h| texto_hora(h.0)),
            hora_hasta: p.periodo.horas.map(|h| texto_hora(h.1)),
            motivo: p.motivo,
            estado: EstadoPermiso::codigo(p.estado),
            respuesta: p.respuesta,
            es_mio: p.es_mio,
            pedido_por_dueno: p.pedido_por_dueno,
            solicitado_en: p.solicitado_en,
            respondido_en: p.respondido_en,
            anulado_en: p.anulado_en,
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub struct PermisoPeticion {
    /// Vacío para toda la barbería.
    barbero_id: Option<Uuid>,
    desde: String,
    hasta: String,
    hora_desde: Option<String>,
    hora_hasta: Option<String>,
    motivo: String,
}

impl PermisoPeticion {
    fn leer(self) -> Result<DatosPermiso, ErrorAcceso> {
        let fecha =
            |texto: &str| Fecha::desde_iso(texto).ok_or(ErrorAcceso::DatoNoValido("fechas"));
        let hora = |texto: &str| leer_hora(texto).ok_or(ErrorAcceso::DatoNoValido("horas"));
        let horas = match (&self.hora_desde, &self.hora_hasta) {
            (Some(desde), Some(hasta)) => Some((hora(desde)?, hora(hasta)?)),
            (None, None) => None,
            _ => return Err(ErrorAcceso::DatoNoValido("horas")),
        };
        Ok(DatosPermiso {
            barbero: self.barbero_id,
            periodo: Periodo {
                desde: fecha(&self.desde)?,
                hasta: fecha(&self.hasta)?,
                horas,
            },
            motivo: self.motivo,
        })
    }
}

#[derive(Deserialize, ToSchema)]
pub struct RespuestaPeticion {
    accion: Accion,
    #[serde(default)]
    respuesta: String,
}

#[utoipa::path(get, path = "/v1/barberias/{id}/permisos", params(("id" = Uuid, Path)),
    responses((status = 200, body = Vec<PermisoRespuesta>)))]
pub async fn listar(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<PermisoRespuesta>>, ErrorApi> {
    let lista = casos.listar(&token, id).await?;
    Ok(Json(lista.into_iter().map(Into::into).collect()))
}

#[utoipa::path(post, path = "/v1/barberias/{id}/permisos", params(("id" = Uuid, Path)),
    request_body = PermisoPeticion, responses((status = 201, body = PermisoRespuesta)))]
pub async fn crear(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Cuerpo(p): Cuerpo<PermisoPeticion>,
) -> Result<(StatusCode, Json<PermisoRespuesta>), ErrorApi> {
    let creado = casos.crear(&token, id, p.leer()?).await?;
    Ok((StatusCode::CREATED, Json(creado.into())))
}

#[utoipa::path(patch, path = "/v1/barberias/{id}/permisos/{pid}",
    params(("id" = Uuid, Path), ("pid" = Uuid, Path)),
    request_body = RespuestaPeticion, responses((status = 200, body = PermisoRespuesta)))]
pub async fn responder(
    State(casos): Casos,
    Token(token): Token,
    Path((id, pid)): Path<(Uuid, Uuid)>,
    Cuerpo(p): Cuerpo<RespuestaPeticion>,
) -> Result<Json<PermisoRespuesta>, ErrorApi> {
    let accion = match p.accion {
        Accion::Aprobar => AccionPermiso::Aprobar,
        Accion::Rechazar => AccionPermiso::Rechazar,
        Accion::Anular => AccionPermiso::Anular,
        Accion::Retirar => AccionPermiso::Retirar,
    };
    let permiso = casos
        .responder(&token, id, pid, accion, &p.respuesta)
        .await?;
    Ok(Json(permiso.into()))
}
