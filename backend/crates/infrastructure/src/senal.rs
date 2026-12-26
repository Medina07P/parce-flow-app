//! La señal de cambios en Firestore (ADR 009): un contador por barbería, sin datos.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use application::SenalDeCambios;
use async_trait::async_trait;
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::sync::Mutex;
use uuid::Uuid;

const FIRESTORE: &str = "https://firestore.googleapis.com";
const ALCANCE: &str = "https://www.googleapis.com/auth/datastore";
/// Quien reserva espera esta respuesta: el aviso no puede demorarlo mucho.
const PLAZO: Duration = Duration::from_secs(2);
/// El pase se renueva un poco antes de vencer.
const MARGEN: u64 = 60;

/// Los campos que se usan del JSON de la cuenta de servicio.
#[derive(Deserialize)]
struct Cuenta {
    client_email: String,
    private_key: String,
    project_id: String,
    token_uri: String,
}

#[derive(Serialize)]
struct Reclamos<'a> {
    iss: &'a str,
    scope: &'a str,
    aud: &'a str,
    iat: u64,
    exp: u64,
}

#[derive(Deserialize)]
struct Respuesta {
    access_token: String,
    expires_in: u64,
}

struct Pase {
    token: String,
    vence: u64,
}

pub struct SenalFirestore {
    cliente: reqwest::Client,
    api: String,
    cuenta: Cuenta,
    clave: EncodingKey,
    pase: Mutex<Option<Pase>>,
}

impl SenalFirestore {
    pub fn new(cuenta_json: &str) -> Result<Self, String> {
        Self::en(FIRESTORE.into(), cuenta_json)
    }

    pub fn en(api: String, cuenta_json: &str) -> Result<Self, String> {
        // El motivo no se detalla: el archivo lleva la clave privada.
        let mal = |_| "la cuenta de servicio de Firebase no es válida".to_owned();
        let cuenta: Cuenta = serde_json::from_str(cuenta_json).map_err(|_| mal(()))?;
        let clave =
            EncodingKey::from_rsa_pem(cuenta.private_key.as_bytes()).map_err(|_| mal(()))?;
        Ok(Self {
            cliente: reqwest::Client::new(),
            api,
            cuenta,
            clave,
            pase: Mutex::new(None),
        })
    }

    async fn token(&self) -> Result<String, String> {
        let ahora = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_secs();
        let mut pase = self.pase.lock().await;
        if let Some(vigente) = pase.as_ref().filter(|p| p.vence > ahora + MARGEN) {
            return Ok(vigente.token.clone());
        }
        let reclamos = Reclamos {
            iss: &self.cuenta.client_email,
            scope: ALCANCE,
            aud: &self.cuenta.token_uri,
            iat: ahora,
            exp: ahora + 3600,
        };
        let firmado = encode(&Header::new(Algorithm::RS256), &reclamos, &self.clave)
            .map_err(|e| e.to_string())?;
        // Un JWT solo lleva caracteres que no hay que codificar.
        let cuerpo = format!(
            "grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Ajwt-bearer&assertion={firmado}"
        );
        let respuesta: Respuesta = self
            .cliente
            .post(&self.cuenta.token_uri)
            .timeout(PLAZO)
            .header("content-type", "application/x-www-form-urlencoded")
            .body(cuerpo)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(sin_direccion)?
            .json()
            .await
            .map_err(sin_direccion)?;
        *pase = Some(Pase {
            token: respuesta.access_token.clone(),
            vence: ahora + respuesta.expires_in,
        });
        Ok(respuesta.access_token)
    }

    async fn subir(&self, senal: Uuid) -> Result<(), String> {
        let base = format!("projects/{}/databases/(default)", self.cuenta.project_id);
        // Si el documento no existe, la transformación lo crea.
        let cambio = json!({ "writes": [{ "transform": {
            "document": format!("{base}/documents/senales/{senal}"),
            "fieldTransforms": [{ "fieldPath": "version", "increment": { "integerValue": "1" } }],
        }}]});
        self.cliente
            .post(format!("{}/v1/{base}/documents:commit", self.api))
            .timeout(PLAZO)
            .bearer_auth(self.token().await?)
            .json(&cambio)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(sin_direccion)?;
        Ok(())
    }
}

fn sin_direccion(error: reqwest::Error) -> String {
    error.without_url().to_string()
}

#[async_trait]
impl SenalDeCambios for SenalFirestore {
    async fn avisar(&self, senal: Uuid) {
        if let Err(motivo) = self.subir(senal).await {
            eprintln!("No se pudo avisar el cambio: {motivo}");
        }
    }
}
