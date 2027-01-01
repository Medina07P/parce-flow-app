use std::fmt;

const RESERVADOS: [&str; 11] = [
    "admin",
    "api",
    "barberias",
    "crear",
    "entrar",
    "legal",
    "panel",
    "privacidad",
    "static",
    "terminos",
    "www",
];

/// Identificador de una barbería en su enlace público.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Slug(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlugInvalido {
    Longitud,
    Caracteres,
    Reservado,
}

impl Slug {
    pub fn new(valor: &str) -> Result<Self, SlugInvalido> {
        if !(3..=40).contains(&valor.len()) {
            return Err(SlugInvalido::Longitud);
        }
        let partes_validas = valor.split('-').all(|parte| {
            !parte.is_empty()
                && parte
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        });
        if !partes_validas {
            return Err(SlugInvalido::Caracteres);
        }
        if RESERVADOS.contains(&valor) {
            return Err(SlugInvalido::Reservado);
        }
        Ok(Self(valor.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Slug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Display for SlugInvalido {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Longitud => "el enlace debe tener entre 3 y 40 caracteres",
            Self::Caracteres => "el enlace solo admite minúsculas, números y guiones",
            Self::Reservado => "ese enlace está reservado",
        })
    }
}

impl std::error::Error for SlugInvalido {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acepta_minusculas_numeros_y_guiones() {
        assert_eq!(
            Slug::new("barberia-el-corte-2").unwrap().as_str(),
            "barberia-el-corte-2"
        );
    }

    #[test]
    fn exige_entre_3_y_40_caracteres() {
        assert_eq!(Slug::new("ab"), Err(SlugInvalido::Longitud));
        assert_eq!(Slug::new(&"a".repeat(41)), Err(SlugInvalido::Longitud));
        assert!(Slug::new("abc").is_ok());
        assert!(Slug::new(&"a".repeat(40)).is_ok());
    }

    #[test]
    fn rechaza_caracteres_no_permitidos_y_guiones_sueltos() {
        for valor in ["Barberia", "el corte", "peluquería", "-abc", "abc-", "a--b"] {
            assert_eq!(Slug::new(valor), Err(SlugInvalido::Caracteres), "{valor}");
        }
    }

    #[test]
    fn rechaza_palabras_reservadas() {
        for valor in [
            "admin",
            "api",
            "barberias",
            "entrar",
            "legal",
            "panel",
            "static",
            "www",
            "crear",
            "privacidad",
            "terminos",
        ] {
            assert_eq!(Slug::new(valor), Err(SlugInvalido::Reservado), "{valor}");
        }
    }

    #[test]
    fn se_muestra_como_el_enlace() {
        assert_eq!(Slug::new("abc").unwrap().to_string(), "abc");
    }

    #[test]
    fn cada_error_explica_que_corregir() {
        for (error, mensaje) in [
            (
                SlugInvalido::Longitud,
                "el enlace debe tener entre 3 y 40 caracteres",
            ),
            (
                SlugInvalido::Caracteres,
                "el enlace solo admite minúsculas, números y guiones",
            ),
            (SlugInvalido::Reservado, "ese enlace está reservado"),
        ] {
            assert_eq!(error.to_string(), mensaje);
        }
    }
}
