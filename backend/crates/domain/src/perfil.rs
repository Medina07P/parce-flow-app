//! Especialidades y redes del perfil del barbero (spec 12a, §2).

pub const MAX_ESPECIALIDADES: usize = 6;
pub const MAX_ESPECIALIDAD: usize = 24;
pub(crate) const MAX_ENLACE: usize = 200;

/// El dominio de una dirección `https`, en minúsculas. `None` si tiene algo raro.
/// La barra invertida se rechaza porque los navegadores la leen como `/`.
pub(crate) fn dominio_https(texto: &str) -> Option<String> {
    let raro = |c: char| c.is_whitespace() || c.is_control() || "\"'<>\\".contains(c);
    if texto.chars().any(raro) {
        return None;
    }
    let dominio = texto
        .strip_prefix("https://")?
        .split(['/', '?', '#'])
        .next()?;
    Some(dominio.to_ascii_lowercase())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Red {
    Instagram,
    TikTok,
    YouTube,
    Facebook,
}

impl Red {
    fn dominios(self) -> &'static [&'static str] {
        match self {
            Self::Instagram => &["instagram.com", "www.instagram.com"],
            Self::TikTok => &["tiktok.com", "www.tiktok.com"],
            Self::YouTube => &["youtube.com", "www.youtube.com"],
            Self::Facebook => &["facebook.com", "www.facebook.com", "m.facebook.com"],
        }
    }
}

pub fn leer_especialidades(lista: &[String]) -> Option<Vec<String>> {
    let mut salida: Vec<String> = Vec::new();
    for texto in lista {
        let limpio = texto.split_whitespace().collect::<Vec<_>>().join(" ");
        if limpio.is_empty()
            || limpio.chars().count() > MAX_ESPECIALIDAD
            || limpio.chars().any(char::is_control)
        {
            return None;
        }
        let repetida = salida
            .iter()
            .any(|e| e.to_lowercase() == limpio.to_lowercase());
        if !repetida {
            salida.push(limpio);
        }
    }
    (salida.len() <= MAX_ESPECIALIDADES).then_some(salida)
}

pub fn leer_enlace_de_red(red: Red, texto: &str) -> Option<Option<String>> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Some(None);
    }
    if texto.len() > MAX_ENLACE {
        return None;
    }
    let dominio = dominio_https(texto)?;
    red.dominios()
        .contains(&dominio.as_str())
        .then(|| Some(texto.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lista(textos: &[&str]) -> Vec<String> {
        textos.iter().map(|t| t.to_string()).collect()
    }

    #[test]
    fn las_especialidades_se_limpian_y_no_se_repiten() {
        assert_eq!(
            leer_especialidades(&lista(&["  Corte   clásico ", "Barba", "barba"])),
            Some(lista(&["Corte clásico", "Barba"]))
        );
        assert_eq!(leer_especialidades(&[]), Some(vec![]));
    }

    #[test]
    fn hay_tope_de_cantidad_y_de_largo() {
        let seis = lista(&["a", "b", "c", "d", "e", "f"]);
        assert_eq!(leer_especialidades(&seis), Some(seis.clone()));
        assert_eq!(
            leer_especialidades(&lista(&["a", "b", "c", "d", "e", "f", "g"])),
            None
        );
        assert!(leer_especialidades(&["ñ".repeat(24)]).is_some());
        assert_eq!(leer_especialidades(&["a".repeat(25)]), None);
        assert_eq!(leer_especialidades(&lista(&["  "])), None);
        assert_eq!(leer_especialidades(&lista(&["a\u{7}"])), None);
    }

    #[test]
    fn solo_https_del_dominio_de_cada_red() {
        for (red, url) in [
            (Red::Instagram, "https://instagram.com/juan"),
            (Red::Instagram, "https://www.instagram.com/juan/"),
            (Red::TikTok, "https://www.tiktok.com/@juan"),
            (Red::YouTube, "https://youtube.com/@juan?sub=1"),
            (Red::Facebook, "https://m.facebook.com/juan"),
        ] {
            assert_eq!(
                leer_enlace_de_red(red, url),
                Some(Some(url.into())),
                "{url}"
            );
        }
        assert_eq!(leer_enlace_de_red(Red::Instagram, "  "), Some(None));
        for url in [
            "http://instagram.com/juan",
            "https://instagram.com.malo.co/juan",
            "https://malo.co/instagram.com",
            "https://instagram.com@malo.co/",
            "https://instagram.com:8080/juan",
            "https://tiktok.com/@juan",
            "https://instagram.com/a b",
            "https://instagram.com/\"><script>",
            "javascript:alert(1)",
        ] {
            assert_eq!(leer_enlace_de_red(Red::Instagram, url), None, "{url}");
        }
        let largo = format!("https://instagram.com/{}", "a".repeat(200));
        assert_eq!(leer_enlace_de_red(Red::Instagram, &largo), None);
    }
}
