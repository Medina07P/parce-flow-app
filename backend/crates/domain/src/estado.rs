use crate::Fecha;

pub const DIAS_DE_GRACIA: i32 = 5;

/// Estado de una barbería. Se calcula, no se guarda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoBarberia {
    AlDia,
    EnGracia,
    Vencida,
    Suspendida,
}

impl EstadoBarberia {
    pub fn calcular(hoy: Fecha, paga_hasta: Fecha, suspendida: bool) -> Self {
        let atraso = hoy.dias() - paga_hasta.dias();
        if suspendida {
            Self::Suspendida
        } else if atraso <= 0 {
            Self::AlDia
        } else if atraso <= DIAS_DE_GRACIA {
            Self::EnGracia
        } else {
            Self::Vencida
        }
    }

    pub fn recibe_reservas(self) -> bool {
        matches!(self, Self::AlDia | Self::EnGracia)
    }

    pub fn permite_entrar(self) -> bool {
        self != Self::Suspendida
    }

    pub fn codigo(self) -> &'static str {
        match self {
            Self::AlDia => "al_dia",
            Self::EnGracia => "en_gracia",
            Self::Vencida => "vencida",
            Self::Suspendida => "suspendida",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn estado(atraso: i32, suspendida: bool) -> EstadoBarberia {
        let paga_hasta = Fecha::desde_dias(20_000);
        EstadoBarberia::calcular(Fecha::desde_dias(20_000 + atraso), paga_hasta, suspendida)
    }

    #[test]
    fn cambia_en_las_fechas_limite() {
        assert_eq!(estado(-3, false), EstadoBarberia::AlDia);
        assert_eq!(estado(0, false), EstadoBarberia::AlDia);
        assert_eq!(estado(1, false), EstadoBarberia::EnGracia);
        assert_eq!(estado(5, false), EstadoBarberia::EnGracia);
        assert_eq!(estado(6, false), EstadoBarberia::Vencida);
    }

    #[test]
    fn la_suspension_prevalece() {
        assert_eq!(estado(-3, true), EstadoBarberia::Suspendida);
        assert_eq!(estado(30, true), EstadoBarberia::Suspendida);
    }

    #[test]
    fn cada_estado_define_reservas_entrada_y_codigo() {
        use EstadoBarberia::*;
        for (estado, reservas, entra, codigo) in [
            (AlDia, true, true, "al_dia"),
            (EnGracia, true, true, "en_gracia"),
            (Vencida, false, true, "vencida"),
            (Suspendida, false, false, "suspendida"),
        ] {
            assert_eq!(estado.recibe_reservas(), reservas, "{codigo}");
            assert_eq!(estado.permite_entrar(), entra, "{codigo}");
            assert_eq!(estado.codigo(), codigo);
        }
    }
}
