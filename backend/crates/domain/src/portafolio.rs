//! Publicaciones del portafolio (spec 12a, §3).

use crate::perfil::dominio_https;
use crate::web::{MAX_ENLACE_WEB, es_de};

pub const MAX_PUBLICACIONES: usize = 30;
/// Lo más que puede pesar una portada traída de fuera.
pub const MAX_PORTADA: usize = 1_048_576;
const MAX_TEXTO: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RedVideo {
    YouTube,
    TikTok,
    Instagram,
    Facebook,
    Drive,
}

impl RedVideo {
    const TODAS: [Self; 5] = [
        Self::YouTube,
        Self::TikTok,
        Self::Instagram,
        Self::Facebook,
        Self::Drive,
    ];

    pub fn codigo(self) -> &'static str {
        match self {
            Self::YouTube => "youtube",
            Self::TikTok => "tiktok",
            Self::Instagram => "instagram",
            Self::Facebook => "facebook",
            Self::Drive => "drive",
        }
    }

    pub fn desde_codigo(codigo: &str) -> Option<Self> {
        Self::TODAS.into_iter().find(|r| r.codigo() == codigo)
    }

    /// También valen sus subdominios: `m.`, `vt.`, `es-la.`…
    fn dominios(self) -> &'static [&'static str] {
        match self {
            Self::YouTube => &["youtube.com", "youtu.be"],
            Self::TikTok => &["tiktok.com"],
            Self::Instagram => &["instagram.com"],
            Self::Facebook => &["facebook.com", "fb.watch"],
            Self::Drive => &["drive.google.com"],
        }
    }

    /// Si el enlace es `https` y de esta red, sin usuario ni puerto.
    pub fn es_suyo(self, enlace: &str) -> bool {
        dominio_https(enlace).is_some_and(|d| {
            !d.contains(['@', ':']) && self.dominios().iter().any(|raiz| es_de(&d, raiz))
        })
    }
}

/// Lo que va tras el dominio, separado en partes de la ruta y consulta.
fn partir(red: RedVideo, enlace: &str) -> Option<(String, Vec<&str>, &str)> {
    if !red.es_suyo(enlace) {
        return None;
    }
    let dominio = dominio_https(enlace)?;
    let resto = &enlace["https://".len() + dominio.len()..];
    let resto = resto.split('#').next().unwrap_or_default();
    let (ruta, consulta) = resto.split_once('?').unwrap_or((resto, ""));
    let partes = ruta.split('/').filter(|p| !p.is_empty()).collect();
    Some((dominio, partes, consulta))
}

