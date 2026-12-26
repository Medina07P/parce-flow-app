use std::time::{SystemTime, UNIX_EPOCH};

use application::{TokenInvalido, VerificadorIdentidad};
use async_trait::async_trait;
use aws_lc_rs::encoding::{AsDer, Pkcs8V1Der};
use aws_lc_rs::rsa::{KeyPair, KeySize};
use aws_lc_rs::signature::KeyPair as _;
use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use infrastructure::firebase::{FuenteDeClaves, VerificadorFirebase};
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode, jwk::JwkSet};
use serde_json::{Value, json};

struct Fijas(JwkSet);

#[async_trait]
impl FuenteDeClaves for Fijas {
    async fn obtener(&self) -> Result<JwkSet, TokenInvalido> {
        Ok(self.0.clone())
    }
}

/// Genera una clave de prueba en cada ejecución: no se guarda ninguna.
fn par() -> (EncodingKey, JwkSet) {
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

fn reclamos() -> Value {
    let ahora = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    json!({
        "sub": "uid-1", "email": "ana@correo.com", "email_verified": true, "name": "Ana",
        "aud": "mi-proyecto", "iss": "https://securetoken.google.com/mi-proyecto",
        "exp": ahora + 600, "iat": ahora,
    })
}

fn firmar(clave: &EncodingKey, reclamos: &Value) -> String {
    let mut cabecera = Header::new(Algorithm::RS256);
    cabecera.kid = Some("prueba".into());
    encode(&cabecera, reclamos, clave).unwrap()
}

#[tokio::test]
async fn acepta_un_token_valido_y_rechaza_los_alterados() {
    let (clave, claves) = par();
    let verificador = VerificadorFirebase::new("mi-proyecto".into(), Box::new(Fijas(claves)));

    let ok = verificador
        .verificar(&firmar(&clave, &reclamos()))
        .await
        .unwrap();
    assert_eq!(
        (ok.correo.as_str(), ok.correo_verificado),
        ("ana@correo.com", true)
    );

    for (campo, valor) in [
        ("aud", json!("otro")),
        ("iss", json!("https://securetoken.google.com/otro")),
        ("exp", json!(1_000_000)),
        ("sub", json!("")),
    ] {
        let mut malos = reclamos();
        malos[campo] = valor;
        let token = firmar(&clave, &malos);
        assert!(verificador.verificar(&token).await.is_err(), "{campo}");
    }

    let (otra_clave, _) = par();
    let falso = firmar(&otra_clave, &reclamos());
    assert!(verificador.verificar(&falso).await.is_err());
    assert!(verificador.verificar("basura").await.is_err());
}
