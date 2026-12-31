//! Rutas del enlace de la cita, sin sesión. El código llega en una cabecera: no se registra.

use application::{ErrorAcceso, VistaEnlace};
use axum::{
    Json,
    extract::State,
    http::{Extensions, HeaderMap},
};
use domain::{Calificable, texto_hora};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::admin::Cuerpo;
use crate::agenda::{EstadoCitaCodigo, QuienCancelaCodigo};
use crate::errores::ErrorApi;
use crate::fidelidad::AvanceDato;
use crate::publico::Publico;

type Estado = State<std::sync::Arc<Publico>>;

const CABECERA: &str = "x-codigo-cita";

pub(crate) fn codigo(cabeceras: &HeaderMap) -> Result<&str, ErrorApi> {
    cabeceras
        .get(CABECERA)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| ErrorAcceso::CitaNoEncontrada.into())
}

#[derive(Serialize, ToSchema)]
pub struct EnlaceRespuesta {
    slug: String,
    barberia: String,
    /// Nombre del archivo.
    logo: Option<String>,
    paleta: String,
    fondo: Option<String>,
    direccion: String,
    mapa: Option<String>,
    whatsapp: Option<String>,
    moneda: String,
    /// Solo el primer nombre.
    nombre: String,
    servicio_id: Uuid,
    /// En orden; `servicio_id` es el primero.
    servicios: Vec<Uuid>,
    servicio: String,
    barbero_id: Uuid,
    barbero: String,
    precio: i64,
    duracion_min: i32,
    fecha: String,
    hora: String,
    inicio_utc: String,
    /// Hoy en la zona de la barbería.
    hoy: String,
    estado: EstadoCitaCodigo,
    cancelada_por: Option<QuienCancelaCodigo>,
    asiste: bool,
    movida: bool,
    pasada: bool,
    en_plazo: bool,
    recibe_reservas: bool,
    /// Solo en una cita atendida.
    fidelidad: Option<AvanceDato>,
    anuncia_premios: bool,
    cancelar_hasta_fecha: String,
    cancelar_hasta_hora: String,
    calificable: CalificableCodigo,
    /// Solo cuando ya la hizo.
    calificacion: Option<CalificacionDato>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CalificableCodigo {
    Disponible,
    Hecha,
    Vencida,
    No,
}

#[derive(Serialize, ToSchema)]
pub struct CalificacionDato {
    estrellas: u8,
    comentario: String,
}

#[derive(Deserialize, ToSchema)]
pub struct CalificacionPeticion {
    estrellas: i64,
    #[serde(default)]
    comentario: String,
}

impl From<VistaEnlace> for EnlaceRespuesta {
    fn from(v: VistaEnlace) -> Self {
        let c = v.cita;
        let calificable = match v.calificable {
            Calificable::Disponible => CalificableCodigo::Disponible,
            Calificable::Hecha => CalificableCodigo::Hecha,
            Calificable::Vencida => CalificableCodigo::Vencida,
            Calificable::No => CalificableCodigo::No,
        };
        let hecha = matches!(v.calificable, Calificable::Hecha);
        Self {
            calificable,
            calificacion: c.calificacion.filter(|_| hecha).map(|k| CalificacionDato {
                estrellas: k.estrellas,
                comentario: k.comentario,
            }),
            slug: c.slug,
            barberia: c.barberia,
            logo: c.logo,
            paleta: c.paleta,
            fondo: c.fondo,
            direccion: c.direccion,
            mapa: c.mapa,
            whatsapp: c.whatsapp,
            moneda: c.moneda,
            nombre: c.nombre,
            servicio_id: c.servicio_id,
            servicios: c.servicios,
            servicio: c.servicio,
            barbero_id: c.barbero_id,
            barbero: c.barbero,
            precio: c.precio,
            duracion_min: c.duracion_min,
            fecha: c.fecha.to_string(),
            hora: texto_hora(c.inicio),
            inicio_utc: c.inicio_utc,
            hoy: v.hoy.to_string(),
            estado: c.estado.into(),
            cancelada_por: c.cancelada_por.map(Into::into),
            asiste: c.asiste,
            movida: c.movida,
            pasada: v.pasada,
            en_plazo: v.en_plazo,
            recibe_reservas: v.recibe_reservas,
            fidelidad: v.fidelidad.map(Into::into),
            anuncia_premios: v.anuncia_premios,
            cancelar_hasta_fecha: v.cancelar_hasta.0.to_string(),
            cancelar_hasta_hora: texto_hora(v.cancelar_hasta.1),
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub struct AccionPeticion {
    /// El `inicio_utc` que mostraba la página.
    visto: String,
}

#[utoipa::path(get, path = "/v1/publico/cita", params(("X-Codigo-Cita" = String, Header)),
    responses((status = 200, body = EnlaceRespuesta)))]
pub async fn ver(
    State(p): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
) -> Result<Json<EnlaceRespuesta>, ErrorApi> {
    p.contar_consulta(&cabeceras, &extensiones)?;
    Ok(Json(p.enlaces.ver(codigo(&cabeceras)?).await?.into()))
}

#[utoipa::path(post, path = "/v1/publico/cita/asistencia",
    params(("X-Codigo-Cita" = String, Header)), request_body = AccionPeticion,
    responses((status = 200, body = EnlaceRespuesta)))]
pub async fn asistencia(
    State(p): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Cuerpo(c): Cuerpo<AccionPeticion>,
) -> Result<Json<EnlaceRespuesta>, ErrorApi> {
    p.contar_accion(&cabeceras, &extensiones)?;
    let vista = p.enlaces.confirmar(codigo(&cabeceras)?, &c.visto).await?;
    Ok(Json(vista.into()))
}

#[utoipa::path(post, path = "/v1/publico/cita/cancelacion",
    params(("X-Codigo-Cita" = String, Header)), request_body = AccionPeticion,
    responses((status = 200, body = EnlaceRespuesta)))]
pub async fn cancelacion(
    State(p): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Cuerpo(c): Cuerpo<AccionPeticion>,
) -> Result<Json<EnlaceRespuesta>, ErrorApi> {
    p.contar_accion(&cabeceras, &extensiones)?;
    let vista = p.enlaces.cancelar(codigo(&cabeceras)?, &c.visto).await?;
    Ok(Json(vista.into()))
}

#[utoipa::path(post, path = "/v1/publico/cita/calificacion",
    params(("X-Codigo-Cita" = String, Header)), request_body = CalificacionPeticion,
    responses((status = 200, body = EnlaceRespuesta)))]
pub async fn calificacion(
    State(p): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Cuerpo(c): Cuerpo<CalificacionPeticion>,
) -> Result<Json<EnlaceRespuesta>, ErrorApi> {
    p.contar_accion(&cabeceras, &extensiones)?;
    let codigo = codigo(&cabeceras)?;
    let vista = p
        .enlaces
        .calificar(codigo, c.estrellas, &c.comentario)
        .await?;
    Ok(Json(vista.into()))
}
