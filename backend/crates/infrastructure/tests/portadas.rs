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
                let cuerpo =
                    format!(r#"{{"thumbnail_url":"{base}{miniatura}","embed_product_id":"123"}}"#);
                ("200 OK", String::new(), cuerpo.into_bytes())
            } else if ruta.starts_with("/drive?id=1AbCdEfGhIjKlMn&") {
                let salto = format!("location: {base}{miniatura}\r\n");
                ("302 Found", salto, vec![])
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

const DE_DRIVE: &str = "https://drive.google.com/file/d/1AbCdEfGhIjKlMn/view";

fn obtenedor(base: &str) -> PortadasPorOembed {
    // Aquí «permitida» es el propio servidor de prueba, salvo la ruta `ajena`.
    let permitida =
        |_: RedVideo, url: &str| url.starts_with("http://127.0.0.1") && !url.ends_with("/ajena");
    let oembed = format!("{base}/oembed");
    PortadasPorOembed::en(oembed.clone(), oembed, format!("{base}/drive"), permitida).unwrap()
}

async fn portada(base: &str, red: RedVideo) -> Option<Vec<u8>> {
    let enlace = match red {
        RedVideo::Drive => DE_DRIVE,
        _ => "https://youtu.be/a",
    };
    obtenedor(base).portada(red, enlace).await
}

#[tokio::test]
async fn trae_la_miniatura() {
    let base = servidor("/img/bien").await;
    for red in [RedVideo::YouTube, RedVideo::TikTok] {
        assert_eq!(portada(&base, red).await.as_deref(), Some(IMAGEN));
    }
    assert_eq!(portada(&base, RedVideo::Instagram).await, None);
}

#[tokio::test]
async fn no_trae_lo_que_no_debe() {
    for miniatura in ["/img/ajena", "/img/salta", "/img/enorme", "/img/no"] {
        let base = servidor(miniatura).await;
        let traida = portada(&base, RedVideo::YouTube).await;
        assert_eq!(traida, None, "{miniatura}");
    }
    // Tampoco sigue al oEmbed si lo manda a otra parte.
    let base = servidor("/img/bien").await;
    for oembed in [format!("{base}/salta"), "http://127.0.0.1:1/oembed".into()] {
        let sin = PortadasPorOembed::en(oembed.clone(), oembed, String::new(), |_, _| true)
            .unwrap()
            .portada(RedVideo::YouTube, "https://youtu.be/a")
            .await;
        assert_eq!(sin, None);
    }
}

#[tokio::test]
async fn trae_la_de_drive_con_un_solo_salto() {
    let base = servidor("/img/bien").await;
    assert_eq!(
        portada(&base, RedVideo::Drive).await.as_deref(),
        Some(IMAGEN)
    );
    for miniatura in ["/img/ajena", "/img/salta", "/img/enorme", "/img/no"] {
        let base = servidor(miniatura).await;
        assert_eq!(portada(&base, RedVideo::Drive).await, None, "{miniatura}");
    }
}

#[tokio::test]
async fn completa_el_enlace_de_tiktok() {
    let base = servidor("/img/bien").await;
    let corto = "https://vm.tiktok.com/abc/";
    assert_eq!(
        obtenedor(&base)
            .enlace_completo(RedVideo::TikTok, corto)
            .await
            .as_deref(),
        Some("https://www.tiktok.com/@/video/123")
    );
    assert_eq!(
        obtenedor(&base)
            .enlace_completo(RedVideo::YouTube, corto)
            .await,
        None
    );
}
