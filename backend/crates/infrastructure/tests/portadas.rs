//! La portada de un video, contra un servidor local en lugar de cada red.

use application::ObtenedorDePortadas;
use domain::{MAX_PORTADA, RedVideo};
use infrastructure::portadas::PortadasPorOembed;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const IMAGEN: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 1, 2, 3];

/// `/oembed` anuncia la miniatura `/img{ruta}`; cada ruta responde a su manera.
async fn servidor(miniatura: &'static str) -> String {
    let escucha = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", escucha.local_addr().unwrap());
    let base = url.clone();
    tokio::spawn(async move {
        loop {
            let (mut conexion, _) = escucha.accept().await.unwrap();
            let mut leido = [0; 4096];
            let n = conexion.read(&mut leido).await.unwrap_or(0);
            let pedido = String::from_utf8_lossy(&leido[..n]).into_owned();
            let ruta = pedido.split_whitespace().nth(1).unwrap_or_default();
            let (estado, extra, cuerpo) = if ruta.starts_with("/oembed?") {
                let cuerpo = format!(r#"{{"thumbnail_url":"{base}{miniatura}"}}"#);
                ("200 OK", String::new(), cuerpo.into_bytes())
            } else {
                match ruta {
                    "/img/bien" => ("200 OK", String::new(), IMAGEN.to_vec()),
                    "/img/salta" => (
                        "302 Found",
                        format!("location: {base}/img/bien\r\n"),
                        vec![],
                    ),
                    "/img/enorme" => ("200 OK", String::new(), vec![0; MAX_PORTADA + 1]),
                    "/salta" => (
                        "302 Found",
                        format!("location: {base}/oembed?url=x\r\n"),
                        vec![],
                    ),
                    _ => ("404 Not Found", String::new(), vec![]),
                }
            };
            let cabeza = format!(
                "HTTP/1.1 {estado}\r\n{extra}content-length: {}\r\nconnection: close\r\n\r\n",
                cuerpo.len()
            );
            let _ = conexion.write_all(cabeza.as_bytes()).await;
            let _ = conexion.write_all(&cuerpo).await;
        }
    });
    url
}

async fn portada(oembed: &str, red: RedVideo) -> Option<Vec<u8>> {
    // Aquí «permitida» es el propio servidor de prueba, salvo la ruta `ajena`.
    let permitida =
        |_: RedVideo, url: &str| url.starts_with("http://127.0.0.1") && !url.ends_with("/ajena");
    PortadasPorOembed::en(oembed.into(), oembed.into(), permitida)
        .unwrap()
        .portada(red, "https://youtu.be/a")
        .await
}

#[tokio::test]
async fn trae_la_miniatura() {
    let base = servidor("/img/bien").await;
    let oembed = format!("{base}/oembed");
    for red in [RedVideo::YouTube, RedVideo::TikTok] {
        assert_eq!(portada(&oembed, red).await.as_deref(), Some(IMAGEN));
    }
    assert_eq!(portada(&oembed, RedVideo::Instagram).await, None);
}

#[tokio::test]
async fn no_trae_lo_que_no_debe() {
    for miniatura in ["/img/ajena", "/img/salta", "/img/enorme", "/img/no"] {
        let base = servidor(miniatura).await;
        let traida = portada(&format!("{base}/oembed"), RedVideo::YouTube).await;
        assert_eq!(traida, None, "{miniatura}");
    }
    // Tampoco sigue al oEmbed si lo manda a otra parte.
    let base = servidor("/img/bien").await;
    assert_eq!(
        portada(&format!("{base}/salta"), RedVideo::YouTube).await,
        None
    );
    assert_eq!(
        portada("http://127.0.0.1:1/oembed", RedVideo::YouTube).await,
        None
    );
}
