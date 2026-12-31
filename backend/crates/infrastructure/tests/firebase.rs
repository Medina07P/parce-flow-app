mod comun;

use std::time::{SystemTime, UNIX_EPOCH};

use application::VerificadorIdentidad;
use comun::{Fijas, firmar, par};
use infrastructure::firebase::VerificadorFirebase;
use serde_json::{Value, json};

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
