//! Rutas de reserva, sin sesión. Cada una pasa primero por el límite de su IP.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use application::{Cita, Enlaces, ErrorAcceso, Portada, Reservas, SolicitudCita};
use application::{HorarioVisto, SolicitudCambio, SolicitudEspera};
use axum::{
    Json, Router,
    extract::{ConnectInfo, Path, Query, State, rejection::QueryRejection},
    http::{Extensions, HeaderMap, StatusCode},
    routing::{get, post, put},
};
use domain::texto_hora;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::admin::{Clave, Cuerpo};
use crate::enlace::{self, EnlaceRespuesta};
use crate::errores::ErrorApi;
use crate::fidelidad::{AnuncioFidelidadDato, CortesiaDato, CumpleDato};
use crate::limite::Limitador;
use crate::portafolio::PublicacionDato;

const MINUTO: Duration = Duration::from_secs(60);

pub struct Publico {
    casos: Arc<Reservas>,
    pub(crate) enlaces: Arc<Enlaces>,
    /// Encabezado en el que el proxy de confianza pone la IP.
    cabecera_ip: Option<String>,
    reservas: Limitador,
    consultas: Limitador,
    acciones: Limitador,
}

type Estado = State<Arc<Publico>>;

/// Sin proxy configurado, la de la conexión: lo que mande el cliente no cuenta.
pub(crate) fn ip_de(
    cabecera_ip: Option<&str>,
    cabeceras: &HeaderMap,
    extensiones: &Extensions,
) -> String {
    cabecera_ip
        .and_then(|nombre| cabeceras.get(nombre))
        .and_then(|valor| valor.to_str().ok())
        // El proxy agrega la suya al final; lo anterior pudo escribirlo cualquiera.
        .and_then(|valor| valor.rsplit(',').next())
        .map(|ip| ip.trim().to_owned())
        .or_else(|| {
            extensiones
                .get::<ConnectInfo<SocketAddr>>()
                .map(|c| c.0.ip().to_string())
        })
        .unwrap_or_else(|| "desconocida".into())
}

impl Publico {
    fn ip(&self, cabeceras: &HeaderMap, extensiones: &Extensions) -> String {
        ip_de(self.cabecera_ip.as_deref(), cabeceras, extensiones)
    }

    fn contar(limite: &Limitador, ip: &str) -> Result<(), ErrorApi> {
        if limite.permitir(ip, Instant::now()) {
            Ok(())
        } else {
            Err(ErrorAcceso::DemasiadasPeticiones.into())
        }
    }

    pub(crate) fn contar_consulta(
        &self,
        cabeceras: &HeaderMap,
        extensiones: &Extensions,
    ) -> Result<(), ErrorApi> {
        Self::contar(&self.consultas, &self.ip(cabeceras, extensiones))
    }

    pub(crate) fn contar_accion(
        &self,
        cabeceras: &HeaderMap,
        extensiones: &Extensions,
    ) -> Result<(), ErrorApi> {
        Self::contar(&self.acciones, &self.ip(cabeceras, extensiones))
    }
}

#[derive(Serialize, ToSchema)]
pub struct OpinionDato {
    estrellas: u8,
    nombre: String,
    comentario: String,
    /// `AAAA-MM`.
    mes: String,
}

#[derive(Serialize, ToSchema)]
pub struct OpinionesRespuesta {
    promedio: Option<f64>,
    total: u32,
    hay_mas: bool,
    lista: Vec<OpinionDato>,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Pagina {
    #[serde(default)]
    pagina: u32,
}

#[utoipa::path(get, path = "/v1/publico/barberias/{slug}/barberos/{identificador}/calificaciones",
    params(("slug" = String, Path), ("identificador" = String, Path), Pagina),
    responses((status = 200, body = OpinionesRespuesta)))]
pub async fn opiniones(
    State(p): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Path((slug, identificador)): Path<(String, String)>,
    consulta: Result<Query<Pagina>, QueryRejection>,
) -> Result<Json<OpinionesRespuesta>, ErrorApi> {
    Publico::contar(&p.consultas, &p.ip(&cabeceras, &extensiones))?;
    let Query(c) = consulta.map_err(|_| ErrorAcceso::DatoNoValido("pagina"))?;
    let o = p.casos.opiniones(&slug, &identificador, c.pagina).await?;
    Ok(Json(OpinionesRespuesta {
        promedio: o.promedio,
        total: o.total,
        hay_mas: o.hay_mas,
        lista: o
            .lista
            .into_iter()
            .map(|o| OpinionDato {
                estrellas: o.estrellas,
                nombre: o.nombre,
                comentario: o.comentario,
                mes: o.mes,
            })
            .collect(),
    }))
}

