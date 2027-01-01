//! Caja (spec 22): medios de pago, porcentajes y totales.

use std::collections::HashSet;
use std::hash::Hash;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Medio {
    Efectivo,
    Nequi,
    Daviplata,
    Tarjeta,
}

impl Medio {
    pub const TODOS: [Self; 4] = [Self::Efectivo, Self::Nequi, Self::Daviplata, Self::Tarjeta];

    pub fn codigo(self) -> &'static str {
        match self {
            Self::Efectivo => "efectivo",
            Self::Nequi => "nequi",
            Self::Daviplata => "daviplata",
            Self::Tarjeta => "tarjeta",
        }
    }

    pub fn desde_codigo(codigo: &str) -> Option<Self> {
        Self::TODOS.into_iter().find(|m| m.codigo() == codigo)
    }
}

/// Sobre qué se calcula la comisión de un servicio con premio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BaseComision {
    #[default]
    Completo,
    Cobrado,
}

impl BaseComision {
    pub fn codigo(self) -> &'static str {
        match self {
            Self::Completo => "completo",
            Self::Cobrado => "cobrado",
        }
    }

    pub fn desde_codigo(codigo: &str) -> Option<Self> {
        match codigo {
            "completo" => Some(Self::Completo),
            "cobrado" => Some(Self::Cobrado),
            _ => None,
        }
    }
}

/// Lo que entró por cada medio.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Totales([i64; 4]);

impl Totales {
    pub fn de(&self, medio: Medio) -> i64 {
        self.0[medio as usize]
    }

    pub fn total(&self) -> i64 {
        self.0.iter().sum()
    }
}

pub fn totales(cobros: impl IntoIterator<Item = (Option<Medio>, i64)>) -> Totales {
    let mut t = Totales::default();
    for (medio, valor) in cobros {
        if let Some(medio) = medio {
            t.0[medio as usize] += valor;
        }
    }
    t
}

/// De 1 a 100, y una sola vez por cada clave.
pub fn porcentajes_validos<K: Eq + Hash>(lista: impl IntoIterator<Item = (K, u8)>) -> bool {
    let mut vistos = HashSet::new();
    lista
        .into_iter()
        .all(|(clave, p)| (1..=100).contains(&p) && vistos.insert(clave))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn los_totales_separan_por_medio_y_lo_sin_anotar_no_suma() {
        let t = totales([
            (Some(Medio::Efectivo), 20000),
            (Some(Medio::Nequi), 15000),
            (Some(Medio::Efectivo), 5000),
            (None, 9000),
        ]);
        assert_eq!(t.de(Medio::Efectivo), 25000);
        assert_eq!(t.de(Medio::Nequi), 15000);
        assert_eq!(t.de(Medio::Tarjeta), 0);
        assert_eq!(t.total(), 40000);
    }

    #[test]
    fn los_porcentajes_van_de_1_a_100_y_sin_repetir() {
        assert!(porcentajes_validos([(1, 1), (2, 100)]));
        assert!(!porcentajes_validos([(1, 0)]));
        assert!(!porcentajes_validos([(1, 101)]));
        assert!(!porcentajes_validos([(1, 50), (1, 40)]));
    }

    #[test]
    fn los_codigos_van_y_vuelven() {
        for medio in Medio::TODOS {
            assert_eq!(Medio::desde_codigo(medio.codigo()), Some(medio));
        }
        for base in [BaseComision::Completo, BaseComision::Cobrado] {
            assert_eq!(BaseComision::desde_codigo(base.codigo()), Some(base));
        }
    }
}
