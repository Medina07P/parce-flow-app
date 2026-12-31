//! Rutas del superadministrador. El permiso lo comprueba cada caso de uso.

use std::sync::Arc;

use application::{Administracion, Detalle, ErrorAcceso, SolicitudBarberia, SolicitudPago};
use axum::{
    Json,
    extract::{FromRequest, FromRequestParts, Path, Request, State},
    http::{StatusCode, request::Parts},
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::errores::ErrorApi;
use crate::identidad::{EstadoCodigo, Token};

type Casos = State<Arc<Administracion>>;

/// Cuerpo JSON cuyo rechazo también es `problem+json`.
pub struct Cuerpo<T>(pub(crate) T);

impl<S: Send + Sync, T: DeserializeOwned> FromRequest<S> for Cuerpo<T> {
    type Rejection = ErrorApi;

    async fn from_request(peticion: Request, estado: &S) -> Result<Self, Self::Rejection> {
        Json::<T>::from_request(peticion, estado)
            .await
            .map(|Json(valor)| Self(valor))
            .map_err(|_| ErrorAcceso::DatoNoValido("cuerpo").into())
    }
}

/// Cabecera `Idempotency-Key`: un UUID que identifica el envío.
pub struct Clave(pub(crate) Uuid);

impl<S: Send + Sync> FromRequestParts<S> for Clave {
    type Rejection = ErrorApi;

    async fn from_request_parts(partes: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        partes
            .headers
            .get("idempotency-key")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse().ok())
            .map(Self)
            .ok_or_else(|| ErrorAcceso::DatoNoValido("idempotency_key").into())
    }
}

#[derive(Serialize, ToSchema)]
pub struct BarberiaFila {
    id: Uuid,
    slug: String,
    nombre: String,
    paga_hasta: String,
    #[schema(value_type = EstadoCodigo)]
    estado: &'static str,
    en_prueba: bool,
    pidio_premium: bool,
    /// `registrada`, `lista`, `primera_reserva`, `pidio_premium` o `pago`.
    paso: Option<&'static str>,
}

#[derive(Serialize, ToSchema)]
pub struct DuenoRespuesta {
    id: Uuid,
    correo: String,
    activo: bool,
}

#[derive(Serialize, ToSchema)]
pub struct PagoRespuesta {
    fecha: String,
    valor: i64,
    moneda: String,
    medio: String,
    paga_hasta: String,
}

#[derive(Serialize, ToSchema)]
pub struct DetalleRespuesta {
    id: Uuid,
    slug: String,
    nombre: String,
    zona_horaria: String,
    moneda: String,
    paga_hasta: String,
    siguiente_paga_hasta: String,
    #[schema(value_type = EstadoCodigo)]
    estado: &'static str,
    duenos: Vec<DuenoRespuesta>,
    pagos: Vec<PagoRespuesta>,
    celular: Option<String>,
    pidio_premium: bool,
    paso: Option<&'static str>,
}

impl From<Detalle> for DetalleRespuesta {
    fn from(d: Detalle) -> Self {
        Self {
            id: d.barberia.id,
            slug: d.barberia.slug,
            nombre: d.barberia.nombre,
            zona_horaria: d.barberia.zona_horaria,
            moneda: d.barberia.moneda,
            paga_hasta: d.barberia.paga_hasta.to_string(),
            siguiente_paga_hasta: d.siguiente_paga_hasta.to_string(),
            estado: d.estado.codigo(),
            celular: d.celular,
            pidio_premium: d.pidio_premium,
            paso: d.paso.map(|p| p.codigo()),
            duenos: d
                .duenos
                .into_iter()
                .map(|x| DuenoRespuesta {
                    id: x.id,
                    correo: x.correo,
                    activo: x.activo,
                })
                .collect(),
            pagos: d
                .pagos
                .into_iter()
                .map(|p| PagoRespuesta {
                    fecha: p.fecha.to_string(),
                    valor: p.valor,
                    moneda: p.moneda,
                    medio: p.medio.codigo().to_owned(),
                    paga_hasta: p.paga_hasta.to_string(),
                })
                .collect(),
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub struct NuevaPeticion {
    slug: String,
    nombre: String,
    zona_horaria: String,
    moneda: String,
    correo_dueno: String,
    paga_hasta: Option<String>,
}

#[derive(Deserialize, ToSchema)]
pub struct CambioPeticion {
    suspendida: Option<bool>,
    paga_hasta: Option<String>,
}

#[derive(Deserialize, ToSchema)]
pub struct DuenoPeticion {
    correo: String,
}

#[derive(Deserialize, ToSchema)]
pub struct PagoPeticion {
    fecha: String,
    valor: i64,
    medio: String,
    paga_hasta: String,
}

type Respuesta = Result<Json<DetalleRespuesta>, ErrorApi>;

#[utoipa::path(get, path = "/v1/admin/barberias",
    responses((status = 200, body = Vec<BarberiaFila>)))]
pub async fn listar(
    State(casos): Casos,
    Token(token): Token,
) -> Result<Json<Vec<BarberiaFila>>, ErrorApi> {
    let lista = casos.listar(&token).await?;
    Ok(Json(
        lista
            .into_iter()
            .map(|r| BarberiaFila {
                id: r.barberia.id,
                slug: r.barberia.slug,
                nombre: r.barberia.nombre,
                paga_hasta: r.barberia.paga_hasta.to_string(),
                estado: r.estado.codigo(),
                en_prueba: r.barberia.en_prueba,
                pidio_premium: r.pidio_premium,
                paso: r.paso.map(|p| p.codigo()),
            })
            .collect(),
    ))
}

#[utoipa::path(post, path = "/v1/admin/barberias", request_body = NuevaPeticion,
    responses((status = 201, body = DetalleRespuesta)))]
