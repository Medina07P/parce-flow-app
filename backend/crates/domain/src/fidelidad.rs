//! Programa de fidelidad (spec 17): qué configuración se acepta.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Programa {
    pub activo: bool,
    pub cortes: u8,
    pub descuento: u8,
    pub reinicio_meses: Option<u8>,
}

impl Default for Programa {
    fn default() -> Self {
        Self {
            activo: false,
            cortes: 6,
            descuento: 100,
            reinicio_meses: None,
        }
    }
}

/// El campo que no sirve. `servicios` es cuántos participan.
pub fn programa_invalido(p: &Programa, servicios: usize) -> Option<&'static str> {
    if !(2..=20).contains(&p.cortes) {
        Some("cortes")
    } else if !(1..=100).contains(&p.descuento) {
        Some("descuento")
    } else if p.reinicio_meses.is_some_and(|m| !(1..=24).contains(&m)) {
        Some("reinicio_meses")
    } else if p.activo && servicios == 0 {
        Some("servicios")
    } else {
        None
    }
}

pub const MAX_CORTESIA: usize = 80;

/// Lo que se da por cumpleaños.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cortesia {
    Descuento(u8),
    Texto(String),
}

/// El error dice qué campo no sirve.
pub fn leer_cortesia(
    descuento: Option<u8>,
    texto: Option<&str>,
) -> Result<Cortesia, &'static str> {
    match (descuento, texto) {
        (Some(d), None) if (1..=100).contains(&d) => Ok(Cortesia::Descuento(d)),
        (_, None) => Err("descuento"),
        (None, Some(t)) => {
            let t = t.trim();
            if t.is_empty() || t.chars().count() > MAX_CORTESIA {
                Err("texto")
            } else {
                Ok(Cortesia::Texto(t.to_owned()))
            }
        }
        (Some(_), Some(_)) => Err("texto"),
    }
}

/// Sin año: el 29 de febrero vale.
pub fn cumple_valido(dia: u8, mes: u8) -> bool {
    const DIAS: [u8; 12] = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    (1..=12).contains(&mes) && (1..=DIAS[usize::from(mes - 1)]).contains(&dia)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn los_limites_del_programa() {
        let base = Programa::default();
        assert_eq!(programa_invalido(&base, 0), None);
        let activo = Programa {
            activo: true,
            ..base
        };
        assert_eq!(programa_invalido(&activo, 0), Some("servicios"));
        for (cortes, esperado) in [
            (1, Some("cortes")),
            (2, None),
            (20, None),
            (21, Some("cortes")),
        ] {
            assert_eq!(
                programa_invalido(&Programa { cortes, ..activo }, 1),
                esperado
            );
        }
        assert_eq!(
            programa_invalido(
                &Programa {
                    descuento: 0,
                    ..base
                },
                0
            ),
            Some("descuento")
        );
        let largo = Programa {
            reinicio_meses: Some(25),
            ..base
        };
        assert_eq!(programa_invalido(&largo, 0), Some("reinicio_meses"));
    }

    #[test]
    fn la_cortesia_es_un_descuento_o_un_texto() {
        assert_eq!(leer_cortesia(Some(20), None), Ok(Cortesia::Descuento(20)));
        assert_eq!(
            leer_cortesia(None, Some("  Una bebida ")),
            Ok(Cortesia::Texto("Una bebida".into()))
        );
        assert_eq!(leer_cortesia(Some(0), None), Err("descuento"));
        assert_eq!(leer_cortesia(Some(101), None), Err("descuento"));
        assert_eq!(leer_cortesia(None, Some("   ")), Err("texto"));
        assert_eq!(leer_cortesia(None, Some(&"a".repeat(81))), Err("texto"));
        assert_eq!(leer_cortesia(None, None), Err("descuento"));
        assert_eq!(leer_cortesia(Some(5), Some("x")), Err("texto"));
    }

    #[test]
    fn el_cumple_es_un_dia_que_existe() {
        for (dia, mes) in [(29, 2), (31, 12), (1, 1)] {
            assert!(cumple_valido(dia, mes));
        }
        for (dia, mes) in [(30, 2), (31, 4), (0, 1), (1, 0), (1, 13)] {
            assert!(!cumple_valido(dia, mes));
        }
    }
}
