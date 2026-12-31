//! La programación en Cloud Tasks y la comprobación de quién llama a la ruta interna.

mod comun;

use std::time::{SystemTime, UNIX_EPOCH};

use application::{ProgramadorDeRecordatorios, Tarea};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use comun::{Fijas, cuenta, firmar, par, servidor};
use infrastructure::tareas::{CloudTasks, VerificadorDeTareas};
use serde_json::{Value, json};
use uuid::Uuid;

const COLA: &str = "projects/mi-proyecto/locations/us-east4/queues/recordatorios";
const DESTINO: &str = "https://parceflow.com/v1/interno/recordatorios";
const CORREO: &str = "api@mi-proyecto.iam.gserviceaccount.com";

fn tarea() -> Tarea {
    Tarea {
        barberia: Uuid::from_u128(1),
        cita: Uuid::from_u128(2),
        inicio: 1_800_000_000,
        revisar: false,
    }
}

#[tokio::test]
async fn crea_la_tarea_con_la_hora_y_la_identidad() {
    let (url, pedidos) = servidor("200 OK").await;
    let tareas = CloudTasks::en(url.clone(), &cuenta(&url), COLA.into(), DESTINO.into()).unwrap();

    tareas.programar(&tarea(), 1_799_989_200).await.unwrap();

    let pedidos = pedidos.lock().unwrap();
    let pedido = &pedidos[1];
    assert!(pedido.starts_with(&format!("POST /v2/{COLA}/tasks ")));
    let cuerpo: Value = serde_json::from_str(pedido.split("\r\n\r\n").nth(1).unwrap()).unwrap();
    let tarea = &cuerpo["task"];
    assert_eq!(tarea["scheduleTime"], "2027-01-15T05:00:00Z");
    let http = &tarea["httpRequest"];
    assert_eq!(http["url"], DESTINO);
    assert_eq!(http["httpMethod"], "POST");
    assert_eq!(
        http["oidcToken"],
        json!({"serviceAccountEmail": CORREO, "audience": DESTINO})
    );
    let dentro = STANDARD.decode(http["body"].as_str().unwrap()).unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&dentro).unwrap(),
        json!({
            "barberia": "00000000-0000-0000-0000-000000000001",
            "cita": "00000000-0000-0000-0000-000000000002",
            "inicio": 1_800_000_000,
            "revisar": false,
        })
    );
}

#[tokio::test]
async fn si_google_falla_lo_dice_sin_la_direccion() {
    let (sano, _) = servidor("200 OK").await;
    let (roto, _) = servidor("500 Error").await;
    let tareas = CloudTasks::en(roto, &cuenta(&sano), COLA.into(), DESTINO.into()).unwrap();
    let error = tareas.programar(&tarea(), 1).await.unwrap_err().to_string();
    assert!(!error.contains("127.0.0.1"), "{error}");
}

fn reclamos() -> Value {
    let ahora = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    json!({
        "email": CORREO, "email_verified": true, "sub": "1",
        "aud": DESTINO, "iss": "https://accounts.google.com",
        "exp": ahora + 600, "iat": ahora,
    })
}

#[tokio::test]
async fn solo_entra_la_cuenta_de_las_tareas() {
    let (clave, claves) = par();
    let verificador =
        VerificadorDeTareas::new(DESTINO.into(), CORREO.into(), Box::new(Fijas(claves)));

    assert!(verificador.verificar(&firmar(&clave, &reclamos())).await);
    assert!(!verificador.verificar("basura").await);
    for (campo, valor) in [
        ("aud", json!("https://otro.com")),
        ("iss", json!("https://securetoken.google.com/mi-proyecto")),
        ("email", json!("otra@mi-proyecto.iam.gserviceaccount.com")),
        ("email_verified", json!(false)),
        ("exp", json!(1_000_000)),
    ] {
        let mut malos = reclamos();
        malos[campo] = valor;
        assert!(
            !verificador.verificar(&firmar(&clave, &malos)).await,
            "{campo}"
        );
    }
    let (otra, _) = par();
    assert!(!verificador.verificar(&firmar(&otra, &reclamos())).await);
}
