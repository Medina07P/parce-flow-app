//! Rutas de la agenda. El permiso lo comprueba cada caso de uso.

use std::sync::Arc;

use application::{
    Agenda, CitaAgenda, DiaAgenda, ErrorAcceso, OrdenCambio, PedidoCita, PedidoMover, Turno, Visto,
};
use axum::{
    Json,
    extract::{Path, Query, State},
};
use domain::{EstadoCita, Fecha, Medio, PermisosBarbero, QuienCancela, leer_hora, texto_hora};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::admin::{Clave, Cuerpo};
use crate::errores::ErrorApi;
use crate::identidad::{RolCodigo, Token};

type Casos = State<Arc<Agenda>>;

#[derive(Deserialize, Serialize, ToSchema, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum EstadoCitaCodigo {
    Reservada,
    Confirmada,
    Completada,
    NoAsistio,
    Cancelada,
}

impl From<EstadoCita> for EstadoCitaCodigo {
    fn from(e: EstadoCita) -> Self {
        match e {
            EstadoCita::Reservada => Self::Reservada,
            EstadoCita::Confirmada => Self::Confirmada,
            EstadoCita::Completada => Self::Completada,
            EstadoCita::NoAsistio => Self::NoAsistio,
            EstadoCita::Cancelada => Self::Cancelada,
        }
    }
}

impl From<EstadoCitaCodigo> for EstadoCita {
    fn from(e: EstadoCitaCodigo) -> Self {
        match e {
            EstadoCitaCodigo::Reservada => Self::Reservada,
            EstadoCitaCodigo::Confirmada => Self::Confirmada,
            EstadoCitaCodigo::Completada => Self::Completada,
            EstadoCitaCodigo::NoAsistio => Self::NoAsistio,
            EstadoCitaCodigo::Cancelada => Self::Cancelada,
        }
    }
}

#[derive(Serialize, ToSchema, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum QuienCancelaCodigo {
    Dueno,
    Barbero,
    Cliente,
}

