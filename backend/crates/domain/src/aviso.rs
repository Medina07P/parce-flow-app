//! Los avisos push (spec 12c): cuándo sale el recordatorio y cómo se dice.

use crate::Fecha;

/// Cloud Tasks llega hasta 30 días; uno de margen.
pub const MAX_DIAS_TAREA: i64 = 29;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Programado {
    /// Segundos UTC.
    pub cuando: i64,
    /// Todavía es pronto para avisar: solo para volver a programar.
    pub revisar: bool,
}

/// `None` si la hora del recordatorio ya pasó.
pub fn programar_recordatorio(inicio: i64, plazo_h: i32, ahora: i64) -> Option<Programado> {
    // Una hora antes de que venza el plazo para cancelar.
    let envio = inicio - (i64::from(plazo_h) + 1) * 3600;
    let tope = ahora + MAX_DIAS_TAREA * 86_400;
    (envio > ahora).then(|| Programado {
        cuando: envio.min(tope),
        revisar: envio > tope,
    })
}

/// «viernes 2 de enero, 3:00 p. m.»
pub fn cuando_en_palabras(fecha: Fecha, minuto: u16) -> String {
    // El día 0 (1970-01-01) fue jueves.
    const DIAS: [&str; 7] = [
        "jueves",
        "viernes",
        "sábado",
        "domingo",
        "lunes",
        "martes",
        "miércoles",
    ];
    const MESES: [&str; 12] = [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ];
    let iso = fecha.to_string();
    let semana = DIAS[fecha.dias().rem_euclid(7) as usize];
    let mes = MESES[iso[5..7].parse::<usize>().unwrap_or(1) - 1];
    let dia = iso[8..].trim_start_matches('0');
    let (h, m) = (minuto / 60, minuto % 60);
    let hora = if h % 12 == 0 { 12 } else { h % 12 };
    let franja = if h < 12 { "a. m." } else { "p. m." };
    format!("{semana} {dia} de {mes}, {hora}:{m:02} {franja}")
}

/// Forma de un token de Firebase Messaging.
pub fn token_valido(token: &str) -> bool {
    (20..=4096).contains(&token.len())
        && token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b':'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sale_una_hora_antes_del_plazo() {
        let p = programar_recordatorio(100_000, 2, 0).unwrap();
        assert_eq!((p.cuando, p.revisar), (100_000 - 3 * 3600, false));
        assert_eq!(
            programar_recordatorio(100_000, 0, 0).unwrap().cuando,
            100_000 - 3600
        );
    }

    #[test]
    fn si_la_hora_ya_paso_no_se_programa() {
        assert!(programar_recordatorio(3 * 3600, 2, 0).is_none());
        assert!(programar_recordatorio(3 * 3600 + 1, 2, 0).is_some());
    }

    #[test]
    fn a_mas_de_29_dias_se_programa_para_revisar() {
        let p = programar_recordatorio(60 * 86_400, 2, 1000).unwrap();
        assert_eq!((p.cuando, p.revisar), (1000 + 29 * 86_400, true));
    }

    #[test]
    fn la_fecha_en_palabras() {
        let f = Fecha::desde_iso("2027-01-01").unwrap();
        assert_eq!(cuando_en_palabras(f, 900), "viernes 1 de enero, 3:00 p. m.");
        assert_eq!(cuando_en_palabras(f, 0), "viernes 1 de enero, 12:00 a. m.");
        assert_eq!(
            cuando_en_palabras(f, 725),
            "viernes 1 de enero, 12:05 p. m."
        );
    }

    #[test]
    fn solo_los_tokens_con_forma_de_token() {
        assert!(token_valido("abcDEF0123456789-_:xyz"));
        assert!(!token_valido("corto"));
        assert!(!token_valido("con espacios dentro de él y largo"));
        assert!(!token_valido(&"a".repeat(4097)));
        assert!(token_valido(&"a".repeat(4096)));
    }
}
