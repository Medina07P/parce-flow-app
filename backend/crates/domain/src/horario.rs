/// Turno de un día. Las horas son minutos desde la medianoche.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Jornada {
    /// De 0 (lunes) a 6 (domingo).
    pub dia: u8,
    pub entrada: u16,
    pub salida: u16,
    pub descanso: Option<(u16, u16)>,
}

impl Jornada {
    fn valida(&self) -> bool {
        self.dia < 7
            && self.entrada < self.salida
            && self.salida < 24 * 60
            && self.descanso.is_none_or(|(desde, hasta)| {
                self.entrada <= desde && desde < hasta && hasta <= self.salida
            })
    }
}

/// Cada jornada válida y ningún día repetido.
pub fn semana_valida(jornadas: &[Jornada]) -> bool {
    jornadas
        .iter()
        .enumerate()
        .all(|(i, j)| j.valida() && jornadas[..i].iter().all(|otra| otra.dia != j.dia))
}

/// Lee `HH:MM` de 00:00 a 23:59.
pub fn leer_hora(texto: &str) -> Option<u16> {
    let formato = texto.len() == 5
        && texto.bytes().enumerate().all(|(i, b)| {
            if i == 2 {
                b == b':'
            } else {
                b.is_ascii_digit()
            }
        });
    if !formato {
        return None;
    }
    let horas: u16 = texto[..2].parse().ok()?;
    let minutos: u16 = texto[3..].parse().ok()?;
    (horas < 24 && minutos < 60).then_some(horas * 60 + minutos)
}

pub fn texto_hora(minutos: u16) -> String {
    format!("{:02}:{:02}", minutos / 60, minutos % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn j(dia: u8, entrada: u16, salida: u16, descanso: Option<(u16, u16)>) -> Jornada {
        Jornada {
            dia,
            entrada,
            salida,
            descanso,
        }
    }

    #[test]
    fn la_hora_va_y_vuelve() {
        for (texto, minutos) in [("00:00", 0), ("09:30", 570), ("23:59", 1439)] {
            assert_eq!(leer_hora(texto), Some(minutos));
            assert_eq!(texto_hora(minutos), texto);
        }
        for texto in ["24:00", "9:00", "09:60", "09-00", "+9:00", "09:00:00", ""] {
            assert_eq!(leer_hora(texto), None, "{texto}");
        }
    }

    #[test]
    fn una_semana_sin_repetidos_y_con_horas_en_orden() {
        assert!(semana_valida(&[]));
        assert!(semana_valida(&[
            j(0, 540, 1140, Some((780, 840))),
            j(6, 480, 1080, None)
        ]));
        for mala in [
            j(7, 540, 1140, None),
            j(0, 540, 540, None),
            j(0, 540, 480, None),
            j(0, 540, 1440, None),
            j(0, 540, 1140, Some((500, 840))),
            j(0, 540, 1140, Some((780, 1200))),
            j(0, 540, 1140, Some((840, 780))),
        ] {
            assert!(!semana_valida(&[mala]), "{mala:?}");
        }
        assert!(!semana_valida(&[
            j(1, 540, 600, None),
            j(1, 700, 800, None)
        ]));
    }
}
