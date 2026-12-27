//! Las fotos en R2 contra un servidor de mentira.

use application::AlmacenDeImagenes;
use domain::TipoImagen;
use infrastructure::r2::{R2, autorizacion};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::oneshot;

/// Responde una sola petición y entrega lo que le llegó.
async fn servidor(
    estado: &'static str,
    cuerpo: &'static [u8],
) -> (String, oneshot::Receiver<String>) {
    let escucha = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", escucha.local_addr().unwrap());
    let (enviar, recibida) = oneshot::channel();
    tokio::spawn(async move {
        let (mut conexion, _) = escucha.accept().await.unwrap();
        let mut leido = Vec::new();
        let mut trozo = [0; 4096];
        loop {
            let n = conexion.read(&mut trozo).await.unwrap();
            leido.extend_from_slice(&trozo[..n]);
            let texto = String::from_utf8_lossy(&leido);
            let completa = texto.split_once("\r\n\r\n").is_some_and(|(cabeza, resto)| {
                let largo = cabeza
                    .to_ascii_lowercase()
                    .lines()
                    .find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok())
                    .unwrap_or(0_usize);
                resto.len() >= largo
            });
            if completa || n == 0 {
                break;
            }
        }
        let cabeza = format!(
            "HTTP/1.1 {estado}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
            cuerpo.len()
        );
        let _ = conexion.write_all(cabeza.as_bytes()).await;
        let _ = conexion.write_all(cuerpo).await;
        let _ = enviar.send(String::from_utf8_lossy(&leido).into_owned());
    });
    (url, recibida)
}

fn r2(url: &str) -> R2 {
    R2::en(url, "fotos", "CLAVE".into(), "secreto".into()).unwrap()
}

/// El ejemplo «GET object» de la documentación de AWS Signature V4.
#[test]
fn firma_como_el_ejemplo_de_aws() {
    const VACIO: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    let firma = autorizacion(
        "AKIAIOSFODNN7EXAMPLE",                     // gitleaks:allow
        "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY", // gitleaks:allow
        "us-east-1",
        "GET",
        "/test.txt",
        &[
            ("host", "examplebucket.s3.amazonaws.com"),
            ("range", "bytes=0-9"),
            ("x-amz-content-sha256", VACIO),
            ("x-amz-date", "20130524T000000Z"),
        ],
        VACIO,
        "20130524T000000Z",
    );
    assert!(
        firma.ends_with(
            "Signature=f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41"
        ),
        "{firma}"
    );
}

#[tokio::test]
async fn guarda_con_nombre_propio_y_firma() {
    let (url, recibida) = servidor("200 OK", b"").await;
    let nombre = r2(&url).guardar(TipoImagen::Png, b"datos").await.unwrap();
    assert!(nombre.ends_with(".png"));
    let peticion = recibida.await.unwrap().to_ascii_lowercase();
    assert!(peticion.starts_with(&format!("put /fotos/{nombre} ")));
    assert!(peticion.contains("authorization: aws4-hmac-sha256 credential=clave/"));
    assert!(peticion.contains("x-amz-date: "));
    assert!(peticion.ends_with("datos"));
}

#[tokio::test]
async fn lee_lo_que_hay_y_nada_si_no_esta() {
    let nombre = "00000000-0000-0000-0000-000000000000.png";
    let (url, _r) = servidor("200 OK", b"foto").await;
    assert_eq!(
        r2(&url).leer(nombre).await.unwrap(),
        Some((TipoImagen::Png, b"foto".to_vec()))
    );
    let (url, _r) = servidor("404 Not Found", b"").await;
    assert_eq!(r2(&url).leer(nombre).await.unwrap(), None);
}

#[tokio::test]
async fn borra() {
    let nombre = "00000000-0000-0000-0000-000000000000.png";
    let (url, recibida) = servidor("204 No Content", b"").await;
    r2(&url).borrar(nombre).await.unwrap();
    assert!(
        recibida
            .await
            .unwrap()
            .starts_with(&format!("DELETE /fotos/{nombre} "))
    );
}

/// Nadie escucha: un nombre ajeno no llega a la red y una falla no suelta la dirección.
#[tokio::test]
async fn no_pide_nombres_ajenos_ni_cuenta_de_mas() {
    let almacen = r2("http://127.0.0.1:1");
    for nombre in ["../borrados/x", "borrados/a/b", "foto.png", ""] {
        assert_eq!(almacen.leer(nombre).await.unwrap(), None, "{nombre}");
        almacen.borrar(nombre).await.unwrap();
    }
    let error = almacen.guardar(TipoImagen::Png, b"x").await.unwrap_err();
    assert!(!error.0.contains("127.0.0.1"), "{}", error.0);
}
