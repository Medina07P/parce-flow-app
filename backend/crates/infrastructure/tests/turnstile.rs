//! La verificación de Turnstile contra un servidor local.

use application::VerificadorHumano;
use infrastructure::turnstile::Turnstile;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// Responde una sola petición con ese estado y cuerpo.
async fn servidor(estado: &'static str, cuerpo: &'static str) -> String {
    let escucha = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", escucha.local_addr().unwrap());
    tokio::spawn(async move {
        let (mut conexion, _) = escucha.accept().await.unwrap();
        let mut leido = [0; 4096];
        let _ = conexion.read(&mut leido).await;
        let respuesta = format!(
            "HTTP/1.1 {estado}\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\
             connection: close\r\n\r\n{cuerpo}",
            cuerpo.len()
        );
        let _ = conexion.write_all(respuesta.as_bytes()).await;
    });
    url
}

async fn verifica(url: String) -> bool {
    Turnstile::en(url, "secreto".into())
        .verificar("comprobante", "1.2.3.4")
        .await
}

#[tokio::test]
async fn solo_un_exito_claro_aprueba() {
    assert!(verifica(servidor("200 OK", r#"{"success":true}"#).await).await);
    assert!(!verifica(servidor("200 OK", r#"{"success":false}"#).await).await);
    assert!(!verifica(servidor("200 OK", "no es json").await).await);
    assert!(!verifica(servidor("500 Error", r#"{"success":true}"#).await).await);
}

#[tokio::test]
async fn si_no_responde_no_aprueba() {
    assert!(!verifica("http://127.0.0.1:1".into()).await);
}
