//! La señal de Firestore contra un servidor local.

mod comun;

use application::SenalDeCambios;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use comun::{cuenta, servidor};
use infrastructure::senal::SenalFirestore;
use serde_json::Value;
use uuid::Uuid;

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
