use std::time::{Duration, Instant};

use application::{IdentidadExterna, TokenInvalido, VerificadorIdentidad};
use async_trait::async_trait;
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header, jwk::JwkSet};
use serde::Deserialize;
use tokio::sync::Mutex;

const URL_CLAVES: &str =
    "https://www.googleapis.com/service_accounts/v1/jwk/securetoken@system.gserviceaccount.com";
const VIGENCIA: Duration = Duration::from_secs(3600);
/// Evita pedir las claves una y otra vez por tokens con un `kid` inventado.
const ESPERA_MINIMA: Duration = Duration::from_secs(60);

#[async_trait]
pub trait FuenteDeClaves: Send + Sync {
    async fn obtener(&self) -> Result<JwkSet, TokenInvalido>;
}

pub struct ClavesDeGoogle {
    cliente: reqwest::Client,
    url: &'static str,
}

impl ClavesDeGoogle {
    pub fn new() -> Self {
        Self::en(URL_CLAVES)
    }

    pub fn en(url: &'static str) -> Self {
        Self {
            cliente: reqwest::Client::new(),
            url,
        }
    }
}

impl Default for ClavesDeGoogle {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl FuenteDeClaves for ClavesDeGoogle {
    async fn obtener(&self) -> Result<JwkSet, TokenInvalido> {
        let respuesta = self
            .cliente
            .get(self.url)
            .timeout(Duration::from_secs(5))
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|_| TokenInvalido)?;
        respuesta.json().await.map_err(|_| TokenInvalido)
    }
}

#[derive(Deserialize)]
struct Reclamos {
    sub: String,
    email: Option<String>,
    #[serde(default)]
    email_verified: bool,
    name: Option<String>,
}

/// Las claves públicas de quien firma, guardadas un rato.
pub(crate) struct CacheDeClaves {
    fuente: Box<dyn FuenteDeClaves>,
    cache: Mutex<Option<(Instant, JwkSet)>>,
}

impl CacheDeClaves {
    pub fn new(fuente: Box<dyn FuenteDeClaves>) -> Self {
        Self {
            fuente,
            cache: Mutex::new(None),
        }
    }

    pub async fn clave(&self, kid: &str) -> Result<DecodingKey, TokenInvalido> {
        let mut cache = self.cache.lock().await;
        let renovar = match cache.as_ref() {
            None => true,
            Some((momento, claves)) => {
                let edad = momento.elapsed();
                edad > VIGENCIA || (claves.find(kid).is_none() && edad > ESPERA_MINIMA)
            }
        };
        if renovar {
            *cache = Some((Instant::now(), self.fuente.obtener().await?));
        }
        let jwk = cache
            .as_ref()
            .and_then(|(_, c)| c.find(kid))
            .ok_or(TokenInvalido)?;
        DecodingKey::from_jwk(jwk).map_err(|_| TokenInvalido)
    }
}

/// Valida tokens de Firebase: firma, emisor, audiencia y vencimiento.
pub struct VerificadorFirebase {
    proyecto: String,
    claves: CacheDeClaves,
}

impl VerificadorFirebase {
    pub fn new(proyecto: String, fuente: Box<dyn FuenteDeClaves>) -> Self {
        Self {
            proyecto,
            claves: CacheDeClaves::new(fuente),
        }
    }
}

#[async_trait]
impl VerificadorIdentidad for VerificadorFirebase {
    async fn verificar(&self, token: &str) -> Result<IdentidadExterna, TokenInvalido> {
        let kid = decode_header(token)
            .map_err(|_| TokenInvalido)?
            .kid
            .ok_or(TokenInvalido)?;
        let clave = self.claves.clave(&kid).await?;
        let mut reglas = Validation::new(Algorithm::RS256);
        reglas.set_audience(&[&self.proyecto]);
        reglas.set_issuer(&[format!("https://securetoken.google.com/{}", self.proyecto)]);
        reglas.set_required_spec_claims(&["exp", "aud", "iss", "sub"]);
        let c = decode::<Reclamos>(token, &clave, &reglas)
            .map_err(|_| TokenInvalido)?
            .claims;
        if c.sub.is_empty() {
            return Err(TokenInvalido);
        }
        let correo = c.email.ok_or(TokenInvalido)?;
        Ok(IdentidadExterna {
            uid: c.sub,
            nombre: c.name.unwrap_or_default(),
            correo,
            correo_verificado: c.email_verified,
        })
    }
}
