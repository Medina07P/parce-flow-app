//! La señal de Firestore contra un servidor local.

use std::sync::{Arc, Mutex};

use application::SenalDeCambios;
use aws_lc_rs::encoding::{AsDer, Pkcs8V1Der};
use aws_lc_rs::rsa::{KeyPair, KeySize};
use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use infrastructure::senal::SenalFirestore;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use uuid::Uuid;

type Pedidos = Arc<Mutex<Vec<String>>>;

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
async fn servidor(estado: &'static str) -> (String, Pedidos) {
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
fn cuenta(url: &str) -> String {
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

#[tokio::test]
async fn pide_un_solo_pase_y_sube_la_version_del_documento() {
    let (url, pedidos) = servidor("200 OK").await;
    let senal = SenalFirestore::en(url.clone(), &cuenta(&url)).unwrap();

    senal.avisar(Uuid::from_u128(7)).await;
    senal.avisar(Uuid::from_u128(7)).await;

    let pedidos = pedidos.lock().unwrap();
    assert_eq!(pedidos.len(), 3, "un token y dos avisos");
    assert!(
        pedidos[0].contains("grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Ajwt-bearer")
    );
    let firmado = pedidos[0].split("assertion=").nth(1).unwrap();
    let reclamos = URL_SAFE_NO_PAD
        .decode(firmado.split('.').nth(1).unwrap())
        .unwrap();
    let reclamos: Value = serde_json::from_slice(&reclamos).unwrap();
    assert_eq!(
        reclamos["scope"],
        "https://www.googleapis.com/auth/datastore"
    );
    assert_eq!(reclamos["aud"], format!("{url}/token"));

    let aviso = &pedidos[1];
    assert!(
        aviso.starts_with("POST /v1/projects/mi-proyecto/databases/(default)/documents:commit ")
    );
    assert!(aviso.contains("Bearer pase"));
    let cuerpo: Value = serde_json::from_str(aviso.split("\r\n\r\n").nth(1).unwrap()).unwrap();
    let transformacion = &cuerpo["writes"][0]["transform"];
    assert_eq!(
        transformacion["document"],
        "projects/mi-proyecto/databases/(default)/documents/senales/00000000-0000-0000-0000-000000000007"
    );
    assert_eq!(transformacion["fieldTransforms"][0]["fieldPath"], "version");
}

#[tokio::test]
async fn si_falla_no_rompe_nada() {
    let (url, _) = servidor("500 Error").await;
    let senal = SenalFirestore::en(url.clone(), &cuenta(&url)).unwrap();
    senal.avisar(Uuid::from_u128(7)).await;

    let apagado = "http://127.0.0.1:1";
    let senal = SenalFirestore::en(apagado.into(), &cuenta(apagado)).unwrap();
    senal.avisar(Uuid::from_u128(7)).await;
}

#[test]
fn una_cuenta_mal_formada_se_rechaza_al_arrancar() {
    assert!(SenalFirestore::new("no es json").is_err());
    assert!(SenalFirestore::new("{}").is_err());
}
