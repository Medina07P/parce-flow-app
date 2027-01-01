//! Los recordatorios en Cloud Tasks y la comprobación de que es él quien llama (ADR 014).

use application::{
    ErrorAviso, ProgramadorDeFinDePrueba, ProgramadorDePremios, ProgramadorDeRecordatorios,
    ProgramadorDeVolver, Tarea,
};
use async_trait::async_trait;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use domain::Fecha;
use jiff::Timestamp;
use jsonwebtoken::{Algorithm, Validation, decode, decode_header};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::firebase::{CacheDeClaves, FuenteDeClaves};
use crate::google::{PLAZO, PaseDeGoogle, sin_direccion};

const CLOUD_TASKS: &str = "https://cloudtasks.googleapis.com";
const ALCANCE: &str = "https://www.googleapis.com/auth/cloud-tasks";

pub struct CloudTasks {
    api: String,
    google: PaseDeGoogle,
    cola: String,
    destino: String,
}

impl CloudTasks {
    pub fn new(cuenta_json: &str, cola: String, destino: String) -> Result<Self, String> {
        Self::en(CLOUD_TASKS.into(), cuenta_json, cola, destino)
    }

    pub fn en(
        api: String,
        cuenta_json: &str,
        cola: String,
        destino: String,
    ) -> Result<Self, String> {
        Ok(Self {
            api,
            google: PaseDeGoogle::new(cuenta_json, ALCANCE)?,
            cola,
            destino,
        })
    }

    /// Las tareas llegan firmadas con la misma cuenta que las crea.
    pub fn correo(&self) -> &str {
        &self.google.cuenta.client_email
    }

    async fn encolar(&self, cuerpo: serde_json::Value, cuando: i64) -> Result<(), String> {
        let hora = Timestamp::from_second(cuando).map_err(|e| e.to_string())?;
        let pedido = json!({ "task": {
            "scheduleTime": hora.to_string(),
            "httpRequest": {
                "url": self.destino,
                "httpMethod": "POST",
                "headers": { "Content-Type": "application/json" },
                "body": STANDARD.encode(cuerpo.to_string()),
                "oidcToken": {
                    "serviceAccountEmail": self.correo(),
                    "audience": self.destino,
                },
            },
        }});
        self.google
            .cliente
            .post(format!("{}/v2/{}/tasks", self.api, self.cola))
            .timeout(PLAZO)
            .bearer_auth(self.google.token().await?)
            .json(&pedido)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(sin_direccion)?;
        Ok(())
    }
}

#[async_trait]
impl ProgramadorDeRecordatorios for CloudTasks {
    async fn programar(&self, tarea: &Tarea, cuando: i64) -> Result<(), ErrorAviso> {
        let cuerpo = json!({
            "barberia": tarea.barberia, "cita": tarea.cita,
            "inicio": tarea.inicio, "revisar": tarea.revisar,
        });
        self.encolar(cuerpo, cuando)
            .await
            .map_err(|e| ErrorAviso(format!("programación: {e}")))
    }
}

#[async_trait]
impl ProgramadorDeFinDePrueba for CloudTasks {
    async fn programar_fin(
        &self,
        barberia: Uuid,
        hasta: Fecha,
        cuando: i64,
    ) -> Result<(), ErrorAviso> {
        let cuerpo = json!({ "barberia": barberia, "prueba_hasta": hasta.dias() });
        self.encolar(cuerpo, cuando)
            .await
            .map_err(|e| ErrorAviso(format!("programación: {e}")))
    }
}

#[async_trait]
impl ProgramadorDePremios for CloudTasks {
    async fn programar_premio(
        &self,
        barberia: Uuid,
        premio: Uuid,
        cuando: i64,
    ) -> Result<(), ErrorAviso> {
        let cuerpo = json!({ "barberia": barberia, "premio": premio });
        self.encolar(cuerpo, cuando)
            .await
            .map_err(|e| ErrorAviso(format!("programación: {e}")))
    }
}

#[async_trait]
impl ProgramadorDeVolver for CloudTasks {
    async fn programar_volver(
        &self,
        barberia: Uuid,
        cliente: Uuid,
        cuando: i64,
    ) -> Result<(), ErrorAviso> {
        let cuerpo = json!({ "barberia": barberia, "volver": cliente, "cuando": cuando });
        self.encolar(cuerpo, cuando)
            .await
            .map_err(|e| ErrorAviso(format!("programación: {e}")))
    }
}

#[derive(Deserialize)]
struct Identidad {
    email: String,
    #[serde(default)]
    email_verified: bool,
}

/// El token OIDC que Google pone en cada tarea.
pub struct VerificadorDeTareas {
    destino: String,
    correo: String,
    claves: CacheDeClaves,
}

impl VerificadorDeTareas {
    pub fn new(destino: String, correo: String, fuente: Box<dyn FuenteDeClaves>) -> Self {
        Self {
            destino,
            correo,
            claves: CacheDeClaves::new(fuente),
        }
    }

    pub async fn verificar(&self, token: &str) -> bool {
        let Some(kid) = decode_header(token).ok().and_then(|c| c.kid) else {
            return false;
        };
        let Ok(clave) = self.claves.clave(&kid).await else {
            return false;
        };
        let mut reglas = Validation::new(Algorithm::RS256);
        reglas.set_audience(&[&self.destino]);
        reglas.set_issuer(&["https://accounts.google.com"]);
        reglas.set_required_spec_claims(&["exp", "aud", "iss"]);
        decode::<Identidad>(token, &clave, &reglas)
            .is_ok_and(|d| d.claims.email_verified && d.claims.email == self.correo)
    }
}
