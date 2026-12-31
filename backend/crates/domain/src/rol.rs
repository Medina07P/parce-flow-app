/// Rol de una persona en una barbería.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rol {
    Dueno,
    Barbero,
}

impl Rol {
    pub fn codigo(self) -> &'static str {
        match self {
            Self::Dueno => "dueno",
            Self::Barbero => "barbero",
        }
    }

    pub fn desde_codigo(codigo: &str) -> Option<Self> {
        match codigo {
            "dueno" => Some(Self::Dueno),
            "barbero" => Some(Self::Barbero),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_codigo_va_y_vuelve() {
        for rol in [Rol::Dueno, Rol::Barbero] {
            assert_eq!(Rol::desde_codigo(rol.codigo()), Some(rol));
        }
        assert_eq!(Rol::desde_codigo("admin"), None);
    }
}