pub fn publico(casos: Arc<Reservas>, enlaces: Arc<Enlaces>, cabecera_ip: Option<String>) -> Router {
    Router::new()
        .route("/v1/publico/barberias/{slug}", get(portada))
        .route(
            "/v1/publico/barberias/{slug}/barberos/{identificador}",
            get(trabajos),
        )
        .route(
            "/v1/publico/barberias/{slug}/barberos/{identificador}/calificaciones",
            get(opiniones),
        )
        .route(
            "/v1/publico/barberias/{slug}/disponibilidad",
            get(disponibilidad),
        )
        .route("/v1/publico/barberias/{slug}/citas", post(crear_cita))
        .route("/v1/publico/barberias/{slug}/espera", post(anotar))
        .route("/v1/publico/cita", get(enlace::ver))
        .route("/v1/publico/cita/asistencia", post(enlace::asistencia))
        .route("/v1/publico/cita/cancelacion", post(enlace::cancelacion))
        .route("/v1/publico/cita/calificacion", post(enlace::calificacion))
        .route("/v1/publico/cita/disponibilidad", get(horas_de_cita))
        .route("/v1/publico/cita/horario", put(cambiar_hora))
        .with_state(Arc::new(Publico {
            casos,
            enlaces,
            cabecera_ip,
            reservas: Limitador::new(10, 10 * MINUTO),
            consultas: Limitador::new(60, MINUTO),
            acciones: Limitador::new(10, 10 * MINUTO),
        }))
}

#[derive(Serialize, ToSchema)]
pub struct ServicioOfrecido {
    id: Uuid,
    nombre: String,
    duracion_min: i32,
    precio: i64,
}

#[derive(Serialize, ToSchema)]
pub struct BarberoOfrecido {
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
    foto: Option<String>,
    servicios: Vec<Uuid>,
    promedio: Option<f64>,
    calificaciones: u32,
}

#[derive(Serialize, ToSchema)]
pub struct PortadaRespuesta {
    nombre: String,
    whatsapp: Option<String>,
    moneda: String,
    /// En la zona de la barbería, `AAAA-MM-DD`.
    hoy: String,
    recibe_reservas: bool,
    fidelidad: Option<AnuncioFidelidadDato>,
    cumple: Option<CortesiaDato>,
    /// Se ofrece «Avísame cuando me toque volver».
    volver: bool,
    servicios: Vec<ServicioOfrecido>,
    barberos: Vec<BarberoOfrecido>,
    descripcion: String,
    direccion: String,
    mapa: Option<String>,
    instagram: Option<String>,
    tiktok: Option<String>,
    youtube: Option<String>,
    facebook: Option<String>,
    paleta: String,
    fondo: Option<String>,
    /// Nombre del archivo.
    logo: Option<String>,
    /// Nombre del archivo.
    portada: Option<String>,
}

impl From<Portada> for PortadaRespuesta {
    fn from(p: Portada) -> Self {
        let pagina = p.local.pagina;
        Self {
            descripcion: pagina.datos.descripcion,
            direccion: pagina.datos.direccion,
            mapa: pagina.datos.mapa,
            instagram: pagina.datos.redes.instagram,
            tiktok: pagina.datos.redes.tiktok,
            youtube: pagina.datos.redes.youtube,
            facebook: pagina.datos.redes.facebook,
            paleta: pagina.datos.paleta,
            fondo: pagina.datos.fondo,
            logo: pagina.logo,
            portada: pagina.portada,
            nombre: p.local.nombre,
            whatsapp: p.local.whatsapp,
            moneda: p.local.moneda,
            hoy: p.hoy.to_string(),
            recibe_reservas: p.recibe_reservas,
            fidelidad: p.fidelidad.map(Into::into),
            cumple: p.cumple.map(Into::into),
            volver: p.volver,
            servicios: p
                .oferta
                .servicios
                .into_iter()
                .map(|s| ServicioOfrecido {
                    id: s.id,
                    nombre: s.nombre,
                    duracion_min: s.duracion_min,
                    precio: s.precio,
                })
                .collect(),
            barberos: p
                .oferta
                .barberos
                .into_iter()
                .map(|b| BarberoOfrecido {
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
                    foto: b.foto,
                    servicios: b.servicios,
                    promedio: b.promedio,
                    calificaciones: b.calificaciones,
                })
                .collect(),
        }
    }
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Consulta {
    /// De 1 a 4, separados por comas. Sin ella vale `servicio`.
    servicios: Option<String>,
    /// Uno solo, como enviaba la versión anterior.
    servicio: Option<Uuid>,
    /// Sin él, «Cualquiera».
    barbero: Option<Uuid>,
    fecha: String,
}

#[derive(Serialize, ToSchema)]
pub struct HorasRespuesta {
    /// `HH:MM`.
    horas: Vec<String>,
    /// Día lleno: se puede pedir que avisen.
    espera: bool,
}

#[derive(Deserialize, ToSchema)]
pub struct CitaPeticion {
    /// De 1 a 4. Sin ella vale `servicio`.
    #[serde(default)]
    servicios: Vec<Uuid>,
    /// Uno solo, como enviaba la versión anterior.
    servicio: Option<Uuid>,
    barbero: Option<Uuid>,
    fecha: String,
    hora: String,
    nombre: String,
    apellido: String,
    celular: String,
    #[serde(default)]
    nota: String,
    autoriza: bool,
    /// Comprobante de Turnstile.
    turnstile: String,
    #[serde(default)]
    cumple: Option<CumpleDato>,
    #[serde(default)]
    volver: bool,
}

#[derive(Serialize, ToSchema)]
pub struct CitaRespuesta {
    /// Del enlace de la cita.
    codigo: String,
    barbero: String,
    servicio: String,
    fecha: String,
    hora: String,
    inicio_utc: String,
    duracion_min: i32,
    precio: i64,
    confirmada: bool,
}

impl CitaRespuesta {
    fn nueva(c: Cita, codigo: String) -> Self {
        Self {
            codigo,
            barbero: c.barbero,
            servicio: c.servicio,
            fecha: c.fecha.to_string(),
            hora: texto_hora(c.inicio),
            inicio_utc: c.inicio_utc,
            duracion_min: c.duracion_min,
            precio: c.precio,
            confirmada: c.confirmada,
        }
    }
}

#[utoipa::path(get, path = "/v1/publico/barberias/{slug}", params(("slug" = String, Path)),
    responses((status = 200, body = PortadaRespuesta)))]
