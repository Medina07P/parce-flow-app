//! La ficha de un cliente (spec 08a).

use crate::{EstadoCita, Fecha};

pub const MAX_NOTA: usize = 300;

/// La nota sin espacios de sobra; `None` si es demasiado larga.
pub fn leer_nota(texto: &str) -> Option<String> {
    let limpio = texto.trim();
    (limpio.chars().count() <= MAX_NOTA).then(|| limpio.to_owned())
}

pub struct Visita<'a> {
    pub estado: EstadoCita,
    pub barbero: &'a str,
    pub servicio: &'a str,
    pub fecha: Fecha,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResumenCliente {
    pub barbero: Option<String>,
    pub servicio: Option<String>,
    pub ultima_visita: Option<Fecha>,
    pub inasistencias: u32,
}

/// `visitas` va de la más reciente a la más antigua.
pub fn resumir(visitas: &[Visita]) -> ResumenCliente {
    let atendidas: Vec<&Visita> = visitas
        .iter()
        .filter(|v| v.estado == EstadoCita::Completada)
        .collect();
    ResumenCliente {
        barbero: frecuente(atendidas.iter().map(|v| v.barbero)),
        servicio: frecuente(atendidas.iter().map(|v| v.servicio)),
        ultima_visita: atendidas.first().map(|v| v.fecha),
        inasistencias: visitas
            .iter()
            .filter(|v| v.estado == EstadoCita::NoAsistio)
            .count() as u32,
    }
}

/// El más repetido; en empate, el que apareció primero, que es el más reciente.
fn frecuente<'a>(nombres: impl Iterator<Item = &'a str>) -> Option<String> {
    let mut cuenta: Vec<(&str, u32)> = Vec::new();
    for nombre in nombres {
        match cuenta.iter_mut().find(|(n, _)| *n == nombre) {
            Some((_, veces)) => *veces += 1,
            None => cuenta.push((nombre, 1)),
        }
    }
    let mayor = cuenta.iter().map(|(_, v)| *v).max()?;
    cuenta
        .iter()
        .find(|(_, v)| *v == mayor)
        .map(|(n, _)| (*n).to_owned())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn visita<'a>(estado: EstadoCita, barbero: &'a str, dia: &str) -> Visita<'a> {
        Visita {
            estado,
            barbero,
            servicio: "Corte",
            fecha: Fecha::desde_iso(dia).unwrap(),
        }
    }

    #[test]
    fn la_nota_se_recorta_y_tiene_limite() {
        assert_eq!(leer_nota("  tijera  ").as_deref(), Some("tijera"));
        assert_eq!(leer_nota("   ").as_deref(), Some(""));
        assert!(leer_nota(&"ñ".repeat(300)).is_some());
        assert!(leer_nota(&"a".repeat(301)).is_none());
    }

    #[test]
    fn solo_las_atendidas_cuentan_como_visita() {
        use EstadoCita::{Completada, NoAsistio};
        let resumen = resumir(&[
            visita(NoAsistio, "Mateo", "2026-12-20"),
            visita(Completada, "Santiago", "2026-12-12"),
            visita(Completada, "Mateo", "2026-11-12"),
        ]);
        assert_eq!(resumen.barbero.as_deref(), Some("Santiago"));
        assert_eq!(resumen.ultima_visita, Fecha::desde_iso("2026-12-12"));
        assert_eq!(resumen.inasistencias, 1);
    }

    #[test]
    fn sin_atendidas_no_hay_resumen() {
        assert_eq!(resumir(&[]), ResumenCliente::default());
    }
}
