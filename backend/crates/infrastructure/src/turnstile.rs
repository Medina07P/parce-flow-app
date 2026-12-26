//! Comprobante de Cloudflare Turnstile.

use std::time::Duration;

use application::VerificadorHumano;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

const VERIFICACION: &str = "https://challenges.cloudflare.com/turnstile/v0/siteverify";

pub struct Turnstile {
    cliente: reqwest::Client,
    url: String,
    secreto: String,
}

#[derive(Serialize)]
struct Consulta<'a> {
    secret: &'a str,
    response: &'a str,
    remoteip: &'a str,
}

#[derive(Deserialize)]
struct Respuesta {
    success: bool,
}

impl Turnstile {
    pub fn new(secreto: String) -> Self {
        Self::en(VERIFICACION.into(), secreto)
    }

    pub fn en(url: String, secreto: String) -> Self {
        Self {
            cliente: reqwest::Client::new(),
            url,
            secreto,
        }
    }

    async fn consultar(&self, comprobante: &str, ip: &str) -> Result<bool, reqwest::Error> {
        let respuesta = self
            .cliente
            .post(&self.url)
            .timeout(Duration::from_secs(5))
            .json(&Consulta {
                secret: &self.secreto,
                response: comprobante,
                remoteip: ip,
            })
            .send()
            .await?
            .error_for_status()?;
        Ok(respuesta.json::<Respuesta>().await?.success)
    }
}

#[async_trait]
impl VerificadorHumano for Turnstile {
    async fn verificar(&self, comprobante: &str, ip: &str) -> bool {
        self.consultar(comprobante, ip)
            .await
            .unwrap_or_else(|error| {
                // Sin la dirección: nada del cliente va a los registros.
                eprintln!("Turnstile no respondió: {}", error.without_url());
                false
            })
    }
}
