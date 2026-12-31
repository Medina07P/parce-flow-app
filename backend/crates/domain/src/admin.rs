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

/// Lo que ya pasó con una barbería (spec 20 §11).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Hechos {
    pub lista: bool,
    pub con_reserva: bool,
    pub con_pago: bool,
    pub pidio: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paso {
    Registrada,
    Lista,
    PrimeraReserva,
    PidioPremium,
    Pago,
}

impl Hechos {
    /// El más avanzado de lo que ya pasó.
    pub fn paso(self) -> Paso {
        match self {
            Self { con_pago: true, .. } => Paso::Pago,
            Self { pidio: true, .. } => Paso::PidioPremium,
            Self {
                con_reserva: true, ..
            } => Paso::PrimeraReserva,
            Self { lista: true, .. } => Paso::Lista,
            _ => Paso::Registrada,
        }
    }
}

impl Paso {
    pub fn codigo(self) -> &'static str {
        match self {
            Self::Registrada => "registrada",
            Self::Lista => "lista",
            Self::PrimeraReserva => "primera_reserva",
            Self::PidioPremium => "pidio_premium",
            Self::Pago => "pago",
        }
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
    fn el_paso_es_el_mas_avanzado() {
        let h = |lista, con_reserva, con_pago, pidio| Hechos {
            lista,
            con_reserva,
            con_pago,
            pidio,
        };
        assert_eq!(h(false, false, false, false).paso().codigo(), "registrada");
        assert_eq!(h(true, false, false, false).paso().codigo(), "lista");
        assert_eq!(
            h(true, true, false, false).paso().codigo(),
            "primera_reserva"
        );
        assert_eq!(h(true, true, false, true).paso().codigo(), "pidio_premium");
        assert_eq!(h(true, true, true, false).paso().codigo(), "pago");
    }

    #[test]
    fn el_medio_de_pago_va_y_vuelve() {
        for codigo in ["nequi", "transferencia", "efectivo", "otro"] {
            assert_eq!(MedioPago::desde_codigo(codigo).unwrap().codigo(), codigo);
        }
        assert_eq!(MedioPago::desde_codigo("tarjeta"), None);
    }
}
