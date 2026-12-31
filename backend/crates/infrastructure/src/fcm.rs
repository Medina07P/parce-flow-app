//! El envío de avisos por Firebase Cloud Messaging (HTTP v1).

use application::{Aviso, Entrega, EnviadorDeAvisos, ErrorAviso};
use async_trait::async_trait;
use reqwest::StatusCode;
use serde_json::json;

use crate::google::{PLAZO, PaseDeGoogle, sin_direccion};

const FCM: &str = "https://fcm.googleapis.com";
const ALCANCE: &str = "https://www.googleapis.com/auth/firebase.messaging";

pub struct Fcm {
    api: String,
    google: PaseDeGoogle,
}

impl Fcm {
    pub fn new(cuenta_json: &str) -> Result<Self, String> {
        Self::en(FCM.into(), cuenta_json)
    }

    pub fn en(api: String, cuenta_json: &str) -> Result<Self, String> {
        Ok(Self {
            api,
            google: PaseDeGoogle::new(cuenta_json, ALCANCE)?,
        })
    }

    async fn mandar(&self, token: &str, aviso: &Aviso) -> Result<Entrega, String> {
        // Solo datos: el service worker arma la notificación.
        let mut datos =
            json!({ "titulo": aviso.titulo, "cuerpo": aviso.cuerpo, "cita": aviso.cita });
        if let Some(ruta) = &aviso.ruta {
            datos["ruta"] = json!(ruta);
        }
        let mensaje = json!({ "message": {
            "token": token,
            "data": datos,
            "webpush": { "headers": { "Urgency": "high", "TTL": "3600" } },
        }});
        let respuesta = self
            .google
            .cliente
            .post(format!(
                "{}/v1/projects/{}/messages:send",
                self.api, self.google.cuenta.project_id
            ))
            .timeout(PLAZO)
            .bearer_auth(self.google.token().await?)
            .json(&mensaje)
            .send()
            .await
            .map_err(sin_direccion)?;
        if respuesta.status() == StatusCode::NOT_FOUND {
            return Ok(Entrega::Desaparecida);
        }
        respuesta.error_for_status().map_err(sin_direccion)?;
        Ok(Entrega::Entregada)
    }
}

#[async_trait]
impl EnviadorDeAvisos for Fcm {
    async fn enviar(&self, token: &str, aviso: &Aviso) -> Result<Entrega, ErrorAviso> {
        self.mandar(token, aviso)
            .await
            .map_err(|e| ErrorAviso(format!("envío: {e}")))
    }
}
