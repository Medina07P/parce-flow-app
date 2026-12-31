//! Reglas de fecha y hora para las citas que anota el equipo (spec 07d, tanda 2, §3 y §4).

use crate::{EstadoCita, Fecha, Periodo};

pub const DIAS_AGENDA: i32 = 365;

/// De hoy a 365 días.
pub fn fecha_agendable(hoy: Fecha, fecha: Fecha) -> bool {
    hoy <= fecha && fecha <= hoy.mas_dias(DIAS_AGENDA)
}

/// Cuánto puede tardar en subir una cita anotada sin conexión (spec 07e).
const DIAS_ATRASO: i32 = 7;

pub fn fecha_atrasada_agendable(hoy: Fecha, fecha: Fecha) -> bool {
    hoy.mas_dias(-DIAS_ATRASO) <= fecha && fecha <= hoy.mas_dias(DIAS_AGENDA)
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

/// Por confirmar o confirmada, que aún no empieza y se cruza con el permiso.
pub fn afectada(
    estado: EstadoCita,
    fecha: Fecha,
    inicio: u16,
    duracion: u16,
    ahora: (Fecha, u16),
    permiso: &Periodo,
) -> bool {
    let en_pie = matches!(estado, EstadoCita::Reservada | EstadoCita::Confirmada);
    let fin = u32::from(inicio) + u32::from(duracion);
    en_pie
        && (fecha, inicio) > ahora
        && permiso.desde <= fecha
        && fecha <= permiso.hasta
        && permiso
            .horas
            .is_none_or(|(desde, hasta)| inicio < hasta && fin > u32::from(desde))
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
    fn lo_atrasado_se_acepta_hasta_siete_dias() {
        let hoy = Fecha::desde_iso("2026-12-26").unwrap();
        for (dias, vale) in [
            (-8, false),
            (-7, true),
            (0, true),
            (365, true),
            (366, false),
        ] {
            assert_eq!(
                fecha_atrasada_agendable(hoy, hoy.mas_dias(dias)),
                vale,
                "{dias}"
            );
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

    const HOY: i32 = 20_000;
    /// Las 11:00 de hoy.
    const AHORA: u16 = 660;

    fn toca(estado: EstadoCita, dia: i32, inicio: u16, horas: Option<(u16, u16)>) -> bool {
        // Permiso de hoy y mañana, o de unas horas de hoy.
        let permiso = Periodo {
            desde: Fecha::desde_dias(HOY),
            hasta: Fecha::desde_dias(HOY + i32::from(horas.is_none())),
            horas,
        };
        let ahora = (Fecha::desde_dias(HOY), AHORA);
        afectada(estado, Fecha::desde_dias(dia), inicio, 30, ahora, &permiso)
    }

    #[test]
    fn solo_las_que_siguen_en_pie() {
        use EstadoCita::*;
        for (estado, sale) in [
            (Reservada, true),
            (Confirmada, true),
            (Completada, false),
            (Cancelada, false),
            (NoAsistio, false),
        ] {
            assert_eq!(toca(estado, HOY, 720, None), sale, "{estado:?}");
        }
    }

    #[test]
    fn solo_las_que_aun_no_empiezan() {
        assert!(!toca(EstadoCita::Confirmada, HOY, AHORA, None));
        assert!(toca(EstadoCita::Confirmada, HOY, AHORA + 1, None));
        assert!(toca(EstadoCita::Confirmada, HOY + 1, 540, None));
    }

    #[test]
    fn solo_las_de_los_dias_del_permiso() {
        assert!(!toca(EstadoCita::Confirmada, HOY + 2, 720, None), "después");
        let manana = Periodo {
            desde: Fecha::desde_dias(HOY + 1),
            hasta: Fecha::desde_dias(HOY + 1),
            horas: None,
        };
        let ahora = (Fecha::desde_dias(HOY), AHORA);
        let hoy = Fecha::desde_dias(HOY);
        assert!(
            !afectada(EstadoCita::Confirmada, hoy, 720, 30, ahora, &manana),
            "antes"
        );
    }

    #[test]
    fn en_un_permiso_por_horas_tiene_que_pisarse() {
        // De 14:00 a 16:00.
        let horas = Some((840, 960));
        let toca = |inicio| toca(EstadoCita::Confirmada, HOY, inicio, horas);
        assert!(!toca(810), "termina justo donde empieza el permiso");
        assert!(toca(811), "se pisa un minuto al comienzo");
        assert!(toca(959), "se pisa un minuto al final");
        assert!(!toca(960), "empieza justo donde termina");
    }
}
