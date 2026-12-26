//! El código del enlace de una cita: barbería, cita y su HMAC-SHA-256. No se guarda.

use application::FirmaDeEnlaces;
use aws_lc_rs::hmac;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use uuid::Uuid;

/// 64 bytes en base64 sin relleno.
const LARGO: usize = 86;

pub struct FirmaHmac(hmac::Key);

impl FirmaHmac {
    pub fn new(secreto: &str) -> Result<Self, String> {
        if secreto.len() < 32 {
            return Err("ENLACE_SECRETO necesita al menos 32 caracteres".into());
        }
        Ok(Self(hmac::Key::new(hmac::HMAC_SHA256, secreto.as_bytes())))
    }
}

impl FirmaDeEnlaces for FirmaHmac {
    fn codigo(&self, barberia: Uuid, cita: Uuid) -> String {
        let mut bytes = [barberia.as_bytes().as_slice(), cita.as_bytes()].concat();
        let marca = hmac::sign(&self.0, &bytes);
        bytes.extend_from_slice(marca.as_ref());
        URL_SAFE_NO_PAD.encode(bytes)
    }

    fn leer(&self, codigo: &str) -> Option<(Uuid, Uuid)> {
        if codigo.len() != LARGO {
            return None;
        }
        let bytes = URL_SAFE_NO_PAD.decode(codigo).ok()?;
        let (datos, marca) = bytes.split_at_checked(32)?;
        hmac::verify(&self.0, datos, marca).ok()?;
        Some((
            Uuid::from_slice(&datos[..16]).ok()?,
            Uuid::from_slice(&datos[16..]).ok()?,
        ))
    }
}
