//! Fidelidad (spec 17).

use std::sync::Arc;

use application::{
    Beneficio, Configuracion, CumpleDeCita, Cumpleanero, ErrorAcceso, Fidelidad, FidelidadDeCita,
    FidelidadDeCliente,
};
use axum::{
    Json, Router,
    extract::{Path, State},
    routing::{get, post},
};
use domain::{Cortesia, Programa, leer_cortesia};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::admin::Cuerpo;
use crate::errores::ErrorApi;
use crate::identidad::Token;

#[derive(Serialize, Deserialize, ToSchema)]
pub struct ProgramaDato {
    activo: bool,
    cortes: u8,
    descuento: u8,
    reinicio_meses: Option<u8>,
    servicios: Vec<Uuid>,
    #[serde(default)]
    cumple: Option<CortesiaDato>,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct CortesiaDato {
    pub(crate) descuento: Option<u8>,
    pub(crate) texto: Option<String>,
}

impl From<Cortesia> for CortesiaDato {
    fn from(c: Cortesia) -> Self {
        match c {
            Cortesia::Descuento(d) => Self {
                descuento: Some(d),
                texto: None,
            },
            Cortesia::Texto(t) => Self {
                descuento: None,
                texto: Some(t),
            },
        }
    }
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy)]
pub struct CumpleDato {
    pub(crate) dia: u8,
    pub(crate) mes: u8,
}

#[derive(Deserialize, ToSchema)]
pub struct CumplePeticion {
    cumple: Option<CumpleDato>,
}

#[derive(Serialize, ToSchema)]
pub struct CumpleCitaDato {
    descuento: Option<u8>,
    texto: Option<String>,
    aplicado: bool,
    valor: Option<i64>,
}

