//! Caja (spec 22).

use std::sync::Arc;

use application::{
    AjustesCaja, Caja, Cobro, DiaCaja, ErrorAcceso, Movimiento, NuevaSalida, NuevoPago, Porcentaje,
    TipoMovimiento, TipoSalida,
};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{delete, get, post},
};
use domain::{BaseComision, Fecha, Medio};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::admin::Cuerpo;
use crate::agenda::MedioCodigo;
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
    efectivo_esperado: i64,
    pendientes: Vec<PendienteDato>,
    movimientos: Vec<MovimientoDato>,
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
            efectivo_esperado: d.efectivo_esperado,
            pendientes: d
                .pendientes
                .into_iter()
                .map(|p| PendienteDato {
                    barbero_id: p.barbero,
                    nombre: p.nombre,
                    comision: p.comision,
                    vales: p.vales,
                })
                .collect(),
            movimientos: d.movimientos.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Deserialize, ToSchema, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum SalidaCodigo {
    Vale,
    Gasto,
}

#[derive(Serialize, ToSchema, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum MovimientoCodigo {
    Vale,
    Gasto,
    Pago,
}

#[derive(Deserialize, ToSchema)]
pub struct SalidaPeticion {
    clave: Uuid,
    tipo: SalidaCodigo,
    barbero_id: Option<Uuid>,
    valor: i64,
    medio: MedioCodigo,
    nota: Option<String>,
}

#[derive(Deserialize, ToSchema)]
pub struct PagoBarberoPeticion {
    clave: Uuid,
    barbero_id: Uuid,
    comision: i64,
    vales: i64,
    medio: MedioCodigo,
}

#[derive(Serialize, ToSchema)]
pub struct MovimientoDato {
    id: Uuid,
    tipo: MovimientoCodigo,
    #[serde(skip_serializing_if = "Option::is_none")]
    barbero: Option<String>,
    valor: i64,
    medio: MedioCodigo,
    #[serde(skip_serializing_if = "Option::is_none")]
    nota: Option<String>,
    fecha: String,
    hora: String,
    borrable: bool,
}

impl From<Movimiento> for MovimientoDato {
    fn from(m: Movimiento) -> Self {
        Self {
            id: m.id,
            tipo: match m.tipo {
                TipoMovimiento::Vale => MovimientoCodigo::Vale,
                TipoMovimiento::Gasto => MovimientoCodigo::Gasto,
                TipoMovimiento::Pago => MovimientoCodigo::Pago,
            },
            barbero: m.barbero,
            valor: m.valor,
            medio: m.medio.into(),
            nota: m.nota,
            fecha: m.fecha,
            hora: m.hora,
            borrable: m.borrable,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct PendienteDato {
    barbero_id: Uuid,
    nombre: String,
    comision: i64,
    vales: i64,
}

#[derive(Serialize, ToSchema)]
pub struct MiCajaRespuesta {
    comision: i64,
    vales: i64,
    sin_descontar: Vec<MovimientoDato>,
    pagos: Vec<MovimientoDato>,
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

#[utoipa::path(post, path = "/v1/barberias/{id}/caja/salidas",
    params(("id" = Uuid, Path)), request_body = SalidaPeticion, responses((status = 204)))]
pub async fn anotar_salida(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Cuerpo(p): Cuerpo<SalidaPeticion>,
) -> Result<StatusCode, ErrorApi> {
    let salida = NuevaSalida {
        clave: p.clave,
        tipo: match p.tipo {
            SalidaCodigo::Vale => TipoSalida::Vale,
            SalidaCodigo::Gasto => TipoSalida::Gasto,
        },
        barbero: p.barbero_id,
        valor: p.valor,
        medio: p.medio.into(),
        nota: p.nota,
    };
    casos.anotar_salida(&token, id, salida).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path = "/v1/barberias/{id}/caja/salidas/{salida}",
    params(("id" = Uuid, Path), ("salida" = Uuid, Path)), responses((status = 204)))]
pub async fn borrar_salida(
    State(casos): Casos,
    Token(token): Token,
    Path((id, salida)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ErrorApi> {
    casos.borrar_salida(&token, id, salida).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/v1/barberias/{id}/caja/pagos",
    params(("id" = Uuid, Path)), request_body = PagoBarberoPeticion, responses((status = 204)))]
pub async fn pagar(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Cuerpo(p): Cuerpo<PagoBarberoPeticion>,
) -> Result<StatusCode, ErrorApi> {
    let pago = NuevoPago {
        clave: p.clave,
        barbero: p.barbero_id,
        comision: p.comision,
        vales: p.vales,
        medio: p.medio.into(),
    };
    casos.pagar(&token, id, pago).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path = "/v1/barberias/{id}/caja/pagos/{pago}",
    params(("id" = Uuid, Path), ("pago" = Uuid, Path)), responses((status = 204)))]
pub async fn anular_pago(
    State(casos): Casos,
    Token(token): Token,
    Path((id, pago)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ErrorApi> {
    casos.anular_pago(&token, id, pago).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(get, path = "/v1/barberias/{id}/caja/mia",
    params(("id" = Uuid, Path)), responses((status = 200, body = MiCajaRespuesta)))]
pub async fn mi_caja(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> Result<Json<MiCajaRespuesta>, ErrorApi> {
    let c = casos.mia(&token, id).await?;
    Ok(Json(MiCajaRespuesta {
        comision: c.comision,
        vales: c.vales,
        sin_descontar: c.sin_descontar.into_iter().map(Into::into).collect(),
        pagos: c.pagos.into_iter().map(Into::into).collect(),
    }))
}

/// Se une a la aplicación aparte, como la de fidelidad.
pub fn caja(casos: Arc<Caja>) -> Router {
    Router::new()
        .route("/v1/barberias/{id}/caja", get(ajustes).put(guardar))
        .route("/v1/barberias/{id}/caja/dia", get(dia_de_caja))
        .route("/v1/barberias/{id}/caja/salidas", post(anotar_salida))
        .route(
            "/v1/barberias/{id}/caja/salidas/{salida}",
            delete(borrar_salida),
        )
        .route("/v1/barberias/{id}/caja/pagos", post(pagar))
        .route("/v1/barberias/{id}/caja/pagos/{pago}", delete(anular_pago))
        .route("/v1/barberias/{id}/caja/mia", get(mi_caja))
        .with_state(casos)
}
