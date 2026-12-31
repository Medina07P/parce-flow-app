//! El envío por Firebase Cloud Messaging contra un servidor local.

mod comun;

use application::{Aviso, Entrega, EnviadorDeAvisos};
use comun::{cuenta, servidor};
use infrastructure::fcm::Fcm;
use serde_json::{Value, json};
use uuid::Uuid;

fn aviso() -> Aviso {
    Aviso {
        titulo: "Tu cita".into(),
        cuerpo: "Mañana".into(),
        cita: Uuid::from_u128(9),
        ruta: None,
    }
}

#[tokio::test]
async fn manda_un_mensaje_de_datos_al_dispositivo() {
    let (url, pedidos) = servidor("200 OK").await;
    let fcm = Fcm::en(url.clone(), &cuenta(&url)).unwrap();

    assert_eq!(
        fcm.enviar("celular", &aviso()).await.unwrap(),
        Entrega::Entregada
    );

    let pedidos = pedidos.lock().unwrap();
    let pedido = &pedidos[1];
    assert!(pedido.starts_with("POST /v1/projects/mi-proyecto/messages:send "));
    assert!(pedido.contains("Bearer pase"));
    let cuerpo: Value = serde_json::from_str(pedido.split("\r\n\r\n").nth(1).unwrap()).unwrap();
    assert_eq!(
        cuerpo,
        json!({"message": {
            "token": "celular",
            "data": {
                "titulo": "Tu cita",
                "cuerpo": "Mañana",
                "cita": "00000000-0000-0000-0000-000000000009",
            },
            "webpush": {"headers": {"Urgency": "high", "TTL": "3600"}},
        }})
    );
}

#[tokio::test]
async fn distingue_el_dispositivo_que_ya_no_existe_de_un_fallo() {
    // El pase se pide al mismo servidor: se toma de uno sano y el envío va al otro.
    let (sano, _) = servidor("200 OK").await;
    for (estado, esperado) in [
        ("404 Not Found", Some(Entrega::Desaparecida)),
        ("500 Error", None),
    ] {
        let (roto, _) = servidor(estado).await;
        let fcm = Fcm::en(roto, &cuenta(&sano)).unwrap();
        let resultado = fcm.enviar("celular-secreto", &aviso()).await;
        match esperado {
            Some(entrega) => assert_eq!(resultado.unwrap(), entrega),
            None => {
                let texto = resultado.unwrap_err().to_string();
                assert!(!texto.contains("celular-secreto") && !texto.contains("127.0.0.1"));
            }
        }
    }
}

#[tokio::test]
async fn el_del_equipo_lleva_la_ruta_que_abre() {
    let (url, pedidos) = servidor("200 OK").await;
    let fcm = Fcm::en(url.clone(), &cuenta(&url)).unwrap();
    let con_ruta = Aviso {
        ruta: Some("/b/el-corte/panel".into()),
        ..aviso()
    };

    fcm.enviar("celular", &con_ruta).await.unwrap();

    let pedidos = pedidos.lock().unwrap();
    let cuerpo: Value = serde_json::from_str(pedidos[1].split("\r\n\r\n").nth(1).unwrap()).unwrap();
    assert_eq!(cuerpo["message"]["data"]["ruta"], "/b/el-corte/panel");
}
