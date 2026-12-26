//! Adaptador de entrada HTTP.

mod errores;
mod identidad;

use std::sync::Arc;

use application::Identidades;
use axum::{Json, Router, routing::get};
use serde::Serialize;

#[derive(Serialize)]
struct Salud {
    estado: &'static str,
}

pub fn app(identidades: Arc<Identidades>) -> Router {
    Router::new()
        .route("/v1/salud", get(salud))
        .route("/v1/yo", get(identidad::yo))
        .route("/v1/barberias/{id}", get(identidad::panel))
        .with_state(identidades)
}

/// No consulta la base de datos, para que un monitor no la despierte.
async fn salud() -> Json<Salud> {
    Json(Salud { estado: "ok" })
}