pub async fn crear(
    State(casos): Casos,
    Token(token): Token,
    Cuerpo(p): Cuerpo<NuevaPeticion>,
) -> Result<(StatusCode, Json<DetalleRespuesta>), ErrorApi> {
    let solicitud = SolicitudBarberia {
        slug: p.slug,
        nombre: p.nombre,
        zona_horaria: p.zona_horaria,
        moneda: p.moneda,
        correo_dueno: p.correo_dueno,
        paga_hasta: p.paga_hasta,
    };
    let detalle = casos.crear(&token, solicitud).await?;
    Ok((StatusCode::CREATED, Json(detalle.into())))
}

#[utoipa::path(get, path = "/v1/admin/barberias/{id}", params(("id" = Uuid, Path)),
    responses((status = 200, body = DetalleRespuesta)))]
pub async fn ver(State(casos): Casos, Token(token): Token, Path(id): Path<Uuid>) -> Respuesta {
    Ok(Json(casos.ver(&token, id).await?.into()))
}

#[utoipa::path(patch, path = "/v1/admin/barberias/{id}", params(("id" = Uuid, Path)),
    request_body = CambioPeticion, responses((status = 200, body = DetalleRespuesta)))]
pub async fn cambiar(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Cuerpo(p): Cuerpo<CambioPeticion>,
) -> Respuesta {
    let detalle = casos
        .cambiar(&token, id, p.suspendida, p.paga_hasta)
        .await?;
    Ok(Json(detalle.into()))
}

#[utoipa::path(post, path = "/v1/admin/barberias/{id}/duenos", params(("id" = Uuid, Path)),
    request_body = DuenoPeticion, responses((status = 200, body = DetalleRespuesta)))]
pub async fn agregar_dueno(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Cuerpo(p): Cuerpo<DuenoPeticion>,
) -> Respuesta {
    Ok(Json(
        casos.agregar_dueno(&token, id, &p.correo).await?.into(),
    ))
}

#[utoipa::path(delete, path = "/v1/admin/barberias/{id}/duenos/{membresia}",
    params(("id" = Uuid, Path), ("membresia" = Uuid, Path)),
    responses((status = 200, body = DetalleRespuesta)))]
pub async fn quitar_dueno(
    State(casos): Casos,
    Token(token): Token,
    Path((id, membresia)): Path<(Uuid, Uuid)>,
) -> Respuesta {
    Ok(Json(
        casos.quitar_dueno(&token, id, membresia).await?.into(),
    ))
}

#[utoipa::path(post, path = "/v1/admin/barberias/{id}/pagos",
    params(("id" = Uuid, Path), ("Idempotency-Key" = Uuid, Header)),
    request_body = PagoPeticion, responses((status = 200, body = DetalleRespuesta)))]
pub async fn registrar_pago(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Clave(clave): Clave,
    Cuerpo(p): Cuerpo<PagoPeticion>,
) -> Respuesta {
    let pago = SolicitudPago {
        clave,
        fecha: p.fecha,
        valor: p.valor,
        medio: p.medio,
        paga_hasta: p.paga_hasta,
    };
    Ok(Json(casos.registrar_pago(&token, id, pago).await?.into()))
}
