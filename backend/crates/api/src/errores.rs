use application::ErrorAcceso;
use axum::{
    Json,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;

/// `application/problem+json` (RFC 9457) con un código estable.
#[derive(Serialize)]
struct Problema {
    title: String,
    status: u16,
    codigo: &'static str,
}

pub struct ErrorApi(ErrorAcceso);

impl From<ErrorAcceso> for ErrorApi {
    fn from(error: ErrorAcceso) -> Self {
        Self(error)
    }
}

impl IntoResponse for ErrorApi {
    fn into_response(self) -> Response {
        use ErrorAcceso::*;
        let (estado, codigo) = match &self.0 {
            SinSesion => (StatusCode::UNAUTHORIZED, "sin_sesion"),
            CorreoSinVerificar => (StatusCode::FORBIDDEN, "correo_sin_verificar"),
            NoEncontrada => (StatusCode::NOT_FOUND, "no_encontrada"),
            BarberiaSuspendida => (StatusCode::FORBIDDEN, "barberia_suspendida"),
            Repositorio(error) => {
                eprintln!("{error}");
                (StatusCode::SERVICE_UNAVAILABLE, "no_disponible")
            }
        };
        let title = match &self.0 {
            Repositorio(_) => "el servicio no está disponible".to_owned(),
            otro => otro.to_string(),
        };
        let cuerpo = Json(Problema {
            title,
            status: estado.as_u16(),
            codigo,
        });
        (
            estado,
            [(header::CONTENT_TYPE, "application/problem+json")],
            cuerpo,
        )
            .into_response()
    }
}
