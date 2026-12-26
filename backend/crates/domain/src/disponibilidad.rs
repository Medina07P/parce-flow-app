use crate::{Fecha, Jornada, Periodo};

/// Lo que hace falta para saber qué horas puede tomar un cliente con un barbero.
pub struct Consulta<'a> {
    pub fecha: Fecha,
    pub jornadas: &'a [Jornada],
    /// Solo los aprobados que afectan a ese barbero.
    pub permisos: &'a [Periodo],
    pub ocupados: &'a [(u16, u16)],
    pub duracion: u16,
    pub intervalo: u16,
    /// Fecha y minuto actuales en la zona de la barbería.
    pub ahora: (Fecha, u16),
}

/// Minutos de inicio en los que el servicio completo cabe (RF-11).
pub fn franjas_libres(c: &Consulta) -> Vec<u16> {
    let (hoy, minuto) = c.ahora;
    if c.fecha < hoy || c.intervalo == 0 || c.duracion == 0 {
        return Vec::new();
    }
    let dia = c.fecha.dia_semana();
    let Some(jornada) = c.jornadas.iter().find(|j| j.dia == dia) else {
        return Vec::new();
    };
    let mut cerrados = c.ocupados.to_vec();
    for p in c.permisos {
        if p.desde <= c.fecha && c.fecha <= p.hasta {
            match p.horas {
                Some(horas) => cerrados.push(horas),
                None => return Vec::new(),
            }
        }
    }
    let tramos = match jornada.descanso {
        Some((desde, hasta)) => [(jornada.entrada, desde), (hasta, jornada.salida)],
        None => [(jornada.entrada, jornada.salida), (0, 0)],
    };
    tramos
        .into_iter()
        .flat_map(|(desde, hasta)| {
            (desde..hasta)
                .step_by(usize::from(c.intervalo))
                .filter(move |inicio| inicio.saturating_add(c.duracion) <= hasta)
        })
        .filter(|&inicio| c.fecha > hoy || inicio > minuto)
        .filter(|&inicio| {
            let fin = inicio + c.duracion;
            cerrados.iter().all(|&(a, b)| fin <= a || inicio >= b)
        })
        .collect()
}

/// Tramos en que se trabaja ese día: la jornada sin el descanso ni los permisos aprobados.
pub fn turnos(jornadas: &[Jornada], permisos: &[Periodo], fecha: Fecha) -> Vec<(u16, u16)> {
    let dia = fecha.dia_semana();
    let Some(jornada) = jornadas.iter().find(|j| j.dia == dia) else {
        return Vec::new();
    };
    let mut tramos = match jornada.descanso {
        Some((desde, hasta)) => vec![(jornada.entrada, desde), (hasta, jornada.salida)],
        None => vec![(jornada.entrada, jornada.salida)],
    };
    for p in permisos {
        if p.desde <= fecha && fecha <= p.hasta {
            let Some((a, b)) = p.horas else {
                return Vec::new();
            };
            tramos = tramos
                .into_iter()
                .flat_map(|(desde, hasta)| [(desde, hasta.min(a)), (desde.max(b), hasta)])
                .filter(|(desde, hasta)| desde < hasta)
                .collect();
        }
    }
    tramos
}

#[cfg(test)]
mod tests {
    use super::*;

    // 2026-12-28 es lunes.
    fn lunes() -> Fecha {
        Fecha::desde_iso("2026-12-28").unwrap()
    }

    /// Lunes de 9 a 12, con descanso de 10 a 10:30.
    const JORNADA: [Jornada; 1] = [Jornada {
        dia: 0,
        entrada: 540,
        salida: 720,
        descanso: Some((600, 630)),
    }];

    fn consulta<'a>(permisos: &'a [Periodo], ocupados: &'a [(u16, u16)]) -> Consulta<'a> {
        Consulta {
            fecha: lunes(),
            jornadas: &JORNADA,
            permisos,
            ocupados,
            duracion: 30,
            intervalo: 30,
            ahora: (lunes().mas_dias(-1), 0),
        }
    }

    #[test]
    fn cuenta_desde_la_entrada_y_desde_el_fin_del_descanso() {
        let libres = franjas_libres(&consulta(&[], &[]));
        assert_eq!(libres, [540, 570, 630, 660, 690]);
        let largas = Consulta {
            duracion: 45,
            ..consulta(&[], &[])
        };
        // 9:00 cabe; 9:30 pisaría el descanso; 11:30 se pasa de la salida.
        assert_eq!(franjas_libres(&largas), [540, 630, 660]);
    }

    #[test]
    fn no_toca_permisos_ni_ocupados() {
        let horas = [Periodo {
            desde: lunes(),
            hasta: lunes(),
            horas: Some((660, 690)),
        }];
        assert_eq!(franjas_libres(&consulta(&horas, &[])), [540, 570, 630, 690]);
        assert_eq!(
            franjas_libres(&consulta(&[], &[(545, 575)])),
            [630, 660, 690]
        );
        let dias = [Periodo {
            desde: lunes().mas_dias(-3),
            hasta: lunes(),
            horas: None,
        }];
        assert!(franjas_libres(&consulta(&dias, &[])).is_empty());
        let otro = [Periodo {
            desde: lunes().mas_dias(1),
            hasta: lunes().mas_dias(1),
            horas: None,
        }];
        assert_eq!(franjas_libres(&consulta(&otro, &[])).len(), 5);
    }

    #[test]
    fn el_dia_sin_jornada_y_el_pasado_no_ofrecen_nada() {
        let martes = Consulta {
            fecha: lunes().mas_dias(1),
            ..consulta(&[], &[])
        };
        assert!(franjas_libres(&martes).is_empty());
        let pasado = Consulta {
            ahora: (lunes().mas_dias(1), 0),
            ..consulta(&[], &[])
        };
        assert!(franjas_libres(&pasado).is_empty());
        let hoy = Consulta {
            ahora: (lunes(), 630),
            ..consulta(&[], &[])
        };
        assert_eq!(franjas_libres(&hoy), [660, 690]);
    }

    #[test]
    fn un_intervalo_o_duracion_en_cero_no_ofrece_nada() {
        let sin_intervalo = Consulta {
            intervalo: 0,
            ..consulta(&[], &[])
        };
        assert!(franjas_libres(&sin_intervalo).is_empty());
        let sin_duracion = Consulta {
            duracion: 0,
            ..consulta(&[], &[])
        };
        assert!(franjas_libres(&sin_duracion).is_empty());
    }

    #[test]
    fn los_turnos_quitan_el_descanso_y_los_permisos() {
        let turnos_de = |fecha, permisos: &[Periodo]| turnos(&JORNADA, permisos, fecha);
        assert_eq!(turnos_de(lunes(), &[]), [(540, 600), (630, 720)]);
        assert!(turnos_de(lunes().mas_dias(1), &[]).is_empty());
        let permiso = |horas| Periodo {
            desde: lunes(),
            hasta: lunes(),
            horas,
        };
        assert!(turnos_de(lunes(), &[permiso(None)]).is_empty());
        // Parte un tramo en dos, y recorta los que solo toca.
        assert_eq!(
            turnos_de(lunes(), &[permiso(Some((660, 690)))]),
            [(540, 600), (630, 660), (690, 720)]
        );
        assert_eq!(
            turnos_de(lunes(), &[permiso(Some((570, 645)))]),
            [(540, 570), (645, 720)]
        );
    }
}