pub async fn portada(
    State(p): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Path(slug): Path<String>,
) -> Result<Json<PortadaRespuesta>, ErrorApi> {
    Publico::contar(&p.consultas, &p.ip(&cabeceras, &extensiones))?;
    Ok(Json(p.casos.portada(&slug).await?.into()))
}

#[utoipa::path(get, path = "/v1/publico/barberias/{slug}/disponibilidad",
    params(("slug" = String, Path), Consulta),
    responses((status = 200, body = HorasRespuesta)))]
pub async fn disponibilidad(
    State(p): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Path(slug): Path<String>,
    consulta: Result<Query<Consulta>, QueryRejection>,
) -> Result<Json<HorasRespuesta>, ErrorApi> {
    Publico::contar(&p.consultas, &p.ip(&cabeceras, &extensiones))?;
    let Query(c) = consulta.map_err(|_| ErrorAcceso::DatoNoValido("consulta"))?;
    let servicios = match &c.servicios {
        Some(lista) => lista
            .split(',')
            .map(Uuid::parse_str)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| ErrorAcceso::DatoNoValido("servicio"))?,
        None => c.servicio.into_iter().collect(),
    };
    let d = p
        .casos
        .disponibles(&slug, &servicios, c.barbero, &c.fecha)
        .await?;
    Ok(Json(HorasRespuesta {
        horas: d.horas.into_iter().map(texto_hora).collect(),
        espera: d.espera,
    }))
}

#[utoipa::path(post, path = "/v1/publico/barberias/{slug}/citas",
    params(("slug" = String, Path), ("Idempotency-Key" = Uuid, Header)),
    request_body = CitaPeticion,
    responses((status = 201, body = CitaRespuesta)))]
pub async fn crear_cita(
    State(p): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Path(slug): Path<String>,
    clave: Result<Clave, ErrorApi>,
    Cuerpo(c): Cuerpo<CitaPeticion>,
) -> Result<(StatusCode, Json<CitaRespuesta>), ErrorApi> {
    let ip = p.ip(&cabeceras, &extensiones);
    Publico::contar(&p.reservas, &ip)?;
    let solicitud = SolicitudCita {
        clave: clave?.0,
        servicios: if c.servicios.is_empty() {
            c.servicio.into_iter().collect()
        } else {
            c.servicios
        },
        barbero: c.barbero,
        fecha: c.fecha,
        hora: c.hora,
        nombre: c.nombre,
        apellido: c.apellido,
        celular: c.celular,
        nota: c.nota,
        autoriza: c.autoriza,
        comprobante: c.turnstile,
        cumple: c.cumple.map(|d| (d.dia, d.mes)),
        volver: c.volver,
    };
    let cita = p.casos.reservar(&slug, &ip, solicitud).await?;
    let codigo = p.enlaces.codigo(cita.barberia_id, cita.id);
    Ok((
        StatusCode::CREATED,
        Json(CitaRespuesta::nueva(cita, codigo)),
    ))
}

#[derive(Serialize, ToSchema)]
pub struct TrabajosRespuesta {
    publicaciones: Vec<PublicacionDato>,
}

