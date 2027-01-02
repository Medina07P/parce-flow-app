//! Reglas de la reserva en línea.

use crate::Fecha;

pub const DIAS_ADELANTE: i32 = 45;
pub const MAX_CITAS_FUTURAS: i64 = 3;
/// Días en los que un celular puede estar en espera en una barbería.
pub const MAX_DIAS_EN_ESPERA: i32 = 3;

/// Minutos antes de la cita desde los que un cliente ya no puede reservarla.
pub fn anticipacion_valida(minutos: i32) -> bool {
    (0..=1440).contains(&minutos)
}

/// Devuelve el celular en formato E.164. Diez dígitos que empiezan por 3 son de Colombia;
/// otro país se escribe con `+`.
pub fn leer_celular(texto: &str) -> Option<String> {
    let limpio: String = texto
        .chars()
        .filter(|c| !matches!(c, ' ' | '-' | '(' | ')'))
        .collect();
    let (digitos, con_mas) = match limpio.strip_prefix('+') {
        Some(resto) => (resto, true),
        None => (limpio.as_str(), false),
    };
    if !digitos.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if con_mas {
        let cabe = (8..=15).contains(&digitos.len()) && !digitos.starts_with('0');
        cabe.then(|| limpio.clone())
    } else {
        let colombiano = digitos.len() == 10 && digitos.starts_with('3');
        colombiano.then(|| format!("+57{digitos}"))
    }
}

pub fn fecha_reservable(hoy: Fecha, fecha: Fecha) -> bool {
    hoy <= fecha && fecha <= hoy.mas_dias(DIAS_ADELANTE)
}

/// Lo que un barbero puede ofrecer en una fecha.
#[derive(Debug, Clone)]
pub struct Libre {
    /// Minutos de inicio libres.
    pub horas: Vec<u16>,
    /// Citas que ya tiene ese día.
    pub citas: u32,
}

/// Las horas de «Cualquiera»: ordenadas y sin repetir.
pub fn union_de_horas(libres: &[Libre]) -> Vec<u16> {
    let mut horas: Vec<u16> = libres.iter().flat_map(|l| l.horas.clone()).collect();
    horas.sort_unstable();
    horas.dedup();
    horas
}

/// Índices de quienes pueden atender a esa hora; primero el de menos citas (RF-12).
pub fn candidatos(inicio: u16, libres: &[Libre]) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..libres.len())
        .filter(|&i| libres[i].horas.contains(&inicio))
        .collect();
    indices.sort_by_key(|&i| libres[i].citas);
    indices
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_celular_colombiano_se_completa_y_otro_pais_va_con_mas() {
        for escrito in [
            "300 123 4567",
            "300-123-4567",
            "(300) 1234567",
            "+57 300 123 4567",
        ] {
            assert_eq!(
                leer_celular(escrito).as_deref(),
                Some("+573001234567"),
                "{escrito}"
            );
        }
        assert_eq!(
            leer_celular("+1 415 555 2671").as_deref(),
            Some("+14155552671")
        );
        for malo in [
            "",
            "123",
            "6012345678",
            "30012345678",
            "+0123456789",
            "300123456a",
            "57+3001234567",
        ] {
            assert_eq!(leer_celular(malo), None, "{malo}");
        }
    }

    #[test]
    fn se_reserva_desde_hoy_hasta_45_dias() {
        let hoy = Fecha::desde_iso("2026-12-26").unwrap();
        assert!(fecha_reservable(hoy, hoy));
        assert!(fecha_reservable(hoy, hoy.mas_dias(45)));
        assert!(!fecha_reservable(hoy, hoy.mas_dias(46)));
        assert!(!fecha_reservable(hoy, hoy.mas_dias(-1)));
    }

    #[test]
    fn con_cualquiera_se_unen_las_horas_y_va_primero_el_de_menos_citas() {
        let libre = |horas: &[u16], citas| Libre {
            horas: horas.to_vec(),
            citas,
        };
        let libres = [
            libre(&[540, 600], 2),
            libre(&[600, 660], 0),
            libre(&[600], 2),
        ];
        assert_eq!(union_de_horas(&libres), [540, 600, 660]);
        assert_eq!(candidatos(600, &libres), [1, 0, 2]);
        assert_eq!(candidatos(540, &libres), [0]);
        assert!(candidatos(700, &libres).is_empty());
    }

    #[test]
    fn la_anticipacion_va_de_cero_a_un_dia() {
        assert!(anticipacion_valida(0) && anticipacion_valida(1440));
        assert!(!anticipacion_valida(-1) && !anticipacion_valida(1441));
    }
}
