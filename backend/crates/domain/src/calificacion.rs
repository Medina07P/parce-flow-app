//! Reglas de las calificaciones (spec 12b, §2).

use crate::EstadoCita;

pub const PLAZO_CALIFICAR_DIAS: i32 = 30;
pub const MAX_COMENTARIO: usize = 280;
pub const POR_PAGINA_PUBLICA: i64 = 10;
pub const POR_PAGINA_PANEL: i64 = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Calificable {
    Disponible,
    Hecha,
    Vencida,
    No,
}

/// `dias` son los que van desde la fecha de la cita hasta hoy, en la zona de la barbería.
pub fn calificable(estado: EstadoCita, dias: i32, ya: bool, recibe: bool) -> Calificable {
    if estado != EstadoCita::Completada {
        Calificable::No
    } else if ya {
        Calificable::Hecha
    } else if !recibe {
        Calificable::No
    } else if dias > PLAZO_CALIFICAR_DIAS {
        Calificable::Vencida
    } else {
        Calificable::Disponible
    }
}

pub fn estrellas_validas(n: i64) -> bool {
    (1..=5).contains(&n)
}

/// Recortado. `None` si es largo o trae controles distintos del salto de línea.
pub fn leer_comentario(texto: &str) -> Option<String> {
    let limpio = texto.replace("\r\n", "\n");
    crate::leer_texto_local(&limpio, MAX_COMENTARIO)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Calificable::*;
    use EstadoCita::*;

    #[test]
    fn solo_se_califica_lo_atendido_y_dentro_del_plazo() {
        for estado in [Reservada, Confirmada, Cancelada, NoAsistio] {
            assert_eq!(calificable(estado, 0, false, true), No);
            assert_eq!(calificable(estado, 0, true, true), No);
        }
        assert_eq!(calificable(Completada, 0, false, true), Disponible);
        assert_eq!(calificable(Completada, 30, false, true), Disponible);
        assert_eq!(calificable(Completada, 31, false, true), Vencida);
        assert_eq!(calificable(Completada, 90, true, false), Hecha);
        assert_eq!(calificable(Completada, 0, false, false), No);
    }

    #[test]
    fn de_una_a_cinco_estrellas() {
        assert!(estrellas_validas(1) && estrellas_validas(5));
        assert!(!estrellas_validas(0) && !estrellas_validas(6));
    }

    #[test]
    fn el_comentario_se_recorta_y_tiene_tope() {
        assert_eq!(
            leer_comentario("  Bien\r\nhecho "),
            Some("Bien\nhecho".into())
        );
        assert_eq!(leer_comentario(""), Some(String::new()));
        assert!(leer_comentario(&"ñ".repeat(280)).is_some());
        assert_eq!(leer_comentario(&"a".repeat(281)), None);
        assert_eq!(leer_comentario("a\u{7}"), None);
    }
}
