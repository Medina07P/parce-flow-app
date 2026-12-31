//! Ayudas de las pruebas contra Google: un servidor local y claves generadas al vuelo.
#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use application::TokenInvalido;
use async_trait::async_trait;
use aws_lc_rs::encoding::{AsDer, Pkcs8V1Der};
use aws_lc_rs::rsa::{KeyPair, KeySize};
use aws_lc_rs::signature::KeyPair as _;
use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use infrastructure::firebase::FuenteDeClaves;
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode, jwk::JwkSet};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

pub type Pedidos = Arc<Mutex<Vec<String>>>;

fn completa(leido: &[u8]) -> bool {
    let texto = String::from_utf8_lossy(leido);
    let Some((cabeceras, cuerpo)) = texto.split_once("\r\n\r\n") else {
        return false;
    };
    let largo = cabeceras
        .lines()
        .filter_map(|l| l.split_once(':'))
        .find(|(n, _)| n.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.trim().parse().ok())
        .unwrap_or(0);
    cuerpo.len() >= largo
}

/// Responde el token y los avisos, y guarda lo que le pidieron.
pub async fn servidor(estado: &'static str) -> (String, Pedidos) {
    let escucha = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", escucha.local_addr().unwrap());
    let pedidos = Pedidos::default();
    let guardados = pedidos.clone();
    tokio::spawn(async move {
        loop {
            let (mut conexion, _) = escucha.accept().await.unwrap();
            let mut leido = Vec::new();
            let mut trozo = [0; 4096];
            while !completa(&leido) {
                match conexion.read(&mut trozo).await {
                    Ok(0) | Err(_) => break,
                    Ok(n) => leido.extend_from_slice(&trozo[..n]),
                }
            }
            let pedido = String::from_utf8_lossy(&leido).into_owned();
            let cuerpo = if pedido.starts_with("POST /token") {
                r#"{"access_token":"pase","expires_in":3600}"#
            } else {
                "{}"
            };
            guardados.lock().unwrap().push(pedido);
            let respuesta = format!(
                "HTTP/1.1 {estado}\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\
                 connection: close\r\n\r\n{cuerpo}",
                cuerpo.len()
            );
            let _ = conexion.write_all(respuesta.as_bytes()).await;
        }
    });
    (url, pedidos)
}

/// La clave se genera en cada ejecución: no se guarda ninguna.
pub fn cuenta(url: &str) -> String {
    let par = KeyPair::generate(KeySize::Rsa2048).unwrap();
    let der = AsDer::<Pkcs8V1Der>::as_der(&par).unwrap();
    let pem = format!(
        "-----BEGIN {0}-----\n{1}\n-----END {0}-----\n",
        "PRIVATE KEY",
        STANDARD.encode(der.as_ref())
    );
    json!({
        "client_email": "api@mi-proyecto.iam.gserviceaccount.com",
        "private_key": pem,
        "project_id": "mi-proyecto",
        "token_uri": format!("{url}/token"),
    })
    .to_string()
}

pub struct Fijas(pub JwkSet);

#[async_trait]
impl FuenteDeClaves for Fijas {
    async fn obtener(&self) -> Result<JwkSet, TokenInvalido> {
        Ok(self.0.clone())
    }
}

/// Genera una clave de prueba en cada ejecución: no se guarda ninguna.
pub fn par() -> (EncodingKey, JwkSet) {
    let par = KeyPair::generate(KeySize::Rsa2048).unwrap();
    let der = AsDer::<Pkcs8V1Der>::as_der(&par).unwrap();
    let pem = format!(
        "-----BEGIN {0}-----\n{1}\n-----END {0}-----\n",
        "PRIVATE KEY",
        STANDARD.encode(der.as_ref())
    );
    let publica = par.public_key();
    let n = publica.modulus().big_endian_without_leading_zero().to_vec();
    let e = publica
        .exponent()
        .big_endian_without_leading_zero()
        .to_vec();
    let claves = serde_json::from_value(json!({"keys": [{
        "kty": "RSA", "alg": "RS256", "use": "sig", "kid": "prueba",
        "n": URL_SAFE_NO_PAD.encode(n), "e": URL_SAFE_NO_PAD.encode(e),
    }]}))
    .unwrap();
    (EncodingKey::from_rsa_pem(pem.as_bytes()).unwrap(), claves)
}

pub fn firmar(clave: &EncodingKey, reclamos: &Value) -> String {
    let mut cabecera = Header::new(Algorithm::RS256);
    cabecera.kid = Some("prueba".into());
    encode(&cabecera, reclamos, clave).unwrap()
}
