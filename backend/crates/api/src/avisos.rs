//! Rutas de los avisos (spec 12c): las del cliente, con su código, las del equipo, con su
//! sesión, y la de las tareas.

use std::sync::Arc;
use std::time::Duration;

use application::{Avisos, AvisosDeNegocio, AvisosEquipo, ErrorAcceso, Tarea};
use async_trait::async_trait;
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{Extensions, HeaderMap, StatusCode, header},
    routing::{get, post, put},
};
use domain::Fecha;
use infrastructure::tareas::VerificadorDeTareas;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::admin::Cuerpo;
use crate::enlace::codigo;
use crate::errores::ErrorApi;
use crate::identidad::Token;
use crate::limite::Limitador;
use crate::publico::ip_de;

/// Quién puede pedir un recordatorio: solo la cola de tareas.
#[async_trait]
pub trait VerificaTareas: Send + Sync {
    async fn verificar(&self, token: &str) -> bool;
}

#[async_trait]
impl VerificaTareas for VerificadorDeTareas {
    async fn verificar(&self, token: &str) -> bool {
        VerificadorDeTareas::verificar(self, token).await
    }
}

pub struct Rutas {
    casos: Arc<Avisos>,
    tareas: Option<Arc<dyn VerificaTareas>>,
    cabecera_ip: Option<String>,
    acciones: Limitador,
    consultas: Limitador,
}

type Estado = State<Arc<Rutas>>;

impl Rutas {
    fn contar(&self, cabeceras: &HeaderMap, extensiones: &Extensions) -> Result<(), ErrorApi> {
        let ip = ip_de(self.cabecera_ip.as_deref(), cabeceras, extensiones);
        if self.acciones.permitir(&ip, std::time::Instant::now()) {
            Ok(())
        } else {
            Err(ErrorAcceso::DemasiadasPeticiones.into())
        }
    }
}

pub fn avisos(
    casos: Arc<Avisos>,
    tareas: Option<Arc<dyn VerificaTareas>>,
    cabecera_ip: Option<String>,
) -> Router {
    Router::new()
        .route("/v1/publico/cita/avisos", put(activar).delete(quitar))
        .route(
            "/v1/publico/cita/volver",
            get(ver_volver).put(cambiar_volver),
        )
        .route("/v1/interno/recordatorios", post(recordar))
        .with_state(Arc::new(Rutas {
            casos,
            tareas,
            cabecera_ip,
            acciones: Limitador::new(10, Duration::from_secs(600)),
            consultas: Limitador::new(120, Duration::from_secs(600)),
        }))
}

#[derive(Deserialize, ToSchema)]
pub struct DispositivoPeticion {
    /// El de Firebase Cloud Messaging.
    token: String,
    /// También avisar de los premios.
    #[serde(default)]
    premios: bool,
}

#[derive(Serialize, ToSchema)]
pub struct AvisosRespuesta {
    /// Para que el celular sepa qué enlace abrir al tocar el aviso.
    cita: Uuid,
}

#[utoipa::path(put, path = "/v1/publico/cita/avisos",
    params(("X-Codigo-Cita" = String, Header)), request_body = DispositivoPeticion,
    responses((status = 200, body = AvisosRespuesta)))]
pub async fn activar(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Cuerpo(c): Cuerpo<DispositivoPeticion>,
) -> Result<Json<AvisosRespuesta>, ErrorApi> {
    r.contar(&cabeceras, &extensiones)?;
    let cita = r.casos.activar(codigo(&cabeceras)?, &c.token).await?;
    r.casos
        .premios(codigo(&cabeceras)?, &c.token, c.premios)
        .await?;
    Ok(Json(AvisosRespuesta { cita }))
}

#[utoipa::path(delete, path = "/v1/publico/cita/avisos",
    params(("X-Codigo-Cita" = String, Header)), request_body = DispositivoPeticion,
    responses((status = 204)))]
pub async fn quitar(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Cuerpo(c): Cuerpo<DispositivoPeticion>,
) -> Result<StatusCode, ErrorApi> {
    r.contar(&cabeceras, &extensiones)?;
    r.casos.quitar(codigo(&cabeceras)?, &c.token).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Serialize, ToSchema)]
pub struct VolverRespuesta {
    /// La barbería tiene los recordatorios encendidos.
    ofrece: bool,
    activo: bool,
    /// Sin valor, en automático.
    semanas: Option<u8>,
}

#[derive(Deserialize, ToSchema)]
pub struct VolverPeticion {
    activo: bool,
    #[serde(default)]
    semanas: Option<u8>,
    /// El de Firebase, si en este celular dio permiso de notificaciones.
    #[serde(default)]
    token: Option<String>,
}

#[utoipa::path(get, path = "/v1/publico/cita/volver",
    params(("X-Codigo-Cita" = String, Header)),
    responses((status = 200, body = VolverRespuesta)))]
pub async fn ver_volver(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
) -> Result<Json<VolverRespuesta>, ErrorApi> {
    let ip = ip_de(r.cabecera_ip.as_deref(), &cabeceras, &extensiones);
    if !r.consultas.permitir(&ip, std::time::Instant::now()) {
        return Err(ErrorAcceso::DemasiadasPeticiones.into());
    }
    let p = r.casos.preferencia_volver(codigo(&cabeceras)?).await?;
    Ok(Json(VolverRespuesta {
        ofrece: p.ofrece,
        activo: p.activo,
        semanas: p.semanas,
    }))
}

