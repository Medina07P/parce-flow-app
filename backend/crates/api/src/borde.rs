//! Lo que envuelve a la API publicada: el secreto del proxy y un registro por petición.

use std::sync::Arc;
use std::time::Instant;

use axum::{
    Router,
    extract::{MatchedPath, Request, State},
    http::{HeaderMap, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
};
use serde_json::json;
use uuid::Uuid;

/// A dónde va cada línea del registro.
pub type Salida = Arc<dyn Fn(String) + Send + Sync>;

#[derive(Clone)]
struct Borde {
    secreto: Option<Arc<str>>,
    salida: Salida,
}

pub fn borde(app: Router, secreto: Option<String>) -> Router {
    borde_con(app, secreto, Arc::new(|linea| println!("{linea}")))
}

pub fn borde_con(app: Router, secreto: Option<String>, salida: Salida) -> Router {
    let estado = Borde {
        secreto: secreto.map(Into::into),
        salida,
    };
    app.layer(middleware::from_fn_with_state(estado, atender))
}

async fn atender(State(borde): State<Borde>, peticion: Request, siguiente: Next) -> Response {
    let inicio = Instant::now();
    let metodo = peticion.method().clone();
    // La plantilla de la ruta, nunca la dirección: ahí pueden ir datos.
    let ruta = peticion
        .extensions()
        .get::<MatchedPath>()
        .map_or_else(|| "sin_ruta".to_owned(), |r| r.as_str().to_owned());
    let id = identificador(peticion.headers());
    let respuesta = if autorizada(borde.secreto.as_deref(), peticion.headers()) {
        siguiente.run(peticion).await
    } else {
        StatusCode::FORBIDDEN.into_response()
    };
    let estado = respuesta.status();
    (borde.salida)(
        json!({
            "severity": if estado.is_server_error() { "ERROR" } else { "INFO" },
            "id": id,
            "metodo": metodo.as_str(),
            "ruta": ruta,
            "estado": estado.as_u16(),
            "ms": u64::try_from(inicio.elapsed().as_millis()).unwrap_or(u64::MAX),
        })
        .to_string(),
    );
    respuesta
}

/// El del Worker, si tiene forma de identificador; si no, uno nuevo.
fn identificador(cabeceras: &HeaderMap) -> String {
    cabeceras
        .get("x-peticion-id")
        .and_then(|v| v.to_str().ok())
        .filter(|v| v.len() <= 64 && v.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
        .map_or_else(|| Uuid::new_v4().to_string(), str::to_owned)
}

fn autorizada(secreto: Option<&str>, cabeceras: &HeaderMap) -> bool {
    let Some(secreto) = secreto else { return true };
    cabeceras
        .get("x-proxy-secreto")
        .is_some_and(|v| iguales(v.as_bytes(), secreto.as_bytes()))
}

/// No corta en el primer byte distinto, para no delatar cuánto se acertó.
fn iguales(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |d, (x, y)| d | (x ^ y)) == 0
}
