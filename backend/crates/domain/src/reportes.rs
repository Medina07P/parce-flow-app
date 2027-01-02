//! Reportes de ingresos (spec 30): qué días se comparan.

use crate::Fecha;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoPeriodo {
    Semana,
    Mes,
}

/// De `desde` a `hasta`, los dos incluidos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rango {
    pub desde: Fecha,
    pub hasta: Fecha,
}

#[derive(Debug, Clone, Copy)]
pub struct Comparacion {
    /// La semana o el mes entero.
    pub periodo: Rango,
    /// Lo que se suma: en el periodo en curso, hasta hoy.
    pub actual: Rango,
    pub anterior: Rango,
    pub en_curso: bool,
}

fn entero(tipo: TipoPeriodo, fecha: Fecha) -> Rango {
    match tipo {
        TipoPeriodo::Semana => {
            let desde = fecha.mas_dias(-i32::from(fecha.dia_semana()));
            Rango {
                desde,
                hasta: desde.mas_dias(6),
            }
        }
        TipoPeriodo::Mes => {
            let desde = fecha.primero_del_mes();
            Rango {
                desde,
                hasta: desde.mas_un_mes().mas_dias(-1),
            }
        }
    }
}

/// El periodo de `fecha` y contra qué se compara.
pub fn comparacion(tipo: TipoPeriodo, fecha: Fecha, hoy: Fecha) -> Comparacion {
    let periodo = entero(tipo, fecha.min(hoy));
    let mut anterior = entero(tipo, periodo.desde.mas_dias(-1));
    let en_curso = hoy <= periodo.hasta;
    if en_curso {
        let transcurridos = hoy.dias() - periodo.desde.dias();
        anterior.hasta = anterior.hasta.min(anterior.desde.mas_dias(transcurridos));
    }
    Comparacion {
        periodo,
        actual: Rango {
            desde: periodo.desde,
            hasta: periodo.hasta.min(hoy),
        },
        anterior,
        en_curso,
    }
}

/// Porcentaje de más o de menos, redondeado; sin ingresos antes no dice nada.
pub fn variacion(actual: i64, anterior: i64) -> Option<i64> {
    if anterior == 0 {
        return None;
    }
    let cambio = (i128::from(actual) - i128::from(anterior)) * 100;
    let base = i128::from(anterior);
    Some(((2 * cambio + cambio.signum() * base) / (2 * base)) as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(texto: &str) -> Fecha {
        Fecha::desde_iso(texto).unwrap()
    }

    fn r(desde: &str, hasta: &str) -> Rango {
        Rango {
            desde: f(desde),
            hasta: f(hasta),
        }
    }

    #[test]
    fn la_semana_en_curso_se_compara_hasta_el_mismo_dia() {
        // 2026-12-30 es miércoles.
        let c = comparacion(TipoPeriodo::Semana, f("2026-12-30"), f("2026-12-30"));
        assert_eq!(c.periodo, r("2026-12-28", "2027-01-03"));
        assert_eq!(c.actual, r("2026-12-28", "2026-12-30"));
        assert_eq!(c.anterior, r("2026-12-21", "2026-12-23"));
        assert!(c.en_curso);
    }

    #[test]
    fn los_periodos_cerrados_se_comparan_completos() {
        let c = comparacion(TipoPeriodo::Semana, f("2026-12-23"), f("2026-12-30"));
        assert_eq!(c.actual, r("2026-12-21", "2026-12-27"));
        assert_eq!(c.anterior, r("2026-12-14", "2026-12-20"));
        assert!(!c.en_curso);
        let c = comparacion(TipoPeriodo::Mes, f("2027-02-10"), f("2027-04-02"));
        assert_eq!(c.actual, r("2027-02-01", "2027-02-28"));
        assert_eq!(c.anterior, r("2027-01-01", "2027-01-31"));
    }

    #[test]
    fn un_mes_anterior_mas_corto_llega_hasta_su_ultimo_dia() {
        let c = comparacion(TipoPeriodo::Mes, f("2027-03-31"), f("2027-03-31"));
        assert_eq!(c.anterior, r("2027-02-01", "2027-02-28"));
        let c = comparacion(TipoPeriodo::Mes, f("2027-01-05"), f("2027-01-05"));
        assert_eq!(c.anterior, r("2026-12-01", "2026-12-05"));
    }

    #[test]
    fn una_fecha_futura_es_el_periodo_actual() {
        let hoy = f("2026-12-30");
        assert_eq!(
            comparacion(TipoPeriodo::Mes, f("2027-05-01"), hoy).periodo,
            r("2026-12-01", "2026-12-31")
        );
    }

    #[test]
    fn el_porcentaje_se_redondea_y_sin_ingresos_antes_no_hay() {
        assert_eq!(variacion(112_000, 100_000), Some(12));
        assert_eq!(variacion(9, 8), Some(13));
        assert_eq!(variacion(7, 8), Some(-13));
        assert_eq!(variacion(0, 50_000), Some(-100));
        assert_eq!(variacion(50_000, 0), None);
    }
}
