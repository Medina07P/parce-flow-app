//! Adaptador de entrada HTTP.

use axum::{Json, Router, routing::get};
use serde::Serialize;

#[derive(Serialize)]
struct Salud {
    estado: &'static str,
}

pub fn app() -> Router {
    Router::new().route("/v1/salud", get(salud))
}

/// No consulta la base de datos, para que un monitor no la despierte.
async fn salud() -> Json<Salud> {
    Json(Salud { estado: "ok" })
}
