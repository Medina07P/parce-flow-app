use crate::Fecha;

pub const DIAS_DE_PRUEBA: i32 = 7;

/// Un mes después de la mayor entre `paga_hasta` y hoy.
pub fn siguiente_paga_hasta(paga_hasta: Fecha, hoy: Fecha) -> Fecha {
    paga_hasta.max(hoy).mas_un_mes()
}

/// El día del registro es el primero de la prueba.
pub fn fin_de_prueba(hoy: Fecha) -> Fecha {
    hoy.mas_dias(DIAS_DE_PRUEBA - 1)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MedioPago {
    Nequi,
    Transferencia,
    Efectivo,
    Otro,
}

impl MedioPago {
    pub fn codigo(self) -> &'static str {
        match self {
            Self::Nequi => "nequi",
            Self::Transferencia => "transferencia",
            Self::Efectivo => "efectivo",
            Self::Otro => "otro",
        }
    }

    pub fn desde_codigo(codigo: &str) -> Option<Self> {
        [Self::Nequi, Self::Transferencia, Self::Efectivo, Self::Otro]
            .into_iter()
            .find(|m| m.codigo() == codigo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_siguiente_pago_cuenta_desde_la_fecha_mayor() {
        let f = |t| Fecha::desde_iso(t).unwrap();
        let hoy = f("2026-12-26");
        assert_eq!(siguiente_paga_hasta(f("2027-01-18"), hoy), f("2027-02-18"));
        assert_eq!(siguiente_paga_hasta(f("2026-12-12"), hoy), f("2027-01-26"));
    }

    #[test]
    fn la_prueba_cuenta_el_dia_del_registro() {
        let f = |t| Fecha::desde_iso(t).unwrap();
        assert_eq!(fin_de_prueba(f("2027-01-01")), f("2027-01-07"));
    }

    #[test]
    fn el_medio_de_pago_va_y_vuelve() {
        for codigo in ["nequi", "transferencia", "efectivo", "otro"] {
            assert_eq!(MedioPago::desde_codigo(codigo).unwrap().codigo(), codigo);
        }
        assert_eq!(MedioPago::desde_codigo("tarjeta"), None);
    }
}
