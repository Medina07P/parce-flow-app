//! Caja (spec 22).

use std::sync::Arc;

use application::{AjustesCaja, Caja, Cobro, DiaCaja, ErrorAcceso, Porcentaje};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::get,
};
use domain::{BaseComision, Fecha, Medio};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::admin::Cuerpo;
use crate::errores::ErrorApi;
use crate::identidad::Token;

type Casos = State<Arc<Caja>>;

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum BaseCodigo {
    Completo,
    Cobrado,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PorcentajeDato {
    barbero_id: Uuid,
    /// Sin servicio es el general del barbero.
    servicio_id: Option<Uuid>,
    porcentaje: u8,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct AjustesCajaDato {
    activa: bool,
    base: BaseCodigo,
    porcentajes: Vec<PorcentajeDato>,
    /// Solo al guardar: aplicar los cambios a lo que no se ha pagado.
    #[serde(default, skip_serializing)]
    recalcular: bool,
}

impl From<AjustesCaja> for AjustesCajaDato {
    fn from(a: AjustesCaja) -> Self {
        Self {
            activa: a.activa,
            base: match a.base {
                BaseComision::Completo => BaseCodigo::Completo,
                BaseComision::Cobrado => BaseCodigo::Cobrado,
            },
            porcentajes: a
                .porcentajes
                .into_iter()
                .map(|p| PorcentajeDato {
                    barbero_id: p.barbero,
                    servicio_id: p.servicio,
                    porcentaje: p.porcentaje,
                })
                .collect(),
            recalcular: false,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct MediosDato {
    efectivo: i64,
    nequi: i64,
    daviplata: i64,
    tarjeta: i64,
}

#[derive(Serialize, ToSchema)]
pub struct CobroDato {
    cita_id: Uuid,
    hora: String,
    nombre: String,
    apellido: String,
    servicio: String,
    barbero: String,
    precio: i64,
}

impl From<Cobro> for CobroDato {
    fn from(c: Cobro) -> Self {
        Self {
            cita_id: c.cita,
            hora: c.hora,
            nombre: c.nombre,
            apellido: c.apellido,
            servicio: c.servicio,
            barbero: c.barbero_nombre,
            precio: c.precio,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct CuentaBarberoDato {
    id: Uuid,
    nombre: String,
    atendidas: u32,
    cobrado: i64,
    comision: i64,
}

#[derive(Serialize, ToSchema)]
pub struct DiaCajaRespuesta {
    fecha: String,
    hoy: String,
    total: i64,
    medios: MediosDato,
    sin_anotar: Vec<CobroDato>,
    barberos: Vec<CuentaBarberoDato>,
}

impl From<DiaCaja> for DiaCajaRespuesta {
    fn from(d: DiaCaja) -> Self {
        Self {
            fecha: d.fecha.to_string(),
            hoy: d.hoy.to_string(),
            total: d.totales.total(),
            medios: MediosDato {
                efectivo: d.totales.de(Medio::Efectivo),
                nequi: d.totales.de(Medio::Nequi),
                daviplata: d.totales.de(Medio::Daviplata),
                tarjeta: d.totales.de(Medio::Tarjeta),
            },
            sin_anotar: d.sin_anotar.into_iter().map(Into::into).collect(),
            barberos: d
                .barberos
                .into_iter()
                .map(|b| CuentaBarberoDato {
                    id: b.id,
                    nombre: b.nombre,
                    atendidas: b.atendidas,
                    cobrado: b.cobrado,
                    comision: b.comision,
                })
                .collect(),
        }
    }
}

#[utoipa::path(get, path = "/v1/barberias/{id}/caja",
    params(("id" = Uuid, Path)), responses((status = 200, body = AjustesCajaDato)))]
pub async fn ajustes(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> Result<Json<AjustesCajaDato>, ErrorApi> {
    Ok(Json(casos.ajustes(&token, id).await?.into()))
}

#[utoipa::path(put, path = "/v1/barberias/{id}/caja",
    params(("id" = Uuid, Path)), request_body = AjustesCajaDato,
    responses((status = 200, body = AjustesCajaDato)))]
pub async fn guardar(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Cuerpo(p): Cuerpo<AjustesCajaDato>,
) -> Result<Json<AjustesCajaDato>, ErrorApi> {
    let pedidos = AjustesCaja {
        activa: p.activa,
        base: match p.base {
            BaseCodigo::Completo => BaseComision::Completo,
            BaseCodigo::Cobrado => BaseComision::Cobrado,
        },
        porcentajes: p
            .porcentajes
            .into_iter()
            .map(|x| Porcentaje {
                barbero: x.barbero_id,
                servicio: x.servicio_id,
                porcentaje: x.porcentaje,
            })
            .collect(),
    };
    Ok(Json(
        casos
            .guardar(&token, id, pedidos, p.recalcular)
            .await?
            .into(),
    ))
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct DiaCajaPedido {
    /// Sin ella, hoy.
    fecha: Option<String>,
}

#[utoipa::path(get, path = "/v1/barberias/{id}/caja/dia",
    params(("id" = Uuid, Path), DiaCajaPedido),
    responses((status = 200, body = DiaCajaRespuesta)))]
pub async fn dia_de_caja(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Query(pedido): Query<DiaCajaPedido>,
) -> Result<Json<DiaCajaRespuesta>, ErrorApi> {
    let fecha = pedido
        .fecha
        .map(|f| Fecha::desde_iso(&f).ok_or(ErrorAcceso::DatoNoValido("fecha")))
        .transpose()?;
    Ok(Json(casos.dia(&token, id, fecha).await?.into()))
}

/// Se une a la aplicación aparte, como la de fidelidad.
pub fn caja(casos: Arc<Caja>) -> Router {
    Router::new()
        .route("/v1/barberias/{id}/caja", get(ajustes).put(guardar))
        .route("/v1/barberias/{id}/caja/dia", get(dia_de_caja))
        .with_state(casos)
}