impl From<QuienCancela> for QuienCancelaCodigo {
    fn from(q: QuienCancela) -> Self {
        match q {
            QuienCancela::Dueno => Self::Dueno,
            QuienCancela::Barbero => Self::Barbero,
            QuienCancela::Cliente => Self::Cliente,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct ServicioDeCitaDato {
    id: Uuid,
    nombre: String,
    duracion_min: u16,
    precio: i64,
}

/// La fecha es `AAAA-MM-DD` y la hora `HH:MM`, en la zona de la barbería.
#[derive(Serialize, ToSchema)]
pub struct CitaAgendaRespuesta {
    id: Uuid,
    barbero_id: Uuid,
    servicio_id: Uuid,
    fecha: String,
    hora: String,
    duracion_min: u16,
    /// Lo que ocupa de verdad en la agenda.
    ocupa_min: u16,
    nombre: String,
    apellido: String,
    /// Los nombres juntos: «Corte + Barba».
    servicio: String,
    /// En orden, cada uno con lo que se acordó.
    servicios: Vec<ServicioDeCitaDato>,
    precio: i64,
    nota: String,
    estado: EstadoCitaCodigo,
    /// Solo para quien puede verlo.
    #[serde(skip_serializing_if = "Option::is_none")]
    celular: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cancelada_por: Option<QuienCancelaCodigo>,
    /// Sigue en pie dentro de un permiso aprobado. Solo lo dicen la agenda y las afectadas.
    en_permiso: bool,
    /// El cliente dijo desde su enlace que asiste.
    asiste: bool,
    /// Solo en las citas atendidas que se calificaron.
    #[serde(skip_serializing_if = "Option::is_none")]
    estrellas: Option<u8>,
    /// Se atendió con la caja encendida.
    en_caja: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    medio_pago: Option<MedioCodigo>,
    /// Veces que el cliente no asistió en esta barbería.
    inasistencias: u32,
    /// Del enlace de la cita; va solo con el celular.
    #[serde(skip_serializing_if = "Option::is_none")]
    codigo: Option<String>,
}

impl From<CitaAgenda> for CitaAgendaRespuesta {
    fn from(c: CitaAgenda) -> Self {
        Self {
            id: c.id,
            barbero_id: c.barbero_id,
            servicio_id: c.servicio_id,
            fecha: c.fecha.to_string(),
            hora: texto_hora(c.minuto),
            duracion_min: c.duracion_min,
            ocupa_min: c.ocupa_min,
            nombre: c.nombre,
            apellido: c.apellido,
            servicio: c.servicio,
            servicios: c
                .servicios
                .into_iter()
                .map(|s| ServicioDeCitaDato {
                    id: s.id,
                    nombre: s.nombre,
                    duracion_min: s.duracion_min,
                    precio: s.precio,
                })
                .collect(),
            precio: c.precio,
            nota: c.nota,
            estado: c.estado.into(),
            celular: c.celular,
            cancelada_por: c.cancelada_por.map(Into::into),
            en_permiso: c.en_permiso,
            asiste: c.asiste,
            estrellas: c.estrellas,
            en_caja: c.en_caja,
            medio_pago: c.medio_pago.map(Into::into),
            inasistencias: c.inasistencias,
            codigo: c.codigo,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct TurnoDato {
    desde: String,
    hasta: String,
}

impl From<(u16, u16)> for TurnoDato {
    fn from((desde, hasta): (u16, u16)) -> Self {
        Self {
            desde: texto_hora(desde),
            hasta: texto_hora(hasta),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct ColumnaRespuesta {
    id: Uuid,
    nombre: String,
    color: u8,
    turnos: Vec<TurnoDato>,
    /// Con los permisos, sirve para decir por qué una hora queda por fuera.
    #[serde(skip_serializing_if = "Option::is_none")]
    descanso: Option<TurnoDato>,
    /// Aprobados de ese día; todo el día es de `00:00` a `24:00`.
    permisos: Vec<TurnoDato>,
}

#[derive(Serialize, ToSchema)]
pub struct ResumenDiaRespuesta {
    citas: u32,
    por_confirmar: u32,
    atendidas: u32,
    /// Solo para el dueño.
    #[serde(skip_serializing_if = "Option::is_none")]
    ingresos: Option<i64>,
}

#[derive(Serialize, ToSchema)]
pub struct DiaRespuesta {
    fecha: String,
    hoy: String,
    /// La hora actual en la barbería.
    ahora: String,
    #[schema(value_type = RolCodigo)]
    rol: &'static str,
    permisos: PermisosDato,
    /// La barbería tiene la caja encendida.
    caja: bool,
    barberos: Vec<ColumnaRespuesta>,
    citas: Vec<CitaAgendaRespuesta>,
    resumen: ResumenDiaRespuesta,
}

impl From<DiaAgenda> for DiaRespuesta {
    fn from(d: DiaAgenda) -> Self {
        Self {
            fecha: d.fecha.to_string(),
            hoy: d.hoy.to_string(),
            ahora: texto_hora(d.minuto),
            rol: d.rol.codigo(),
            permisos: d.permisos.into(),
            caja: d.caja,
            barberos: d
                .barberos
                .into_iter()
                .map(|b| ColumnaRespuesta {
                    id: b.id,
                    nombre: b.nombre,
                    color: b.color,
                    turnos: b.turnos.into_iter().map(Into::into).collect(),
                    descanso: b.descanso.map(Into::into),
                    permisos: b.permisos.into_iter().map(Into::into).collect(),
                })
                .collect(),
            citas: d.citas.into_iter().map(Into::into).collect(),
            resumen: ResumenDiaRespuesta {
                citas: d.resumen.citas,
                por_confirmar: d.resumen.por_confirmar,
                atendidas: d.resumen.atendidas,
                ingresos: d.resumen.ingresos,
            },
        }
    }
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy)]
pub struct PermisosDato {
    /// Confirmar y cancelar sus citas.
    confirmar: bool,
    /// Ver el celular del cliente y escribirle.
    ver_celular: bool,
    /// Agendar y mover sus citas.
    agendar: bool,
}

impl From<PermisosBarbero> for PermisosDato {
    fn from(p: PermisosBarbero) -> Self {
        Self {
            confirmar: p.confirmar,
            ver_celular: p.ver_celular,
            agendar: p.agendar,
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub struct CambioPeticion {
    estado: EstadoCitaCodigo,
    /// El estado que mostraba la pantalla.
    estado_visto: EstadoCitaCodigo,
    /// Cuántos minutos hace del toque, si el pedido esperó sin conexión.
    #[serde(default)]
    hace_min: u32,
}

/// La fecha es `AAAA-MM-DD` y la hora `HH:MM`, en la zona de la barbería.
#[derive(Deserialize, ToSchema)]
pub struct NuevaCitaPeticion {
    barbero_id: Uuid,
    /// De 1 a 4. Sin ella vale `servicio_id`.
    #[serde(default)]
    servicios: Vec<Uuid>,
    /// Uno solo, como enviaba la versión anterior.
    servicio_id: Option<Uuid>,
    fecha: String,
    hora: String,
    /// La persona vio la advertencia de horario y siguió.
    #[serde(default)]
    fuera_de_horario: bool,
    nombre: String,
    #[serde(default)]
    apellido: String,
    #[serde(default)]
    celular: String,
    /// Obligatoria si hay celular.
    #[serde(default)]
    autoriza: bool,
    #[serde(default)]
    nota: String,
    /// Se anotó sin conexión: se acepta hasta 7 días después.
    #[serde(default)]
    sin_conexion: bool,
}

/// Lo que mostraba la pantalla.
#[derive(Deserialize, ToSchema)]
pub struct VistoDato {
    estado: EstadoCitaCodigo,
    barbero_id: Uuid,
    fecha: String,
    hora: String,
}

#[derive(Deserialize, ToSchema)]
pub struct MoverPeticion {
    barbero_id: Uuid,
    /// De 1 a 4. Sin ella vale `servicio_id`.
    #[serde(default)]
    servicios: Vec<Uuid>,
    /// Uno solo, como enviaba la versión anterior.
    servicio_id: Option<Uuid>,
    fecha: String,
    hora: String,
    #[serde(default)]
    fuera_de_horario: bool,
    visto: VistoDato,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum MedioCodigo {
    Efectivo,
    Nequi,
    Daviplata,
    Tarjeta,
}

impl From<Medio> for MedioCodigo {
    fn from(m: Medio) -> Self {
        match m {
            Medio::Efectivo => Self::Efectivo,
            Medio::Nequi => Self::Nequi,
            Medio::Daviplata => Self::Daviplata,
            Medio::Tarjeta => Self::Tarjeta,
        }
    }
}

impl From<MedioCodigo> for Medio {
    fn from(m: MedioCodigo) -> Self {
        match m {
            MedioCodigo::Efectivo => Self::Efectivo,
            MedioCodigo::Nequi => Self::Nequi,
            MedioCodigo::Daviplata => Self::Daviplata,
            MedioCodigo::Tarjeta => Self::Tarjeta,
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub struct PagoPeticion {
    medio: MedioCodigo,
}

#[utoipa::path(put, path = "/v1/barberias/{id}/citas/{cita}/pago",
    params(("id" = Uuid, Path), ("cita" = Uuid, Path)),
    request_body = PagoPeticion, responses((status = 200, body = CitaAgendaRespuesta)))]
pub async fn anotar_pago(
    State(casos): Casos,
    Token(token): Token,
    Path((id, cita)): Path<(Uuid, Uuid)>,
    Cuerpo(p): Cuerpo<PagoPeticion>,
) -> Result<Json<CitaAgendaRespuesta>, ErrorApi> {
    let quedo = casos.anotar_pago(&token, id, cita, p.medio.into()).await?;
    Ok(Json(quedo.into()))
}

/// La lista, o el servicio solo de quien aún envía uno.
fn elegidos(varios: Vec<Uuid>, uno: Option<Uuid>) -> Vec<Uuid> {
    if varios.is_empty() {
        uno.into_iter().collect()
    } else {
        varios
    }
}

fn leer_momento(fecha: &str, hora: &str) -> Result<(Fecha, u16), ErrorAcceso> {
    Ok((
        Fecha::desde_iso(fecha).ok_or(ErrorAcceso::DatoNoValido("fecha"))?,
        leer_hora(hora).ok_or(ErrorAcceso::DatoNoValido("hora"))?,
    ))
}

#[derive(Serialize, ToSchema)]
pub struct SenalRespuesta {
    /// Documento de la señal de cambios.
    senal: Uuid,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct DiaPedido {
    /// Sin ella, hoy.
    fecha: Option<String>,
}

#[utoipa::path(get, path = "/v1/barberias/{id}/agenda", params(("id" = Uuid, Path), DiaPedido),
    responses((status = 200, body = DiaRespuesta)))]
pub async fn dia(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Query(pedido): Query<DiaPedido>,
) -> Result<Json<DiaRespuesta>, ErrorApi> {
    let fecha = pedido
        .fecha
        .map(|f| Fecha::desde_iso(&f).ok_or(ErrorAcceso::DatoNoValido("fecha")))
        .transpose()?;
    Ok(Json(casos.dia(&token, id, fecha).await?.into()))
}

#[utoipa::path(get, path = "/v1/barberias/{id}/solicitudes", params(("id" = Uuid, Path)),
    responses((status = 200, body = Vec<CitaAgendaRespuesta>)))]
pub async fn solicitudes(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<CitaAgendaRespuesta>>, ErrorApi> {
    let lista = casos.solicitudes(&token, id).await?;
    Ok(Json(lista.into_iter().map(Into::into).collect()))
}

#[utoipa::path(get, path = "/v1/barberias/{id}/permisos/{pid}/citas",
    params(("id" = Uuid, Path), ("pid" = Uuid, Path)),
    responses((status = 200, body = Vec<CitaAgendaRespuesta>)))]
pub async fn afectadas(
    State(casos): Casos,
    Token(token): Token,
    Path((id, pid)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<CitaAgendaRespuesta>>, ErrorApi> {
    let lista = casos.afectadas(&token, id, pid).await?;
    Ok(Json(lista.into_iter().map(Into::into).collect()))
}

#[utoipa::path(post, path = "/v1/barberias/{id}/citas/{cita}/estado",
    params(("id" = Uuid, Path), ("cita" = Uuid, Path), ("Idempotency-Key" = Uuid, Header)),
    request_body = CambioPeticion, responses((status = 200, body = CitaAgendaRespuesta)))]
pub async fn cambiar_estado(
    State(casos): Casos,
    Token(token): Token,
    Path((id, cita)): Path<(Uuid, Uuid)>,
    Clave(clave): Clave,
    Cuerpo(p): Cuerpo<CambioPeticion>,
) -> Result<Json<CitaAgendaRespuesta>, ErrorApi> {
    let orden = OrdenCambio {
        cita,
        visto: p.estado_visto.into(),
        hacia: p.estado.into(),
        clave,
        hace_min: p.hace_min,
        ocupa: None,
    };
    Ok(Json(casos.cambiar(&token, id, orden).await?.into()))
}

#[utoipa::path(post, path = "/v1/barberias/{id}/citas",
    params(("id" = Uuid, Path), ("Idempotency-Key" = Uuid, Header)),
    request_body = NuevaCitaPeticion, responses((status = 200, body = CitaAgendaRespuesta)))]
pub async fn crear(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Clave(clave): Clave,
    Cuerpo(p): Cuerpo<NuevaCitaPeticion>,
) -> Result<Json<CitaAgendaRespuesta>, ErrorApi> {
    let (fecha, minuto) = leer_momento(&p.fecha, &p.hora)?;
    let pedido = PedidoCita {
        clave,
        turno: Turno {
            barbero: p.barbero_id,
            servicios: elegidos(p.servicios, p.servicio_id),
            fecha,
            minuto,
            fuera_de_horario: p.fuera_de_horario,
        },
        nombre: p.nombre,
        apellido: p.apellido,
        celular: p.celular,
        autoriza: p.autoriza,
        nota: p.nota,
        sin_conexion: p.sin_conexion,
    };
    Ok(Json(casos.crear(&token, id, pedido).await?.into()))
}

#[utoipa::path(put, path = "/v1/barberias/{id}/citas/{cita}",
    params(("id" = Uuid, Path), ("cita" = Uuid, Path), ("Idempotency-Key" = Uuid, Header)),
    request_body = MoverPeticion, responses((status = 200, body = CitaAgendaRespuesta)))]
pub async fn mover(
    State(casos): Casos,
    Token(token): Token,
    Path((id, cita)): Path<(Uuid, Uuid)>,
    Clave(clave): Clave,
    Cuerpo(p): Cuerpo<MoverPeticion>,
) -> Result<Json<CitaAgendaRespuesta>, ErrorApi> {
    let (fecha, minuto) = leer_momento(&p.fecha, &p.hora)?;
    let (antes, antes_minuto) = leer_momento(&p.visto.fecha, &p.visto.hora)?;
    let pedido = PedidoMover {
        clave,
        cita,
        solo_uno: p.servicios.is_empty(),
        turno: Turno {
            barbero: p.barbero_id,
            servicios: elegidos(p.servicios, p.servicio_id),
            fecha,
            minuto,
            fuera_de_horario: p.fuera_de_horario,
        },
        visto: Visto {
            estado: p.visto.estado.into(),
            barbero: p.visto.barbero_id,
            fecha: antes,
            minuto: antes_minuto,
        },
    };
    Ok(Json(casos.mover(&token, id, pedido).await?.into()))
}

#[derive(Deserialize, ToSchema)]
pub struct FaltasPeticion {
    celular: String,
}

#[derive(Serialize, ToSchema)]
pub struct FaltasRespuesta {
    inasistencias: u32,
}

/// Es `POST` para que el celular no quede en los registros de acceso.
#[utoipa::path(post, path = "/v1/barberias/{id}/clientes/inasistencias",
    params(("id" = Uuid, Path)),
    request_body = FaltasPeticion, responses((status = 200, body = FaltasRespuesta)))]
pub async fn faltas(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Cuerpo(p): Cuerpo<FaltasPeticion>,
) -> Result<Json<FaltasRespuesta>, ErrorApi> {
    let inasistencias = casos.faltas(&token, id, &p.celular).await?;
    Ok(Json(FaltasRespuesta { inasistencias }))
}

#[utoipa::path(get, path = "/v1/barberias/{id}/barberos/{bid}/permisos",
    params(("id" = Uuid, Path), ("bid" = Uuid, Path)),
    responses((status = 200, body = PermisosDato)))]
pub async fn permisos(
    State(casos): Casos,
    Token(token): Token,
    Path((id, bid)): Path<(Uuid, Uuid)>,
) -> Result<Json<PermisosDato>, ErrorApi> {
    Ok(Json(casos.permisos(&token, id, bid).await?.into()))
}

#[utoipa::path(put, path = "/v1/barberias/{id}/barberos/{bid}/permisos",
    params(("id" = Uuid, Path), ("bid" = Uuid, Path)),
    request_body = PermisosDato, responses((status = 200, body = PermisosDato)))]
