//! Publicaciones del portafolio (spec 12a, §3).

use crate::perfil::{MAX_ENLACE, dominio_https};

pub const MAX_PUBLICACIONES: usize = 30;
/// Lo más que puede pesar una portada traída de fuera.
pub const MAX_PORTADA: usize = 1_048_576;
const MAX_TEXTO: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RedVideo {
    YouTube,
    TikTok,
    Instagram,
}

impl RedVideo {
    const TODAS: [Self; 3] = [Self::YouTube, Self::TikTok, Self::Instagram];

    pub fn codigo(self) -> &'static str {
        match self {
            Self::YouTube => "youtube",
            Self::TikTok => "tiktok",
            Self::Instagram => "instagram",
        }
    }

    pub fn desde_codigo(codigo: &str) -> Option<Self> {
        Self::TODAS.into_iter().find(|r| r.codigo() == codigo)
    }

    fn dominios(self) -> &'static [&'static str] {
        match self {
            Self::YouTube => &[
                "youtube.com",
                "www.youtube.com",
                "m.youtube.com",
                "youtu.be",
            ],
            Self::TikTok => &["tiktok.com", "www.tiktok.com", "vm.tiktok.com"],
            Self::Instagram => &["instagram.com", "www.instagram.com"],
        }
    }
}

pub fn leer_video(texto: &str) -> Option<(RedVideo, String)> {
    let texto = texto.trim();
    if texto.len() > MAX_ENLACE {
        return None;
    }
    let dominio = dominio_https(texto)?;
    // La portada de una red no es un video: tiene que haber algo tras el dominio.
    if texto.len() < "https://".len() + dominio.len() + 2 {
        return None;
    }
    let red = RedVideo::TODAS
        .into_iter()
        .find(|r| r.dominios().contains(&dominio.as_str()))?;
    Some((red, texto.to_owned()))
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
            RedVideo::Instagram => false,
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
    }
}
