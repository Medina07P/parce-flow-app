//! Adaptador de entrada HTTP.

mod admin;
mod errores;
mod identidad;
mod openapi;

use std::sync::Arc;

use application::{Administracion, Identidades};
use axum::{
    Json, Router,
    routing::{delete, get, post},
};
use serde::Serialize;

#[derive(Serialize)]
struct Salud {
    estado: &'static str,
}

pub use openapi::contrato;

pub fn app(identidades: Arc<Identidades>, administracion: Arc<Administracion>) -> Router {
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
}

/// No consulta la base de datos, para que un monitor no la despierte.
async fn salud() -> Json<Salud> {
    Json(Salud { estado: "ok" })
}