pub async fn guardar_permisos(
    State(casos): Casos,
    Token(token): Token,
    Path((id, bid)): Path<(Uuid, Uuid)>,
    Cuerpo(p): Cuerpo<PermisosDato>,
) -> Result<Json<PermisosDato>, ErrorApi> {
    let pedidos = PermisosBarbero {
        confirmar: p.confirmar,
        ver_celular: p.ver_celular,
        agendar: p.agendar,
    };
    let guardados = casos.guardar_permisos(&token, id, bid, pedidos).await?;
    Ok(Json(guardados.into()))
}

#[utoipa::path(get, path = "/v1/barberias/{id}/senal", params(("id" = Uuid, Path)),
    responses((status = 200, body = SenalRespuesta)))]
pub async fn senal(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> Result<Json<SenalRespuesta>, ErrorApi> {
    let senal = casos.senal(&token, id).await?;
    Ok(Json(SenalRespuesta { senal }))
}

#[derive(Deserialize, ToSchema)]
pub struct BuscarClientePeticion {
    texto: String,
}

#[derive(Serialize, ToSchema)]
pub struct ClienteSugeridoRespuesta {
    id: Uuid,
    nombre: String,
    apellido: String,
    celular: String,
}

/// Es `POST` para que lo escrito no quede en los registros de acceso.
#[utoipa::path(post, path = "/v1/barberias/{id}/clientes/buscar",
    params(("id" = Uuid, Path)),
    request_body = BuscarClientePeticion,
    responses((status = 200, body = Vec<ClienteSugeridoRespuesta>)))]
pub async fn buscar_clientes(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Cuerpo(p): Cuerpo<BuscarClientePeticion>,
) -> Result<Json<Vec<ClienteSugeridoRespuesta>>, ErrorApi> {
    let lista = casos.buscar_clientes(&token, id, &p.texto).await?;
    Ok(Json(
        lista
            .into_iter()
            .map(|c| ClienteSugeridoRespuesta {
                id: c.id,
                nombre: c.nombre,
                apellido: c.apellido,
                celular: c.celular,
            })
            .collect(),
    ))
}
