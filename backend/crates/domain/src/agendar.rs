//! Reglas de fecha y hora para las citas que anota el equipo (spec 07d, tanda 2, §4).

use crate::Fecha;

pub const DIAS_AGENDA: i32 = 365;

/// De hoy a 365 días.
pub fn fecha_agendable(hoy: Fecha, fecha: Fecha) -> bool {
    hoy <= fecha && fecha <= hoy.mas_dias(DIAS_AGENDA)
}

/// Múltiplo de 5 y la cita termina el mismo día.
pub fn hora_agendable(inicio: u16, duracion: u16) -> bool {
    inicio.is_multiple_of(5) && u32::from(inicio) + u32::from(duracion) <= 1440
}

/// La cita cabe entera en uno de los turnos (sin descanso ni permisos aprobados).
pub fn en_horario(turnos: &[(u16, u16)], inicio: u16, duracion: u16) -> bool {
    let fin = u32::from(inicio) + u32::from(duracion);
    turnos
        .iter()
        .any(|&(desde, hasta)| desde <= inicio && fin <= u32::from(hasta))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn se_agenda_de_hoy_a_un_ano() {
        let hoy = Fecha::desde_iso("2026-12-26").unwrap();
        for (dias, vale) in [(-1, false), (0, true), (365, true), (366, false)] {
            assert_eq!(fecha_agendable(hoy, hoy.mas_dias(dias)), vale, "{dias}");
        }
    }

    #[test]
    fn la_hora_va_de_cinco_en_cinco_y_termina_el_mismo_dia() {
        assert!(hora_agendable(540, 30));
        assert!(!hora_agendable(543, 30), "9:03");
        assert!(!hora_agendable(1420, 30), "23:40 más media hora");
        assert!(hora_agendable(1410, 30), "termina justo a medianoche");
        assert!(!hora_agendable(u16::MAX, 30), "no desborda");
    }

    #[test]
    fn la_cita_cabe_entera_en_un_turno() {
        // De 9 a 12 y de 14 a 19.
        let turnos = [(540, 720), (840, 1140)];
        assert!(en_horario(&turnos, 540, 30));
        assert!(en_horario(&turnos, 690, 30), "justo al final del turno");
        assert!(!en_horario(&turnos, 700, 30), "atraviesa el descanso");
        assert!(!en_horario(&turnos, 535, 30), "antes de entrar");
        assert!(!en_horario(&[], 540, 30), "ese día no trabaja");
    }
}
