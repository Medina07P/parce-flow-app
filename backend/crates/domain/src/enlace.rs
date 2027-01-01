//! Lo que se puede hacer desde el enlace de una cita (spec 07f, §3).

use crate::{EstadoCita, Fecha};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Respuesta {
    Aplicar,
    /// Ya estaba hecho: se responde bien sin tocar nada.
    Repetida,
    PlazoVencido,
    NoValida,
}

fn en_pie(estado: EstadoCita) -> bool {
    matches!(estado, EstadoCita::Reservada | EstadoCita::Confirmada)
}

pub fn confirmar_asistencia(estado: EstadoCita, asiste: bool, pasada: bool) -> Respuesta {
    if en_pie(estado) && asiste {
        Respuesta::Repetida
    } else if en_pie(estado) && !pasada {
        Respuesta::Aplicar
    } else {
        Respuesta::NoValida
    }
}

pub fn cancelar_desde_enlace(estado: EstadoCita, pasada: bool, en_plazo: bool) -> Respuesta {
    if estado == EstadoCita::Cancelada {
        Respuesta::Repetida
    } else if !en_pie(estado) || pasada {
        Respuesta::NoValida
    } else if en_plazo {
        Respuesta::Aplicar
    } else {
        Respuesta::PlazoVencido
    }
}

/// `misma` es que ya está en la hora y con el barbero pedidos.
pub fn cambiar_desde_enlace(
    estado: EstadoCita,
    pasada: bool,
    en_plazo: bool,
    misma: bool,
) -> Respuesta {
    if !en_pie(estado) || pasada {
        Respuesta::NoValida
    } else if misma {
        Respuesta::Repetida
    } else if en_plazo {
        Respuesta::Aplicar
    } else {
        Respuesta::PlazoVencido
    }
}

/// El momento que queda `minutos` antes de ese. Sirve para decirlo, no para decidir.
pub fn antes_de(fecha: Fecha, minuto: u16, minutos: u32) -> (Fecha, u16) {
    let total = i64::from(fecha.dias()) * 1440 + i64::from(minuto) - i64::from(minutos);
    (
        Fecha::desde_dias(total.div_euclid(1440) as i32),
        total.rem_euclid(1440) as u16,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use EstadoCita::*;
    use Respuesta::*;

    #[test]
    fn se_confirma_una_cita_en_pie_que_no_ha_pasado() {
        for estado in [Reservada, Confirmada] {
            assert_eq!(confirmar_asistencia(estado, false, false), Aplicar);
            assert_eq!(confirmar_asistencia(estado, false, true), NoValida);
            assert_eq!(confirmar_asistencia(estado, true, true), Repetida);
        }
        for estado in [Cancelada, Completada, NoAsistio] {
            assert_eq!(confirmar_asistencia(estado, false, false), NoValida);
        }
    }

    #[test]
    fn se_cancela_dentro_del_plazo_y_repetir_no_falla() {
        for estado in [Reservada, Confirmada] {
            assert_eq!(cancelar_desde_enlace(estado, false, true), Aplicar);
            assert_eq!(cancelar_desde_enlace(estado, false, false), PlazoVencido);
            assert_eq!(cancelar_desde_enlace(estado, true, false), NoValida);
        }
        assert_eq!(cancelar_desde_enlace(Cancelada, true, false), Repetida);
        for estado in [Completada, NoAsistio] {
            assert_eq!(cancelar_desde_enlace(estado, false, true), NoValida);
        }
    }

    #[test]
    fn se_cambia_la_hora_en_pie_y_dentro_del_plazo() {
        for estado in [Reservada, Confirmada] {
            assert_eq!(cambiar_desde_enlace(estado, false, true, false), Aplicar);
            assert_eq!(
                cambiar_desde_enlace(estado, false, false, false),
                PlazoVencido
            );
            assert_eq!(cambiar_desde_enlace(estado, false, false, true), Repetida);
            assert_eq!(cambiar_desde_enlace(estado, true, true, false), NoValida);
        }
        for estado in [Cancelada, Completada, NoAsistio] {
            assert_eq!(cambiar_desde_enlace(estado, false, true, true), NoValida);
        }
    }

    #[test]
    fn el_plazo_puede_caer_el_dia_anterior() {
        let dia = |f| Fecha::desde_iso(f).unwrap();
        assert_eq!(
            antes_de(dia("2026-12-29"), 900, 120),
            (dia("2026-12-29"), 780)
        );
        assert_eq!(
            antes_de(dia("2026-12-29"), 60, 120),
            (dia("2026-12-28"), 1380)
        );
        assert_eq!(
            antes_de(dia("2027-01-01"), 540, 2880),
            (dia("2026-12-30"), 540)
        );
        assert_eq!(
            antes_de(dia("2026-12-29"), 540, 0),
            (dia("2026-12-29"), 540)
        );
    }
}
