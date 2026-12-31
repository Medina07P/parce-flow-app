//! Varios servicios en una cita (spec 21, §4).

pub const MAX_SERVICIOS: usize = 4;
/// El mismo tope que un servicio solo.
const MAX_MINUTOS: u16 = 480;

/// De 1 a 4, sin repetir.
pub fn servicios_elegidos_validos<T: PartialEq>(elegidos: &[T]) -> bool {
    (1..=MAX_SERVICIOS).contains(&elegidos.len())
        && elegidos
            .iter()
            .enumerate()
            .all(|(i, e)| !elegidos[..i].contains(e))
}

/// Duración y precio de la cita. `None` si no hay ninguno o no caben en 480 minutos.
pub fn total_de_servicios(partes: &[(u16, i64)]) -> Option<(u16, i64)> {
    let mut duracion: u16 = 0;
    let mut precio: i64 = 0;
    for &(minutos, valor) in partes {
        duracion = duracion.checked_add(minutos)?;
        precio = precio.checked_add(valor)?;
    }
    (!partes.is_empty() && duracion <= MAX_MINUTOS).then_some((duracion, precio))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn de_uno_a_cuatro_sin_repetir() {
        assert!(!servicios_elegidos_validos::<u8>(&[]));
        assert!(servicios_elegidos_validos(&[1]));
        assert!(servicios_elegidos_validos(&[1, 2, 3, 4]));
        assert!(!servicios_elegidos_validos(&[1, 2, 3, 4, 5]));
        assert!(!servicios_elegidos_validos(&[1, 2, 1]));
    }

    #[test]
    fn el_total_suma_y_no_pasa_de_ocho_horas() {
        assert_eq!(
            total_de_servicios(&[(30, 20_000), (15, 10_000)]),
            Some((45, 30_000))
        );
        assert_eq!(total_de_servicios(&[(240, 1), (240, 1)]), Some((480, 2)));
        assert_eq!(total_de_servicios(&[(240, 1), (245, 1)]), None);
        assert_eq!(total_de_servicios(&[]), None);
        assert_eq!(
            total_de_servicios(&[(u16::MAX, 1), (5, 1)]),
            None,
            "no desborda"
        );
    }
}
