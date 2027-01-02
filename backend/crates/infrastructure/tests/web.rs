//! La consulta de la página de un enlace, contra un servidor local.

use application::Reproductor;
use infrastructure::web::ConsultaWeb;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const IMAGEN: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 1, 2, 3];

async fn servidor() -> String {
    let escucha = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", escucha.local_addr().unwrap());
    tokio::spawn(async move {
        loop {
            let (mut conexion, _) = escucha.accept().await.unwrap();
            let mut leido = [0; 4096];
            let n = conexion.read(&mut leido).await.unwrap_or(0);
            let pedido = String::from_utf8_lossy(&leido[..n]).into_owned();
            let ruta = pedido.split_whitespace().nth(1).unwrap_or_default();
            let html = |cabeza: &str| {
                let relleno = " ".repeat(600 * 1024);
                format!("<head>{cabeza}</head>{relleno}").into_bytes()
            };
            let (estado, extra, cuerpo) = match ruta {
                "/foto" => ("200 OK", "content-type: image/jpeg\r\n", IMAGEN.to_vec()),
                "/pagina" => (
                    "200 OK",
                    "content-type: text/html\r\n",
                    html(
                        r#"<meta property="og:image" content="/foto">
                           <meta name="twitter:player" content="/embed">"#,
                    ),
                ),
                "/video" => (
                    "200 OK",
                    "content-type: text/html; charset=utf-8\r\n",
                    html(r#"<meta property="og:video" content="/v.mp4">"#),
                ),
                "/salta" => ("302 Found", "location: /pagina\r\n", vec![]),
                "/vueltas" => ("302 Found", "location: /vueltas\r\n", vec![]),
                _ => ("404 Not Found", "", vec![]),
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

/// El servidor de prueba es lo único permitido.
fn de_prueba() -> ConsultaWeb {
    ConsultaWeb::en(|u| u.host_str() == Some("127.0.0.1"), |_| true).unwrap()
}

#[tokio::test]
async fn trae_la_portada_y_el_reproductor() {
    let base = servidor().await;
    let foto = de_prueba().consultar(&format!("{base}/foto")).await;
    assert_eq!(foto.portada.as_deref(), Some(IMAGEN));
    assert_eq!(foto.reproductor, None);

    for ruta in ["/pagina", "/salta"] {
        let pagina = de_prueba().consultar(&format!("{base}{ruta}")).await;
        assert_eq!(pagina.portada.as_deref(), Some(IMAGEN), "{ruta}");
        let marco = Reproductor::Marco(format!("{base}/embed"));
        assert_eq!(pagina.reproductor, Some(marco), "{ruta}");
    }

    let video = de_prueba().consultar(&format!("{base}/video")).await;
    let archivo = Reproductor::Archivo(format!("{base}/v.mp4"));
    assert_eq!(video.reproductor, Some(archivo));
}

#[tokio::test]
async fn no_insiste_ni_inventa() {
    let base = servidor().await;
    for ruta in ["/vueltas", "/no"] {
        let nada = de_prueba().consultar(&format!("{base}{ruta}")).await;
        assert!(
            nada.portada.is_none() && nada.reproductor.is_none(),
            "{ruta}"
        );
    }
}

#[tokio::test]
async fn un_archivo_de_video_no_se_consulta() {
    let enlace = "https://no-existe.invalid/a.mp4";
    let hallado = de_prueba().consultar(enlace).await;
    assert_eq!(
        hallado.reproductor,
        Some(Reproductor::Archivo(enlace.into()))
    );
    assert!(hallado.portada.is_none());
}

#[tokio::test]
async fn no_entra_a_la_red_interna() {
    let base = servidor().await;
    let puerto = base.rsplit(':').next().unwrap();
    // `localhost` se resuelve a esta misma máquina: el resolvedor la descarta.
    let publicas = ConsultaWeb::en(|_| true, domain::direccion_publica).unwrap();
    let nada = publicas
        .consultar(&format!("http://localhost:{puerto}/pagina"))
        .await;
    assert!(nada.portada.is_none() && nada.reproductor.is_none());
    // Con las reglas de producción no pasa ni una dirección IP.
    let real = ConsultaWeb::new().unwrap();
    let nada = real.consultar(&format!("{base}/pagina")).await;
    assert!(nada.portada.is_none() && nada.reproductor.is_none());
}
