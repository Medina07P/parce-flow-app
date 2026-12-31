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
}