#[utoipa::path(get, path = "/v1/publico/barberias/{slug}/barberos/{identificador}",
    params(("slug" = String, Path), ("identificador" = String, Path)),
    responses((status = 200, body = TrabajosRespuesta)))]
pub async fn trabajos(
    State(p): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Path((slug, identificador)): Path<(String, String)>,
) -> Result<Json<TrabajosRespuesta>, ErrorApi> {
    Publico::contar(&p.consultas, &p.ip(&cabeceras, &extensiones))?;
    let publicaciones = p.casos.trabajos(&slug, &identificador).await?;
    Ok(Json(TrabajosRespuesta {
        publicaciones: publicaciones.into_iter().map(Into::into).collect(),
    }))
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ConsultaCambio {
    /// Sin él, «Cualquiera».
    barbero: Option<Uuid>,
    fecha: String,
}

#[utoipa::path(get, path = "/v1/publico/cita/disponibilidad",
    params(("X-Codigo-Cita" = String, Header), ConsultaCambio),
    responses((status = 200, body = HorasRespuesta)))]
pub async fn horas_de_cita(
    State(p): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    consulta: Result<Query<ConsultaCambio>, QueryRejection>,
) -> Result<Json<HorasRespuesta>, ErrorApi> {
    p.contar_consulta(&cabeceras, &extensiones)?;
    let codigo = enlace::codigo(&cabeceras)?;
    let Query(c) = consulta.map_err(|_| ErrorAcceso::DatoNoValido("consulta"))?;
    let horas = p
        .casos
        .horas_de_cambio(&p.enlaces, codigo, c.barbero, &c.fecha)
        .await?;
    Ok(Json(HorasRespuesta {
        horas: horas.into_iter().map(texto_hora).collect(),
        espera: false,
    }))
}

#[derive(Deserialize, ToSchema)]
pub struct HoraVistaDato {
    barbero: Uuid,
    fecha: String,
    hora: String,
}

#[derive(Deserialize, ToSchema)]
pub struct CambioHoraPeticion {
    /// Sin él, «Cualquiera».
    barbero: Option<Uuid>,
    fecha: String,
    hora: String,
    /// Lo que mostraba la página.
    visto: HoraVistaDato,
}

#[utoipa::path(put, path = "/v1/publico/cita/horario",
    params(("X-Codigo-Cita" = String, Header)), request_body = CambioHoraPeticion,
    responses((status = 200, body = EnlaceRespuesta)))]
pub async fn cambiar_hora(
    State(p): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Cuerpo(c): Cuerpo<CambioHoraPeticion>,
) -> Result<Json<EnlaceRespuesta>, ErrorApi> {
    p.contar_accion(&cabeceras, &extensiones)?;
    let solicitud = SolicitudCambio {
        barbero: c.barbero,
        fecha: c.fecha,
        hora: c.hora,
        visto: HorarioVisto {
            barbero: c.visto.barbero,
            fecha: c.visto.fecha,
            hora: c.visto.hora,
        },
    };
    let codigo = enlace::codigo(&cabeceras)?;
    let vista = p.casos.cambiar_hora(&p.enlaces, codigo, solicitud).await?;
    Ok(Json(vista.into()))
}

#[derive(Deserialize, ToSchema)]
pub struct EsperaPeticion {
    /// De 1 a 4.
    servicios: Vec<Uuid>,
    /// Sin él, «Cualquiera».
    barbero: Option<Uuid>,
    fecha: String,
    nombre: String,
    celular: String,
    autoriza: bool,
    /// Comprobante de Turnstile.
    turnstile: String,
}

#[derive(Serialize, ToSchema)]
pub struct AnotadoRespuesta {
    anotado: bool,
}

#[utoipa::path(post, path = "/v1/publico/barberias/{slug}/espera",
    params(("slug" = String, Path)), request_body = EsperaPeticion,
    responses((status = 201, body = AnotadoRespuesta)))]
pub async fn anotar(
    State(p): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Path(slug): Path<String>,
    Cuerpo(e): Cuerpo<EsperaPeticion>,
) -> Result<(StatusCode, Json<AnotadoRespuesta>), ErrorApi> {
    let ip = p.ip(&cabeceras, &extensiones);
    Publico::contar(&p.reservas, &ip)?;
    let solicitud = SolicitudEspera {
        servicios: e.servicios,
        barbero: e.barbero,
        fecha: e.fecha,
        nombre: e.nombre,
        celular: e.celular,
        autoriza: e.autoriza,
        comprobante: e.turnstile,
    };
    p.casos.anotar_en_espera(&slug, &ip, solicitud).await?;
    Ok((
        StatusCode::CREATED,
        Json(AnotadoRespuesta { anotado: true }),
    ))
}