fn es_codigo(texto: &str, minimo: usize, maximo: usize) -> bool {
    (minimo..=maximo).contains(&texto.len())
        && texto
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn es_numero(texto: &str) -> bool {
    (1..=25).contains(&texto.len()) && texto.bytes().all(|b| b.is_ascii_digit())
}

/// Lo que identifica la pieza; `None` si es un perfil, un canal, una carpeta u otra cosa.
/// En Facebook es la dirección rehecha, porque su reproductor pide una.
fn pieza(red: RedVideo, enlace: &str) -> Option<String> {
    let (dominio, partes, consulta) = partir(red, enlace)?;
    let parametro = |nombre: &str| {
        consulta
            .split('&')
            .filter_map(|p| p.split_once('='))
            .find(|(n, _)| *n == nombre)
            .map(|(_, valor)| valor)
    };
    match red {
        RedVideo::YouTube => match (dominio.as_str(), partes.as_slice()) {
            ("youtu.be", [id]) => Some(*id),
            ("youtu.be", _) => None,
            (_, ["shorts" | "live" | "embed", id]) => Some(*id),
            (_, ["watch"]) => parametro("v"),
            _ => None,
        }
        .filter(|id| es_codigo(id, 1, 64))
        .map(str::to_owned),
        RedVideo::TikTok => match partes.as_slice() {
            [usuario, "video", id] if usuario.starts_with('@') && es_numero(id) => {
                Some((*id).to_owned())
            }
            _ => None,
        },
        RedVideo::Instagram => match partes.as_slice() {
            // «share» no es un usuario: su código no es el de la pieza.
            ["share", ..] => None,
            [tipo, id] | [_, tipo, id] if es_codigo(id, 1, 64) => match *tipo {
                "reel" | "reels" => Some(format!("reel/{id}")),
                "p" | "tv" => Some(format!("{tipo}/{id}")),
                _ => None,
            },
            _ => None,
        },
        RedVideo::Facebook => {
            let es_pagina = |p: &str| {
                p.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            };
            let ruta = match (dominio.as_str(), partes.as_slice()) {
                ("fb.watch", [codigo]) if es_codigo(codigo, 1, 64) => {
                    return Some(format!("https://fb.watch/{codigo}/"));
                }
                ("fb.watch", _) => return None,
                (_, ["reel", id]) if es_numero(id) => format!("reel/{id}"),
                (_, ["watch"] | ["watch", "live"] | ["video.php"]) => {
                    format!("watch/?v={}", parametro("v").filter(|v| es_numero(v))?)
                }
                (_, [pagina, "videos", .., id]) if es_pagina(pagina) && es_numero(id) => {
                    format!("{pagina}/videos/{id}")
                }
                (_, ["share", tipo @ ("v" | "r"), codigo]) if es_codigo(codigo, 1, 64) => {
                    format!("share/{tipo}/{codigo}")
                }
                _ => return None,
            };
            Some(format!("https://www.facebook.com/{ruta}"))
        }
        RedVideo::Drive => match partes.as_slice() {
            ["file", "d", id, ..] | ["file", "u", _, "d", id, ..] => Some(*id),
            ["open" | "uc"] => parametro("id"),
            _ => None,
        }
        .filter(|id| es_codigo(id, 10, 80))
        .map(str::to_owned),
    }
}

/// El enlace de «Compartir» del celular: no trae el identificador y salta a la dirección completa.
pub fn es_corto(red: RedVideo, enlace: &str) -> bool {
    // Desde cinco letras, para no tomar por código lo que es parte de la ruta (`/share/reel`).
    let es_clave = |c: &str| es_codigo(c, 5, 64);
    partir(red, enlace).is_some_and(|(dominio, partes, _)| match red {
        RedVideo::TikTok => match (dominio.as_str(), partes.as_slice()) {
            ("vm.tiktok.com" | "vt.tiktok.com", [c]) => es_codigo(c, 1, 32),
            (_, ["t", c]) => es_codigo(c, 1, 32),
            _ => false,
        },
        RedVideo::Instagram => match partes.as_slice() {
            ["share", c] | ["share", "p" | "reel" | "tv", c] => es_clave(c),
            _ => false,
        },
        RedVideo::Facebook => match (dominio.as_str(), partes.as_slice()) {
            ("fb.watch", [c]) => es_codigo(c, 1, 64),
            (_, ["share", c] | ["share", "p" | "r" | "v", c]) => es_clave(c),
            _ => false,
        },
        RedVideo::YouTube | RedVideo::Drive => false,
    })
}

/// La dirección de la pieza, sin los parámetros de rastreo; `None` si el enlace es corto.
pub fn enlace_directo(red: RedVideo, enlace: &str) -> Option<String> {
    if es_corto(red, enlace) {
        return None;
    }
    let pieza = pieza(red, enlace)?;
    match red {
        RedVideo::TikTok => enlace_de_tiktok(&pieza),
        RedVideo::Instagram => Some(format!("https://www.instagram.com/{pieza}/")),
        RedVideo::Facebook => Some(pieza),
        RedVideo::YouTube | RedVideo::Drive => Some(enlace.to_owned()),
    }
}

pub fn leer_video(texto: &str) -> Option<(RedVideo, String)> {
    let texto = texto.trim();
    if texto.len() > MAX_ENLACE_WEB {
        return None;
    }
    let red = RedVideo::TODAS.into_iter().find(|r| r.es_suyo(texto))?;
    (pieza(red, texto).is_some() || es_corto(red, texto)).then(|| (red, texto.to_owned()))
}

fn codificar(texto: &str) -> String {
    texto
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// La dirección del reproductor; `None` si de lo guardado no sale uno.
pub fn reproductor(red: RedVideo, enlace: &str) -> Option<String> {
    let pieza = pieza(red, enlace)?;
    Some(match red {
        RedVideo::YouTube => format!("https://www.youtube-nocookie.com/embed/{pieza}"),
        RedVideo::TikTok => format!("https://www.tiktok.com/player/v1/{pieza}"),
        RedVideo::Instagram => format!("https://www.instagram.com/{pieza}/embed"),
        RedVideo::Facebook => format!(
            "https://www.facebook.com/plugins/video.php?href={}&show_text=false",
            codificar(&pieza)
        ),
        RedVideo::Drive => format!("https://drive.google.com/file/d/{pieza}/preview"),
    })
}

pub fn id_de_drive(enlace: &str) -> Option<String> {
    pieza(RedVideo::Drive, enlace)
}

/// La dirección completa de un video del que TikTok solo dio el identificador.
pub fn enlace_de_tiktok(id: &str) -> Option<String> {
    es_numero(id).then(|| format!("https://www.tiktok.com/@/video/{id}"))
}

pub fn leer_texto(texto: &str) -> Option<String> {
    let limpio = texto.split_whitespace().collect::<Vec<_>>().join(" ");
    (limpio.chars().count() <= MAX_TEXTO && !limpio.chars().any(char::is_control)).then_some(limpio)
}

pub fn portada_permitida(red: RedVideo, url: &str) -> bool {
    let Some(dominio) = dominio_https(url) else {
        return false;
    };
    let simple = !dominio.contains(['@', ':']);
    simple
        && match red {
            RedVideo::YouTube => dominio == "i.ytimg.com",
            RedVideo::TikTok => [".tiktokcdn.com", ".tiktokcdn-us.com", ".tiktokcdn-eu.com"]
                .iter()
                .any(|fin| dominio.ends_with(fin)),
            RedVideo::Instagram | RedVideo::Facebook => false,
            // Adonde salta la miniatura de Drive.
            RedVideo::Drive => dominio == "lh3.googleusercontent.com",
        }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconoce_los_videos_de_cada_red() {
        for (url, red) in [
            ("https://youtu.be/abc", RedVideo::YouTube),
            ("https://www.youtube.com/shorts/abc", RedVideo::YouTube),
            ("https://m.youtube.com/watch?v=abc", RedVideo::YouTube),
            ("https://www.tiktok.com/@juan/video/1", RedVideo::TikTok),
            ("https://vm.tiktok.com/abc/", RedVideo::TikTok),
            ("https://www.instagram.com/reel/abc/", RedVideo::Instagram),
        ] {
            assert_eq!(
                leer_video(&format!("  {url} ")),
                Some((red, url.into())),
                "{url}"
            );
            assert_eq!(RedVideo::desde_codigo(red.codigo()), Some(red));
        }
    }

    #[test]
    fn rechaza_lo_demas() {
        for url in [
            "",
            "http://youtu.be/abc",
            "https://vimeo.com/1",
            "https://youtube.com",
            "https://youtube.com/",
            "https://youtube.com.malo.co/a",
            "https://youtube.com@malo.co/a",
            "https://malo.co\\@youtu.be/a",
            "javascript:alert(1)",
        ] {
            assert_eq!(leer_video(url), None, "{url}");
        }
        assert_eq!(
            leer_video(&format!("https://youtu.be/{}", "a".repeat(200))),
            None
        );
    }

    #[test]
    fn el_texto_es_corto_y_limpio() {
        assert_eq!(
            leer_texto("  Degradado   bajo "),
            Some("Degradado bajo".into())
        );
        assert_eq!(leer_texto(""), Some(String::new()));
        assert!(leer_texto(&"ñ".repeat(80)).is_some());
        assert_eq!(leer_texto(&"a".repeat(81)), None);
        assert_eq!(leer_texto("a\u{7}"), None);
    }

    #[test]
    fn las_portadas_solo_vienen_de_su_red() {
        assert!(portada_permitida(
            RedVideo::YouTube,
            "https://i.ytimg.com/vi/a/hqdefault.jpg"
        ));
        assert!(portada_permitida(
            RedVideo::TikTok,
            "https://p16-sign.tiktokcdn-us.com/x?a=1"
        ));
        for url in [
            "http://i.ytimg.com/a.jpg",
            "https://i.ytimg.com.malo.co/a",
            "https://malo.co/i.ytimg.com",
            "https://169.254.169.254/",
            "https://x.tiktokcdn.com@malo.co/a",
            "https://malo.co\\.tiktokcdn.com/a",
            "https://tiktokcdn.com.malo.co/a",
        ] {
            assert!(!portada_permitida(RedVideo::YouTube, url), "{url}");
            assert!(!portada_permitida(RedVideo::TikTok, url), "{url}");
        }
        assert!(!portada_permitida(
            RedVideo::Instagram,
            "https://i.ytimg.com/a.jpg"
        ));
        assert!(portada_permitida(
            RedVideo::Drive,
            "https://lh3.googleusercontent.com/d/a=w800"
        ));
        for url in [
            "https://drive.google.com/thumbnail?id=a",
            "https://accounts.google.com/login",
            "https://lh3.googleusercontent.com.malo.co/a",
        ] {
            assert!(!portada_permitida(RedVideo::Drive, url), "{url}");
        }
        assert!(!portada_permitida(
            RedVideo::Facebook,
            "https://lh3.googleusercontent.com/a"
        ));
    }

    #[test]
    fn arma_el_reproductor_con_el_identificador() {
        for (url, red, esperado) in [
            (
                "https://youtu.be/dQw4w9WgXcQ?si=x",
                RedVideo::YouTube,
                "https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ",
            ),
            (
                "https://m.youtube.com/watch?app=m&v=a_b-1#t",
                RedVideo::YouTube,
                "https://www.youtube-nocookie.com/embed/a_b-1",
            ),
            (
                "https://youtube.com/shorts/abc",
                RedVideo::YouTube,
                "https://www.youtube-nocookie.com/embed/abc",
            ),
            (
                "https://www.tiktok.com/@juan.co/video/123?is_from_webapp=1",
                RedVideo::TikTok,
                "https://www.tiktok.com/player/v1/123",
            ),
            (
                "https://www.instagram.com/reel/Ab_1/?igsh=x",
                RedVideo::Instagram,
                "https://www.instagram.com/reel/Ab_1/embed",
            ),
            (
                "https://m.facebook.com/reel/99",
                RedVideo::Facebook,
                "https://www.facebook.com/plugins/video.php?href=https%3A%2F%2Fwww.facebook.com%2Freel%2F99&show_text=false",
            ),
            (
                "https://www.facebook.com/watch/?v=99&ref=x",
                RedVideo::Facebook,
                "https://www.facebook.com/plugins/video.php?href=https%3A%2F%2Fwww.facebook.com%2Fwatch%2F%3Fv%3D99&show_text=false",
            ),
            (
                "https://www.facebook.com/la.barberia/videos/mi-corte/99/",
                RedVideo::Facebook,
                "https://www.facebook.com/plugins/video.php?href=https%3A%2F%2Fwww.facebook.com%2Fla.barberia%2Fvideos%2F99&show_text=false",
            ),
            (
                "https://www.facebook.com/share/v/Ab1/",
                RedVideo::Facebook,
                "https://www.facebook.com/plugins/video.php?href=https%3A%2F%2Fwww.facebook.com%2Fshare%2Fv%2FAb1&show_text=false",
            ),
            (
                "https://fb.watch/Ab_1/",
                RedVideo::Facebook,
                "https://www.facebook.com/plugins/video.php?href=https%3A%2F%2Ffb.watch%2FAb_1%2F&show_text=false",
            ),
            (
                "https://drive.google.com/file/d/1AbCdEfGhIjKlMn/view?usp=sharing",
                RedVideo::Drive,
                "https://drive.google.com/file/d/1AbCdEfGhIjKlMn/preview",
            ),
            (
                "https://drive.google.com/open?id=1AbCdEfGhIjKlMn",
                RedVideo::Drive,
                "https://drive.google.com/file/d/1AbCdEfGhIjKlMn/preview",
            ),
        ] {
            assert_eq!(leer_video(url), Some((red, url.into())), "{url}");
            assert_eq!(reproductor(red, url).as_deref(), Some(esperado), "{url}");
        }
    }

    #[test]
    fn lo_que_no_es_una_pieza_se_rechaza() {
        for url in [
            "https://youtube.com/@juan",
            "https://youtube.com/playlist?list=abc",
            "https://youtube.com/watch?v=a%22b",
            "https://www.tiktok.com/@juan",
            "https://vm.tiktok.com/",
            "https://instagram.com/juan",
            "https://facebook.com/juan",
            "https://facebook.com/watch",
            "https://facebook.com/juan/videos",
            "https://drive.google.com/drive/folders/1AbCdEfGhIjKlMn",
            "https://drive.google.com/file/d/corto/view",
            "http://drive.google.com/file/d/1AbCdEfGhIjKlMn/view",
            "https://drive.google.com.malo.co/file/d/1AbCdEfGhIjKlMn/view",
            "https://docs.google.com/file/d/1AbCdEfGhIjKlMn/view",
        ] {
            assert_eq!(leer_video(url), None, "{url}");
        }
    }

    #[test]
    fn el_enlace_corto_de_tiktok_se_acepta_sin_reproductor() {
        let corto = "https://vm.tiktok.com/ZMabc/";
        assert_eq!(leer_video(corto), Some((RedVideo::TikTok, corto.into())));
        assert_eq!(reproductor(RedVideo::TikTok, corto), None);
        assert_eq!(
            enlace_de_tiktok("123").as_deref(),
            Some("https://www.tiktok.com/@/video/123")
        );
        for malo in ["", "12a", "1/../2"] {
            assert_eq!(enlace_de_tiktok(malo), None, "{malo}");
        }
    }

    /// Como los entrega «Compartir» o la barra del navegador en cada sitio.
    #[test]
    fn acepta_las_otras_formas_de_cada_sitio() {
        let largo = format!(
            "https://www.facebook.com/reel/99?fbclid={}",
            "a".repeat(250)
        );
        for (url, red, pieza_esperada) in [
            (
                "https://www.youtube.com/live/a_b-1?si=x",
                RedVideo::YouTube,
                "a_b-1",
            ),
            (
                "https://www.youtube.com/embed/abc",
                RedVideo::YouTube,
                "abc",
            ),
            (
                "https://music.youtube.com/watch?v=abc",
                RedVideo::YouTube,
                "abc",
            ),
            (
                "https://m.tiktok.com/@juan/video/12",
                RedVideo::TikTok,
                "12",
            ),
            (
                "https://www.instagram.com/reels/Ab_1/",
                RedVideo::Instagram,
                "reel/Ab_1",
            ),
            (
                "https://www.instagram.com/juan.co/reel/Ab_1/",
                RedVideo::Instagram,
                "reel/Ab_1",
            ),
            (
                "https://www.instagram.com/juan.co/p/Ab_1/?img_index=1",
                RedVideo::Instagram,
                "p/Ab_1",
            ),
            (
                "https://m.instagram.com/reel/Ab_1/",
                RedVideo::Instagram,
                "reel/Ab_1",
            ),
            (
                "https://web.facebook.com/reel/99",
                RedVideo::Facebook,
                "https://www.facebook.com/reel/99",
            ),
            (
                "https://es-la.facebook.com/video.php?v=99",
                RedVideo::Facebook,
                "https://www.facebook.com/watch/?v=99",
            ),
            (
                "https://www.facebook.com/watch/live/?v=99",
                RedVideo::Facebook,
                "https://www.facebook.com/watch/?v=99",
            ),
            (
                &largo,
                RedVideo::Facebook,
                "https://www.facebook.com/reel/99",
            ),
            (
                "https://drive.google.com/file/u/0/d/1AbCdEfGhIjKlMn/view",
                RedVideo::Drive,
                "1AbCdEfGhIjKlMn",
            ),
            (
                "https://drive.google.com/uc?export=download&id=1AbCdEfGhIjKlMn",
                RedVideo::Drive,
                "1AbCdEfGhIjKlMn",
            ),
        ] {
            assert_eq!(leer_video(url), Some((red, url.into())), "{url}");
            assert_eq!(pieza(red, url).as_deref(), Some(pieza_esperada), "{url}");
            assert!(!es_corto(red, url), "{url}");
        }
    }

    #[test]
    fn acepta_los_enlaces_cortos_de_compartir() {
        for (url, red) in [
            ("https://vm.tiktok.com/ZMabc/", RedVideo::TikTok),
            ("https://vt.tiktok.com/ZSabc/", RedVideo::TikTok),
            ("https://www.tiktok.com/t/ZTabc/", RedVideo::TikTok),
            (
                "https://www.instagram.com/share/GJ9FORyQt",
                RedVideo::Instagram,
            ),
            (
                "https://www.instagram.com/share/reel/GJ9FORyQt/",
                RedVideo::Instagram,
            ),
            (
                "https://www.instagram.com/share/p/GJ9FORyQt",
                RedVideo::Instagram,
            ),
            ("https://www.facebook.com/share/1AbCd/", RedVideo::Facebook),
            (
                "https://www.facebook.com/share/p/1AbCd/",
                RedVideo::Facebook,
            ),
            (
                "https://www.facebook.com/share/v/1AbCd/?mibextid=x",
                RedVideo::Facebook,
            ),
            (
                "https://www.facebook.com/share/r/1AbCd/",
                RedVideo::Facebook,
            ),
            ("https://fb.watch/Ab_1/", RedVideo::Facebook),
        ] {
            assert_eq!(leer_video(url), Some((red, url.into())), "{url}");
            assert!(es_corto(red, url), "{url}");
            assert_eq!(enlace_directo(red, url), None, "{url}");
        }
        // «share» no es un usuario: de ahí no sale un reproductor.
        let corto = "https://www.instagram.com/share/reel/GJ9FORyQt/";
        assert_eq!(reproductor(RedVideo::Instagram, corto), None);
    }

    #[test]
    fn el_enlace_directo_queda_sin_rastreo() {
        for (url, red, esperado) in [
            (
                "https://www.instagram.com/reel/Ab_1/?avpt=x",
                RedVideo::Instagram,
                "https://www.instagram.com/reel/Ab_1/",
            ),
            (
                "https://www.tiktok.com/@juan/video/12?_t=x",
                RedVideo::TikTok,
                "https://www.tiktok.com/@/video/12",
            ),
            (
                "https://m.facebook.com/reel/99/?rdid=x",
                RedVideo::Facebook,
                "https://www.facebook.com/reel/99",
            ),
        ] {
            assert_eq!(enlace_directo(red, url).as_deref(), Some(esperado), "{url}");
        }
    }

    #[test]
    fn las_formas_nuevas_no_abren_la_puerta_a_otras_cosas() {
        for url in [
            "https://www.instagram.com/share",
            "https://www.instagram.com/share/juan/abc",
            "https://www.instagram.com/juan/reels/",
            "https://www.instagram.com/stories/juan/123/",
            "https://www.instagram.com/accounts/login/?next=/reel/abc/",
            "https://www.tiktok.com/t/",
            "https://vt.tiktok.com/@juan",
            "https://www.facebook.com/share/g/1AbCd/",
            "https://www.facebook.com/groups/99",
            "https://www.youtube.com/live/",
            "https://drive.google.com/drive/u/0/folders/1AbCdEfGhIjKlMn",
            "https://malo@www.instagram.com/share/abc",
            "https://www.instagram.com:8443/share/abc",
            "https://instagram.com.malo.co/share/abc",
            "https://maloinstagram.com/share/abc",
            "https://l.facebook.com/l.php?u=https%3A%2F%2Fmalo.co",
        ] {
            assert_eq!(leer_video(url), None, "{url}");
        }
    }
}
