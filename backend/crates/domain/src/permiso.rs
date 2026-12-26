use crate::Fecha;

/// Motivo o respuesta: opcional, hasta 200 caracteres.
pub fn nota_valida(texto: &str) -> Option<&str> {
    let texto = texto.trim();
    (texto.chars().count() <= 200).then_some(texto)
}

/// Días completos, o un rango de horas de un solo día.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Periodo {
    pub desde: Fecha,
    pub hasta: Fecha,
    pub horas: Option<(u16, u16)>,
}

impl Periodo {
    pub fn valido(&self) -> bool {
        self.desde <= self.hasta
            && self.horas.is_none_or(|(desde, hasta)| {
                self.desde == self.hasta && desde < hasta && hasta < 24 * 60
            })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoPermiso {
    Pendiente,
    Aprobado,
    Rechazado,
    Anulado,
}

impl EstadoPermiso {
    pub fn codigo(self) -> &'static str {
        match self {
            Self::Pendiente => "pendiente",
            Self::Aprobado => "aprobado",
            Self::Rechazado => "rechazado",
            Self::Anulado => "anulado",
        }
    }

    pub fn desde_codigo(codigo: &str) -> Option<Self> {
        [
            Self::Pendiente,
            Self::Aprobado,
            Self::Rechazado,
            Self::Anulado,
        ]
        .into_iter()
        .find(|e| e.codigo() == codigo)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccionPermiso {
    Aprobar,
    Rechazar,
    /// El dueño deshace uno aprobado.
    Anular,
    /// El barbero quita su solicitud antes de la respuesta.
    Retirar,
}

/// Estado al que lleva la acción; `None` si no aplica en ese estado.
pub fn tras(estado: EstadoPermiso, accion: AccionPermiso) -> Option<EstadoPermiso> {
    use AccionPermiso::*;
    use EstadoPermiso::*;
    match (estado, accion) {
        (Pendiente, Aprobar) => Some(Aprobado),
        (Pendiente, Rechazar) => Some(Rechazado),
        (Pendiente, Retirar) | (Aprobado, Anular) => Some(Anulado),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use AccionPermiso::*;
    use EstadoPermiso::*;

    fn periodo(desde: i32, hasta: i32, horas: Option<(u16, u16)>) -> Periodo {
        Periodo {
            desde: Fecha::desde_dias(desde),
            hasta: Fecha::desde_dias(hasta),
            horas,
        }
    }

    #[test]
    fn la_nota_es_opcional_y_de_hasta_200_caracteres() {
        assert_eq!(nota_valida("  "), Some(""));
        assert_eq!(nota_valida(&"ñ".repeat(200)).map(str::len), Some(400));
        assert_eq!(nota_valida(&"a".repeat(201)), None);
    }

    #[test]
    fn las_horas_solo_valen_en_un_dia_y_en_orden() {
        assert!(periodo(1, 1, None).valido());
        assert!(periodo(1, 5, None).valido());
        assert!(periodo(1, 1, Some((840, 960))).valido());
        assert!(!periodo(5, 1, None).valido());
        assert!(!periodo(1, 2, Some((840, 960))).valido());
        assert!(!periodo(1, 1, Some((960, 840))).valido());
        assert!(!periodo(1, 1, Some((840, 840))).valido());
        assert!(!periodo(1, 1, Some((840, 1440))).valido());
    }

    #[test]
    fn solo_cambian_de_estado_las_acciones_permitidas() {
        for estado in [Pendiente, Aprobado, Rechazado, Anulado] {
            assert_eq!(EstadoPermiso::desde_codigo(estado.codigo()), Some(estado));
            for accion in [Aprobar, Rechazar, Anular, Retirar] {
                let esperado = match (estado, accion) {
                    (Pendiente, Aprobar) => Some(Aprobado),
                    (Pendiente, Rechazar) => Some(Rechazado),
                    (Pendiente, Retirar) | (Aprobado, Anular) => Some(Anulado),
                    _ => None,
                };
                assert_eq!(tras(estado, accion), esperado, "{estado:?} {accion:?}");
            }
        }
        assert_eq!(EstadoPermiso::desde_codigo("x"), None);
    }
}
