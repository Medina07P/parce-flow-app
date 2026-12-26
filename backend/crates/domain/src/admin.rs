use crate::Fecha;

pub const DIAS_DE_PRUEBA: i32 = 7;

/// Un mes después de la mayor entre `paga_hasta` y hoy.
pub fn siguiente_paga_hasta(paga_hasta: Fecha, hoy: Fecha) -> Fecha {
    paga_hasta.max(hoy).mas_un_mes()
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
    fn el_medio_de_pago_va_y_vuelve() {
        for codigo in ["nequi", "transferencia", "efectivo", "otro"] {
            assert_eq!(MedioPago::desde_codigo(codigo).unwrap().codigo(), codigo);
        }
        assert_eq!(MedioPago::desde_codigo("tarjeta"), None);
    }
}
