//! La señal de cambios en Firestore (ADR 009): un contador por barbería, sin datos.

use application::SenalDeCambios;
use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use crate::google::{PLAZO, PaseDeGoogle, sin_direccion};

const FIRESTORE: &str = "https://firestore.googleapis.com";
const ALCANCE: &str = "https://www.googleapis.com/auth/datastore";

pub struct SenalFirestore {
    api: String,
    google: PaseDeGoogle,
}

impl SenalFirestore {
    pub fn new(cuenta_json: &str) -> Result<Self, String> {
        Self::en(FIRESTORE.into(), cuenta_json)
    }

    pub fn en(api: String, cuenta_json: &str) -> Result<Self, String> {
        Ok(Self {
            api,
            google: PaseDeGoogle::new(cuenta_json, ALCANCE)?,
        })
    }

    async fn subir(&self, senal: Uuid) -> Result<(), String> {
        let base = format!(
            "projects/{}/databases/(default)",
            self.google.cuenta.project_id
        );
        // Si el documento no existe, la transformación lo crea.
        let cambio = json!({ "writes": [{ "transform": {
            "document": format!("{base}/documents/senales/{senal}"),
            "fieldTransforms": [{ "fieldPath": "version", "increment": { "integerValue": "1" } }],
        }}]});
        self.google
            .cliente
            .post(format!("{}/v1/{base}/documents:commit", self.api))
            .timeout(PLAZO)
            .bearer_auth(self.google.token().await?)
            .json(&cambio)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(sin_direccion)?;
        Ok(())
    }
}

#[async_trait]
impl SenalDeCambios for SenalFirestore {
    async fn avisar(&self, senal: Uuid) {
        if let Err(motivo) = self.subir(senal).await {
            eprintln!("No se pudo avisar el cambio: {motivo}");
        }
    }
}
