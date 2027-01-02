//! A dónde lleva un enlace corto, contra un servidor local en lugar de cada red.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use domain::RedVideo;
use infrastructure::enlaces::Seguidor;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const REEL: &str = "https://www.instagram.com/reel/Ab_1/?avpt=x";

/// Cada ruta salta a otra parte; cuenta cuántas veces le preguntan.
async fn servidor() -> (String, Arc<AtomicUsize>) {
    let escucha = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", escucha.local_addr().unwrap());
    let pedidos = Arc::new(AtomicUsize::new(0));
    let cuenta = pedidos.clone();
    tokio::spawn(async move {
        loop {
            let (mut conexion, _) = escucha.accept().await.unwrap();
            cuenta.fetch_add(1, Ordering::SeqCst);
            let mut leido = [0; 4096];
            let n = conexion.read(&mut leido).await.unwrap_or(0);
            let pedido = String::from_utf8_lossy(&leido[..n]).into_owned();
            let destino = match pedido.split_whitespace().nth(1).unwrap_or_default() {
                "/reel" => REEL,
                "/relativo" => "/reel",
                "/vueltas" => "/vueltas",
                "/ajeno" => "https://malo.co/reel/Ab_1/",
                "/interno" => "http://169.254.169.254/",
                "/perfil" => "https://www.instagram.com/juan/",
                _ => "",
            };
            let cabeza = if destino.is_empty() {
                "HTTP/1.1 200 OK\r\n".to_owned()
            } else {
                format!("HTTP/1.1 302 Found\r\nlocation: {destino}\r\n")
            };
            let respuesta = format!("{cabeza}content-length: 0\r\nconnection: close\r\n\r\n");
            let _ = conexion.write_all(respuesta.as_bytes()).await;
        }
    });
    (url, pedidos)
}

fn seguidor() -> Seguidor {
    // Aquí la red es el propio servidor de prueba.
    Seguidor::en(|_, url| url.starts_with("http://127.0.0.1")).unwrap()
}

#[tokio::test]
async fn sigue_el_enlace_corto_hasta_la_pieza() {
    let (base, _) = servidor().await;
    for ruta in ["/reel", "/relativo"] {
        assert_eq!(
            seguidor()
                .seguir(RedVideo::Instagram, &format!("{base}{ruta}"))
                .await
                .as_deref(),
            Some("https://www.instagram.com/reel/Ab_1/"),
            "{ruta}"
        );
    }
}

#[tokio::test]
async fn no_sigue_a_donde_no_debe() {
    let (base, pedidos) = servidor().await;
    for ruta in ["/ajeno", "/interno", "/perfil", "/nada"] {
        pedidos.store(0, Ordering::SeqCst);
        assert_eq!(
            seguidor()
                .seguir(RedVideo::Instagram, &format!("{base}{ruta}"))
                .await,
            None,
            "{ruta}"
        );
        assert_eq!(pedidos.load(Ordering::SeqCst), 1, "{ruta}");
    }
    // Una pieza de otra red tampoco vale.
    let cruzado = seguidor()
        .seguir(RedVideo::Facebook, &format!("{base}/reel"))
        .await;
    assert_eq!(cruzado, None);
}

#[tokio::test]
async fn deja_de_dar_vueltas() {
    let (base, pedidos) = servidor().await;
    let sin_fin = seguidor()
        .seguir(RedVideo::Instagram, &format!("{base}/vueltas"))
        .await;
    assert_eq!(sin_fin, None);
    assert_eq!(pedidos.load(Ordering::SeqCst), 3);
}

#[tokio::test]
async fn de_verdad_solo_pregunta_a_la_red() {
    let (base, pedidos) = servidor().await;
    let real = Seguidor::new().unwrap();
    assert_eq!(
        real.seguir(RedVideo::Instagram, &format!("{base}/reel"))
            .await,
        None
    );
    assert_eq!(pedidos.load(Ordering::SeqCst), 0);
}
