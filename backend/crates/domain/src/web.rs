//! Enlaces de cualquier sitio (spec 34).

use std::net::{IpAddr, Ipv4Addr};

use crate::leer_video;
use crate::perfil::dominio_https;

pub const MAX_ENLACE_WEB: usize = 500;

/// Los sitios con reglas propias: de ellos se sigue pidiendo una pieza.
const CONOCIDOS: [&str; 6] = [
    "youtube.com",
    "youtu.be",
    "tiktok.com",
    "instagram.com",
    "facebook.com",
    "fb.watch",
];
const PROPIOS: [&str; 1] = ["parceflow.com"];

pub(crate) fn es_de(dominio: &str, raiz: &str) -> bool {
    dominio == raiz || dominio.strip_suffix(raiz).is_some_and(|a| a.ends_with('.'))
}

/// Un enlace `https` a un sitio con nombre, que no sea de los conocidos ni nuestro.
pub fn leer_web(texto: &str) -> Option<String> {
    let texto = texto.trim();
    if texto.len() > MAX_ENLACE_WEB || leer_video(texto).is_some() {
        return None;
    }
    let dominio = dominio_https(texto)?;
    // Sin usuario ni puerto, y con un final de letras: así no pasa una dirección IP.
    let (nombre, fin) = dominio.rsplit_once('.')?;
    let con_nombre = !dominio.contains(['@', ':', '%', '[', ']'])
        && !nombre.is_empty()
        && fin.len() >= 2
        && fin.bytes().all(|b| b.is_ascii_alphabetic() || b == b'-');
    let vetado = CONOCIDOS
        .iter()
        .chain(&PROPIOS)
        .chain(&["drive.google.com", "localhost"])
        .any(|r| es_de(&dominio, r));
    (con_nombre && !vetado).then(|| texto.to_owned())
}

pub fn es_archivo_de_video(enlace: &str) -> bool {
    let ruta = enlace.split(['?', '#']).next().unwrap_or_default();
    let ruta = ruta.to_ascii_lowercase();
    ruta.ends_with(".mp4") || ruta.ends_with(".webm")
}

fn publica_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_multicast()
        || a == 0
        || a >= 240
        || (a == 100 && (64..128).contains(&b))
        || (a == 192 && b == 0 && c == 0)
        || (a == 198 && (b == 18 || b == 19)))
}

/// Si es de internet y no de la red interna ni del servidor de metadatos.
pub fn direccion_publica(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => publica_v4(ip),
        IpAddr::V6(ip) => {
            if let Some(v4) = ip.to_ipv4_mapped() {
                return publica_v4(v4);
            }
            let s = ip.segments();
            // Solo el espacio global (2000::/3), menos documentación y los túneles a IPv4.
            (s[0] & 0xe000) == 0x2000
                && !(s[0] == 0x2001 && (s[1] == 0x0db8 || s[1] == 0))
                && s[0] != 0x2002
        }
    }
}

/// Lo que una página dice de sí misma en sus etiquetas `meta`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Anuncio {
    pub imagen: Option<String>,
    /// Un archivo de video.
    pub archivo: Option<String>,
    /// Un reproductor para incrustar.
    pub marco: Option<String>,
}

fn atributo(etiqueta: &str, nombre: &str) -> Option<String> {
    let bajo = etiqueta.to_ascii_lowercase();
    let mut desde = 0;
    while let Some(i) = bajo[desde..].find(nombre) {
        let i = desde + i;
        desde = i + nombre.len();
        if !bajo[..i].ends_with(char::is_whitespace) {
            continue;
        }
        let resto = etiqueta[desde..].trim_start();
        let Some(resto) = resto.strip_prefix('=').map(str::trim_start) else {
            continue;
        };
        let comilla = resto.chars().next().filter(|c| *c == '"' || *c == '\'')?;
        let valor = resto[1..].split(comilla).next()?;
        return Some(valor.replace("&amp;", "&").trim().to_owned());
    }
    None
}