#[utoipa::path(put, path = "/v1/publico/cita/volver",
    params(("X-Codigo-Cita" = String, Header)), request_body = VolverPeticion,
    responses((status = 200, body = AvisosRespuesta)))]
pub async fn cambiar_volver(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Cuerpo(c): Cuerpo<VolverPeticion>,
) -> Result<Json<AvisosRespuesta>, ErrorApi> {
    r.contar(&cabeceras, &extensiones)?;
    let codigo = codigo(&cabeceras)?;
    r.casos
        .guardar_volver(codigo, c.activo, c.semanas, c.token.as_deref())
        .await?;
    Ok(Json(AvisosRespuesta {
        cita: r.casos.cita_de(codigo)?,
    }))
}

/// Lo que la cola trae: el recordatorio de una cita o el fin de una prueba.
#[derive(Deserialize)]
#[serde(untagged)]
pub enum TareaPeticion {
    Cita {
        barberia: Uuid,
        cita: Uuid,
        inicio: i64,
        revisar: bool,
    },
    FinDePrueba {
        barberia: Uuid,
        prueba_hasta: i32,
    },
    Premio {
        barberia: Uuid,
        premio: Uuid,
    },
    Volver {
        barberia: Uuid,
        volver: Uuid,
        cuando: i64,
    },
}

/// Sin límite por IP: entra solo quien Google firma. Con 503, la tarea se reintenta.
pub async fn recordar(
    State(r): Estado,
    cabeceras: HeaderMap,
    Cuerpo(c): Cuerpo<TareaPeticion>,
) -> StatusCode {
    let token = cabeceras
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));
    let permitido = match (&r.tareas, token) {
        (Some(tareas), Some(token)) => tareas.verificar(token).await,
        _ => false,
    };
    if !permitido {
        return StatusCode::FORBIDDEN;
    }
    let hecho = match c {
        TareaPeticion::Volver {
            barberia,
            volver,
            cuando,
        } => r.casos.avisar_volver(barberia, volver, cuando).await,
        TareaPeticion::Premio { barberia, premio } => r.casos.avisar_premio(barberia, premio).await,
        TareaPeticion::Cita {
            barberia,
            cita,
            inicio,
            revisar,
        } => {
            let tarea = Tarea {
                barberia,
                cita,
                inicio,
                revisar,
            };
            r.casos.recordar(tarea).await
        }
        TareaPeticion::FinDePrueba {
            barberia,
            prueba_hasta,
        } => {
            r.casos
                .fin_de_prueba(barberia, Fecha::desde_dias(prueba_hasta))
                .await
        }
    };
    match hecho {
        Ok(()) => StatusCode::NO_CONTENT,
        Err(e) => {
            eprintln!("No se pudo enviar el aviso programado: {e}");
            StatusCode::SERVICE_UNAVAILABLE
        }
    }
}

type Equipo = State<Arc<AvisosEquipo>>;

pub fn avisos_equipo(casos: Arc<AvisosEquipo>) -> Router {
    Router::new()
        .route(
            "/v1/barberias/{id}/avisos",
            put(activar_del_equipo).delete(quitar_del_equipo),
        )
        .with_state(casos)
}

#[utoipa::path(put, path = "/v1/barberias/{id}/avisos",
    params(("id" = Uuid, Path)), request_body = DispositivoPeticion,
    responses((status = 204)))]
pub async fn activar_del_equipo(
    State(casos): Equipo,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Cuerpo(c): Cuerpo<DispositivoPeticion>,
) -> Result<StatusCode, ErrorApi> {
    casos.activar(&token, id, &c.token).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path = "/v1/barberias/{id}/avisos",
    params(("id" = Uuid, Path)), request_body = DispositivoPeticion,
    responses((status = 204)))]
pub async fn quitar_del_equipo(
    State(casos): Equipo,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Cuerpo(c): Cuerpo<DispositivoPeticion>,
) -> Result<StatusCode, ErrorApi> {
    casos.quitar(&token, id, &c.token).await?;
    Ok(StatusCode::NO_CONTENT)
}

type Negocio = State<Arc<AvisosDeNegocio>>;

pub fn avisos_admin(casos: Arc<AvisosDeNegocio>) -> Router {
    Router::new()
        .route(
            "/v1/admin/avisos",
            put(activar_del_admin).delete(quitar_del_admin),
        )
        .with_state(casos)
}

#[utoipa::path(put, path = "/v1/admin/avisos", request_body = DispositivoPeticion,
    responses((status = 204)))]
pub async fn activar_del_admin(
    State(casos): Negocio,
    Token(token): Token,
    Cuerpo(c): Cuerpo<DispositivoPeticion>,
) -> Result<StatusCode, ErrorApi> {
    casos.activar(&token, &c.token).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path = "/v1/admin/avisos", request_body = DispositivoPeticion,
    responses((status = 204)))]
pub async fn quitar_del_admin(
    State(casos): Negocio,
    Token(token): Token,
    Cuerpo(c): Cuerpo<DispositivoPeticion>,
) -> Result<StatusCode, ErrorApi> {
    casos.quitar(&token, &c.token).await?;
    Ok(StatusCode::NO_CONTENT)
}
