//! Averigua a qué pieza lleva un enlace corto de «Compartir», sin salir de su red.

use std::time::Duration;

use domain::{RedVideo, enlace_directo};
use reqwest::{Url, header::LOCATION};

const SALTOS: usize = 3;

pub struct Seguidor {
    cliente: reqwest::Client,
    /// A qué direcciones se les puede preguntar.
    permitida: fn(RedVideo, &str) -> bool,
}

impl Seguidor {
    pub fn new() -> Result<Self, reqwest::Error> {
        Self::en(RedVideo::es_suyo)
    }

    pub fn en(permitida: fn(RedVideo, &str) -> bool) -> Result<Self, reqwest::Error> {
        // Cada salto se comprueba antes de darlo.
        let cliente = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(5))
            .user_agent("parce-flow (+https://parceflow.com)")
            .build()?;
        Ok(Self { cliente, permitida })
    }

    /// La dirección completa; `None` si la red no la entrega o lleva a otra cosa.
    pub async fn seguir(&self, red: RedVideo, enlace: &str) -> Option<String> {
        let mut url = Url::parse(enlace).ok()?;
        for _ in 0..SALTOS {
            if !(self.permitida)(red, url.as_str()) {
                return None;
            }
            let respuesta = self.cliente.get(url.clone()).send().await.ok()?;
            if !respuesta.status().is_redirection() {
                return None;
            }
            let destino = respuesta.headers().get(LOCATION)?.to_str().ok()?;
            url = url.join(destino).ok()?;
            if let Some(directo) = enlace_directo(red, url.as_str()) {
                return Some(directo);
            }
        }
        None
    }
}