pub fn leer_anuncio(html: &str) -> Anuncio {
    let mut a = Anuncio::default();
    let (mut video, mut tipo) = (None, String::new());
    for trozo in html
        .split('<')
        .filter(|t| t.get(..5).is_some_and(|i| i.eq_ignore_ascii_case("meta ")))
    {
        let etiqueta = trozo.split('>').next().unwrap_or_default();
        let clave = atributo(etiqueta, "property").or_else(|| atributo(etiqueta, "name"));
        let (Some(clave), Some(valor)) = (clave, atributo(etiqueta, "content")) else {
            continue;
        };
        match clave.to_ascii_lowercase().as_str() {
            "og:image" | "og:image:secure_url" | "twitter:image" => {
                a.imagen = a.imagen.or(Some(valor))
            }
            "og:video" | "og:video:url" | "og:video:secure_url" => video = video.or(Some(valor)),
            "og:video:type" => tipo = valor.to_ascii_lowercase(),
            "twitter:player" => a.marco = Some(valor),
            _ => {}
        }
    }
    if let Some(video) = video {
        if matches!(tipo.as_str(), "video/mp4" | "video/webm") || es_archivo_de_video(&video) {
            a.archivo = Some(video);
        } else if tipo == "text/html" {
            a.marco = a.marco.or(Some(video));
        }
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acepta_paginas_de_otros_sitios() {
        for url in [
            "https://www.pexels.com/video/corte-123/",
            "https://videos.mi-servidor.com.co/a.mp4?x=1",
        ] {
            assert_eq!(leer_web(url).as_deref(), Some(url), "{url}");
        }
        for url in [
            "http://pexels.com/a",
            "https://127.0.0.1/a",
            "https://[::1]/a",
            "https://2130706433/a",
            "https://localhost/a",
            "https://equipo/a",
            "https://a.com:8080/a",
            "https://a.com@malo.co/a",
            "https://parceflow.com/a",
            "https://pruebas.parceflow.com/a",
            "https://instagram.com/juan",
            "https://drive.google.com/drive/folders/abc",
        ] {
            assert_eq!(leer_web(url), None, "{url}");
        }
        assert!(es_archivo_de_video("https://a.co/v.MP4?t=1"));
        assert!(!es_archivo_de_video("https://a.co/v.mp4.html"));
    }

    #[test]
    fn solo_las_direcciones_de_internet() {
        for ip in ["8.8.8.8", "2606:4700::1111"] {
            assert!(direccion_publica(ip.parse().unwrap()), "{ip}");
        }
        for ip in [
            "127.0.0.1",
            "10.0.0.1",
            "192.168.1.1",
            "172.16.0.1",
            "169.254.169.254",
            "0.0.0.0",
            "100.64.0.1",
            "224.0.0.1",
            "::1",
            "fe80::1",
            "fc00::1",
            "::ffff:10.0.0.1",
            "2002:a00:1::",
            "64:ff9b::a00:1",
        ] {
            assert!(!direccion_publica(ip.parse().unwrap()), "{ip}");
        }
    }

    #[test]
    fn lee_lo_que_anuncia_la_pagina() {
        let html = r#"<head><META content="https://a.co/i.jpg?x=1&amp;y=2" property="og:image">
            <meta property='og:video' content='https://a.co/v'>
            <meta property="og:video:type" content="video/mp4">
            <meta name="twitter:player" content="https://a.co/embed/1"></head>"#;
        assert_eq!(
            leer_anuncio(html),
            Anuncio {
                imagen: Some("https://a.co/i.jpg?x=1&y=2".into()),
                archivo: Some("https://a.co/v".into()),
                marco: Some("https://a.co/embed/1".into()),
            }
        );
        assert_eq!(
            leer_anuncio("<meta property=og:image>ñ<metaño"),
            Anuncio::default()
        );
    }
}