impl From<CumpleDeCita> for CumpleCitaDato {
    fn from(c: CumpleDeCita) -> Self {
        Self {
            descuento: c.descuento,
            texto: c.texto,
            aplicado: c.aplicado,
            valor: c.valor,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct CumpleaneroDato {
    id: Uuid,
    nombre: String,
    apellido: String,
    celular: String,
    hasta: String,
    descuento: Option<u8>,
    texto: Option<String>,
    entregada: bool,
}

impl From<Cumpleanero> for CumpleaneroDato {
    fn from(c: Cumpleanero) -> Self {
        Self {
            id: c.id,
            nombre: c.nombre,
            apellido: c.apellido,
            celular: c.celular,
            hasta: c.hasta.to_string(),
            descuento: c.descuento,
            texto: c.texto,
            entregada: c.entregada,
        }
    }
}

impl From<Configuracion> for ProgramaDato {
    fn from(c: Configuracion) -> Self {
        let p = c.programa;
        Self {
            activo: p.activo,
            cortes: p.cortes,
            descuento: p.descuento,
            reinicio_meses: p.reinicio_meses,
            servicios: c.servicios,
            cumple: c.cortesia.map(Into::into),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct PremioAplicado {
    descuento: u8,
    valor: i64,
}

#[derive(Serialize, ToSchema)]
pub struct FidelidadCitaRespuesta {
    activo: bool,
    sellos: u32,
    cortes: u8,
    premio: Option<u8>,
    aplicado: Option<PremioAplicado>,
    participa: bool,
    ganado: Option<u8>,
    cumple: Option<CumpleCitaDato>,
}

impl From<FidelidadDeCita> for FidelidadCitaRespuesta {
    fn from(f: FidelidadDeCita) -> Self {
        Self {
            activo: f.activo,
            sellos: f.sellos,
            cortes: f.cortes,
            premio: f.premio,
            aplicado: f
                .aplicado
                .map(|(descuento, valor)| PremioAplicado { descuento, valor }),
            participa: f.participa,
            ganado: f.ganado,
            cumple: f.cumple.map(Into::into),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct PremioClienteRespuesta {
    descuento: Option<u8>,
    texto: Option<String>,
    cumple: bool,
    ganado: String,
    usado: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct FidelidadClienteRespuesta {
    activo: bool,
    sellos: u32,
    cortes: u8,
    premios: Vec<PremioClienteRespuesta>,
    cumple: Option<CumpleDato>,
    pide_cumple: bool,
}

impl From<FidelidadDeCliente> for FidelidadClienteRespuesta {
    fn from(f: FidelidadDeCliente) -> Self {
        Self {
            activo: f.activo,
            sellos: f.sellos,
            cortes: f.cortes,
            cumple: f.cumple.map(|(dia, mes)| CumpleDato { dia, mes }),
            pide_cumple: f.pide_cumple,
            premios: f
                .premios
                .into_iter()
                .map(|p| PremioClienteRespuesta {
                    descuento: p.descuento,
                    texto: p.texto,
                    cumple: p.cumple,
                    ganado: p.ganado.to_string(),
                    usado: p.usado.map(|d| d.to_string()),
                })
                .collect(),
        }
    }
}

type Casos = State<Arc<Fidelidad>>;

#[utoipa::path(get, path = "/v1/barberias/{id}/fidelidad",
    params(("id" = Uuid, Path)), responses((status = 200, body = ProgramaDato)))]
pub async fn programa(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> Result<Json<ProgramaDato>, ErrorApi> {
    Ok(Json(casos.programa(&token, id).await?.into()))
}

#[utoipa::path(put, path = "/v1/barberias/{id}/fidelidad",
    params(("id" = Uuid, Path)), request_body = ProgramaDato,
    responses((status = 200, body = ProgramaDato)))]
pub async fn guardar_programa(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Cuerpo(p): Cuerpo<ProgramaDato>,
) -> Result<Json<ProgramaDato>, ErrorApi> {
    let programa = Programa {
        activo: p.activo,
        cortes: p.cortes,
        descuento: p.descuento,
        reinicio_meses: p.reinicio_meses,
    };
    let cortesia = p
        .cumple
        .map(|c| leer_cortesia(c.descuento, c.texto.as_deref()))
        .transpose()
        .map_err(ErrorAcceso::DatoNoValido)?;
    let configuracion = Configuracion {
        programa,
        cortesia,
        servicios: p.servicios,
    };
    Ok(Json(casos.guardar(&token, id, configuracion).await?.into()))
}

#[utoipa::path(get, path = "/v1/barberias/{id}/citas/{cita}/fidelidad",
    params(("id" = Uuid, Path), ("cita" = Uuid, Path)),
    responses((status = 200, body = FidelidadCitaRespuesta)))]
pub async fn de_cita(
    State(casos): Casos,
    Token(token): Token,
    Path((id, cita)): Path<(Uuid, Uuid)>,
) -> Result<Json<FidelidadCitaRespuesta>, ErrorApi> {
    Ok(Json(casos.de_cita(&token, id, cita).await?.into()))
}

#[utoipa::path(post, path = "/v1/barberias/{id}/citas/{cita}/premio",
    params(("id" = Uuid, Path), ("cita" = Uuid, Path)),
    responses((status = 200, body = FidelidadCitaRespuesta)))]
pub async fn aplicar_premio(
    State(casos): Casos,
    Token(token): Token,
    Path((id, cita)): Path<(Uuid, Uuid)>,
) -> Result<Json<FidelidadCitaRespuesta>, ErrorApi> {
    Ok(Json(
        casos
            .premio(&token, id, cita, Beneficio::Fidelidad, true)
            .await?
            .into(),
    ))
}

#[utoipa::path(delete, path = "/v1/barberias/{id}/citas/{cita}/premio",
    params(("id" = Uuid, Path), ("cita" = Uuid, Path)),
    responses((status = 200, body = FidelidadCitaRespuesta)))]
pub async fn quitar_premio(
    State(casos): Casos,
    Token(token): Token,
    Path((id, cita)): Path<(Uuid, Uuid)>,
) -> Result<Json<FidelidadCitaRespuesta>, ErrorApi> {
    Ok(Json(
        casos
            .premio(&token, id, cita, Beneficio::Fidelidad, false)
            .await?
            .into(),
    ))
}

#[utoipa::path(post, path = "/v1/barberias/{id}/citas/{cita}/cortesia",
    params(("id" = Uuid, Path), ("cita" = Uuid, Path)),
    responses((status = 200, body = FidelidadCitaRespuesta)))]
pub async fn aplicar_cortesia(
    State(casos): Casos,
    Token(token): Token,
    Path((id, cita)): Path<(Uuid, Uuid)>,
) -> Result<Json<FidelidadCitaRespuesta>, ErrorApi> {
    Ok(Json(
        casos
            .premio(&token, id, cita, Beneficio::Cumpleanos, true)
            .await?
            .into(),
    ))
}

