//! Adaptador de entrada HTTP.

mod admin;
mod agenda;
mod avisos;
mod borde;
mod caja;
mod calificaciones;
mod catalogo;
mod clientes;
mod corte;
mod cuentas;
mod enlace;
mod errores;
mod errores_navegador;
mod espera;
mod fidelidad;
mod identidad;
mod invitar;
mod limite;
mod openapi;
mod pagina;
mod permisos;
mod portafolio;
mod publico;
mod registro;
mod reportes;

use std::sync::Arc;

use application::{Administracion, Agenda, Catalogo, Identidades, Permisos};
use axum::{
    Json, Router,
    extract::DefaultBodyLimit,
    routing::{delete, get, patch, post, put},
};
use serde::Serialize;

#[derive(Serialize)]
struct Salud {
    estado: &'static str,
}

pub use avisos::{VerificaTareas, avisos, avisos_admin, avisos_equipo};
pub use borde::{Salida, borde, borde_con};
pub use caja::caja;
pub use calificaciones::calificaciones;
pub use clientes::clientes;
pub use corte::corte;
pub use cuentas::cuentas;
pub use errores_navegador::errores_navegador;
pub use fidelidad::fidelidad;
pub use invitar::invitar;
pub use openapi::contrato;
pub use pagina::pagina;
pub use portafolio::portafolio;
pub use publico::publico;
pub use registro::registro;
pub use reportes::reportes;

/// Algo más que la foto más grande; lo que pase ni se lee.
const MAX_CUERPO_FOTO: usize = 600_000;

pub fn app(
    identidades: Arc<Identidades>,
    administracion: Arc<Administracion>,
    catalogo: Arc<Catalogo>,
    permisos: Arc<Permisos>,
    agenda: Arc<Agenda>,
) -> Router {
    let agenda = Router::new()
        .route("/v1/barberias/{id}/agenda", get(agenda::dia))
        .route("/v1/barberias/{id}/espera", get(espera::lista))
        .route(
            "/v1/barberias/{id}/espera/{entrada}",
            delete(espera::quitar),
        )
        .route("/v1/barberias/{id}/solicitudes", get(agenda::solicitudes))
        .route(
            "/v1/barberias/{id}/permisos/{pid}/citas",
            get(agenda::afectadas),
        )
        .route(
            "/v1/barberias/{id}/clientes/inasistencias",
            post(agenda::faltas),
        )
        .route(
            "/v1/barberias/{id}/clientes/buscar",
            post(agenda::buscar_clientes),
        )
        .route("/v1/barberias/{id}/citas", post(agenda::crear))
        .route("/v1/barberias/{id}/citas/{cita}", put(agenda::mover))
        .route(
            "/v1/barberias/{id}/citas/{cita}/estado",
            post(agenda::cambiar_estado),
        )
        .route(
            "/v1/barberias/{id}/citas/{cita}/pago",
            put(agenda::anotar_pago),
        )
        .route(
            "/v1/barberias/{id}/barberos/{bid}/permisos",
            get(agenda::permisos).put(agenda::guardar_permisos),
        )
        .route("/v1/barberias/{id}/senal", get(agenda::senal))
        .with_state(agenda);
    let permisos = Router::new()
        .route(
            "/v1/barberias/{id}/permisos",
            get(permisos::listar).post(permisos::crear),
        )
        .route(
            "/v1/barberias/{id}/permisos/{pid}",
            patch(permisos::responder),
        )
        .with_state(permisos);
    let barberia = Router::new()
        .route(
            "/v1/barberias/{id}/servicios",
            get(catalogo::servicios).post(catalogo::crear_servicio),
        )
        .route(
            "/v1/barberias/{id}/servicios/{sid}",
            patch(catalogo::cambiar_servicio),
        )
        .route(
            "/v1/barberias/{id}/barberos",
            get(catalogo::barberos).post(catalogo::crear_barbero),
        )
        .route(
            "/v1/barberias/{id}/barberos/{bid}",
            patch(catalogo::cambiar_barbero),
        )
        .route(
            "/v1/barberias/{id}/barberos/{bid}/horario",
            put(catalogo::cambiar_horario),
        )
        .route(
            "/v1/barberias/{id}/barberos/{bid}/acceso",
            put(catalogo::dar_acceso).delete(catalogo::quitar_acceso),
        )
        .route(
            "/v1/barberias/{id}/barberos/{bid}/perfil",
            patch(catalogo::cambiar_perfil),
        )
        .route(
            "/v1/barberias/{id}/barberos/{bid}/foto",
            put(catalogo::poner_foto)
                .delete(catalogo::quitar_foto)
                .layer(DefaultBodyLimit::max(MAX_CUERPO_FOTO)),
        )
        .route(
            "/v1/barberias/{id}/ajustes",
            get(catalogo::ajustes).patch(catalogo::cambiar_ajustes),
        )
        .route("/v1/fotos/{nombre}", get(catalogo::foto))
        .with_state(catalogo);
    let admin = Router::new()
        .route("/v1/admin/barberias", get(admin::listar).post(admin::crear))
        .route(
            "/v1/admin/barberias/{id}",
            get(admin::ver).patch(admin::cambiar),
        )
        .route(
            "/v1/admin/barberias/{id}/duenos",
            post(admin::agregar_dueno),
        )
        .route(
            "/v1/admin/barberias/{id}/duenos/{membresia}",
            delete(admin::quitar_dueno),
        )
        .route(
            "/v1/admin/barberias/{id}/pagos",
            post(admin::registrar_pago),
        )
        .with_state(administracion);
    Router::new()
        .route("/v1/salud", get(salud))
        .route("/v1/yo", get(identidad::yo))
        .route("/v1/barberias/{id}", get(identidad::panel))
        .with_state(identidades)
        .merge(admin)
        .merge(barberia)
        .merge(permisos)
        .merge(agenda)
}

/// No consulta la base de datos, para que un monitor no la despierte.
async fn salud() -> Json<Salud> {
    Json(Salud { estado: "ok" })
}
