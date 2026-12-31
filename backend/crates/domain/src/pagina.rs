//! Lo que el dueño publica de su barbería (spec 13, §2).

use crate::perfil::dominio_https;

pub const MAX_DESCRIPCION_LOCAL: usize = 200;
pub const MAX_DIRECCION: usize = 120;
pub const MAX_MAPA: usize = 300;
pub const PALETAS: [&str; 8] = [
    "chiva", "cafetal", "guayacan", "caribe", "mora", "corozo", "orquidea", "carbon",
];

/// Recortado. `None` si es largo o trae caracteres de control (se admiten saltos de línea).
pub fn leer_texto_local(texto: &str, max: usize) -> Option<String> {
    let limpio = texto.trim();
    let raro = limpio.chars().any(|c| c.is_control() && c != '\n');
    (!raro && limpio.chars().count() <= max).then(|| limpio.to_owned())
}

/// `Some(None)` si está vacío; `None` si no es un enlace de mapa permitido.
pub fn leer_mapa(texto: &str) -> Option<Option<String>> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Some(None);
    }
    if texto.len() > MAX_MAPA {
        return None;
    }
    let dominio = dominio_https(texto)?;
    let resto = &texto["https://".len() + dominio.len()..];
    let de_mapas = resto == "/maps" || resto.starts_with("/maps/") || resto.starts_with("/maps?");
    let vale = match dominio.as_str() {
        "maps.google.com" | "maps.app.goo.gl" | "waze.com" | "www.waze.com" | "ul.waze.com" => true,
        "www.google.com" | "goo.gl" => de_mapas,
        _ => false,
    };
    vale.then(|| Some(texto.to_owned()))
}

/// `Some(None)` si está vacío; `None` si no es `#rrggbb`.
pub fn leer_fondo(texto: &str) -> Option<Option<String>> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Some(None);
    }
    let cifras = texto.strip_prefix('#')?;
    (cifras.len() == 6 && cifras.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| Some(texto.to_ascii_lowercase()))
}

pub fn paleta_valida(texto: &str) -> bool {
    PALETAS.contains(&texto)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_textos_se_recortan_y_tienen_tope() {
        assert_eq!(leer_texto_local("  Calle 5  ", 120), Some("Calle 5".into()));
        assert_eq!(leer_texto_local("", 120), Some(String::new()));
        assert!(leer_texto_local(&"ñ".repeat(200), 200).is_some());
        assert_eq!(leer_texto_local(&"a".repeat(201), 200), None);
        assert_eq!(leer_texto_local("a\u{7}", 200), None);
    }

    #[test]
    fn el_mapa_es_de_google_o_waze() {
        for url in [
            "https://maps.google.com/?q=1,2",
            "https://www.google.com/maps/place/x",
            "https://maps.app.goo.gl/abc",
            "https://goo.gl/maps/abc",
            "https://waze.com/ul?ll=1,2",
            "https://www.waze.com/ul",
            "https://ul.waze.com/ul",
        ] {
            assert_eq!(leer_mapa(url), Some(Some(url.into())), "{url}");
        }
        assert_eq!(leer_mapa("  "), Some(None));
        for url in [
            "http://maps.google.com/x",
            "https://www.google.com/search?q=maps",
            "https://www.google.com/mapsmalo",
            "https://goo.gl/abc",
            "https://waze.com.malo.co/",
            "https://malo.co/maps.google.com",
            "javascript:alert(1)",
        ] {
            assert_eq!(leer_mapa(url), None, "{url}");
        }
        let largo = format!("https://waze.com/{}", "a".repeat(300));
        assert_eq!(leer_mapa(&largo), None);
    }

    #[test]
    fn el_fondo_es_un_color_o_nada() {
        assert_eq!(leer_fondo(""), Some(None));
        assert_eq!(leer_fondo(" #1A2b3C "), Some(Some("#1a2b3c".into())));
        for malo in ["rojo", "#123", "123456", "#12345g", "#1234567", "#ñññ"] {
            assert_eq!(leer_fondo(malo), None, "{malo}");
        }
    }

    #[test]
    fn solo_las_ocho_paletas() {
        assert!(PALETAS.iter().all(|p| paleta_valida(p)));
        assert!(!paleta_valida("neon") && !paleta_valida(""));
    }
}