#[utoipa::path(delete, path = "/v1/barberias/{id}/citas/{cita}/cortesia",
    params(("id" = Uuid, Path), ("cita" = Uuid, Path)),
    responses((status = 200, body = FidelidadCitaRespuesta)))]
pub async fn quitar_cortesia(
    State(casos): Casos,
    Token(token): Token,
    Path((id, cita)): Path<(Uuid, Uuid)>,
) -> Result<Json<FidelidadCitaRespuesta>, ErrorApi> {
    Ok(Json(
        casos
            .premio(&token, id, cita, Beneficio::Cumpleanos, false)
            .await?
            .into(),
    ))
}

#[utoipa::path(put, path = "/v1/barberias/{id}/clientes/{cliente}/cumple",
    params(("id" = Uuid, Path), ("cliente" = Uuid, Path)), request_body = CumplePeticion,
    responses((status = 200, body = FidelidadClienteRespuesta)))]
pub async fn guardar_cumple(
    State(casos): Casos,
    Token(token): Token,
    Path((id, cliente)): Path<(Uuid, Uuid)>,
    Cuerpo(p): Cuerpo<CumplePeticion>,
) -> Result<Json<FidelidadClienteRespuesta>, ErrorApi> {
    let cumple = p.cumple.map(|c| (c.dia, c.mes));
    casos.guardar_cumple(&token, id, cliente, cumple).await?;
    Ok(Json(casos.de_cliente(&token, id, cliente).await?.into()))
}

#[utoipa::path(get, path = "/v1/barberias/{id}/cumpleanos",
    params(("id" = Uuid, Path)), responses((status = 200, body = Vec<CumpleaneroDato>)))]
pub async fn cumpleanos(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<CumpleaneroDato>>, ErrorApi> {
    let lista = casos.cumpleanos(&token, id).await?;
    Ok(Json(lista.into_iter().map(Into::into).collect()))
}

#[utoipa::path(get, path = "/v1/barberias/{id}/clientes/{cliente}/fidelidad",
    params(("id" = Uuid, Path), ("cliente" = Uuid, Path)),
    responses((status = 200, body = FidelidadClienteRespuesta)))]
pub async fn de_cliente(
    State(casos): Casos,
    Token(token): Token,
    Path((id, cliente)): Path<(Uuid, Uuid)>,
) -> Result<Json<FidelidadClienteRespuesta>, ErrorApi> {
    Ok(Json(casos.de_cliente(&token, id, cliente).await?.into()))
}

/// Se une a la aplicación aparte, como las de clientes.
pub fn fidelidad(casos: Arc<Fidelidad>) -> Router {
    Router::new()
        .route(
            "/v1/barberias/{id}/fidelidad",
            get(programa).put(guardar_programa),
        )
        .route("/v1/barberias/{id}/citas/{cita}/fidelidad", get(de_cita))
        .route(
            "/v1/barberias/{id}/citas/{cita}/premio",
            post(aplicar_premio).delete(quitar_premio),
        )
        .route(
            "/v1/barberias/{id}/clientes/{cliente}/fidelidad",
            get(de_cliente),
        )
        .route(
            "/v1/barberias/{id}/citas/{cita}/cortesia",
            post(aplicar_cortesia).delete(quitar_cortesia),
        )
        .route(
            "/v1/barberias/{id}/clientes/{cliente}/cumple",
            axum::routing::put(guardar_cumple),
        )
        .route("/v1/barberias/{id}/cumpleanos", get(cumpleanos))
        .with_state(casos)
}

#[derive(Serialize, ToSchema)]
pub struct AnuncioFidelidadDato {
    cortes: u8,
    descuento: u8,
}

#[derive(Serialize, ToSchema)]
pub struct AvanceDato {
    activo: bool,
    sellos: u32,
    cortes: u8,
    premio: Option<u8>,
}

impl From<application::Anuncio> for AnuncioFidelidadDato {
    fn from(a: application::Anuncio) -> Self {
        Self {
            cortes: a.cortes,
            descuento: a.descuento,
        }
    }
}

impl From<application::Avance> for AvanceDato {
    fn from(a: application::Avance) -> Self {
        Self {
            activo: a.activo,
            sellos: a.sellos,
            cortes: a.cortes,
            premio: a.premio,
        }
    }
}
