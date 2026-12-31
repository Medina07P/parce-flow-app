//! Cuándo se puede contactar a un cliente (Ley 2300 de 2023): hora de Colombia, sin
//! domingos ni festivos.

use crate::Fecha;

const COLOMBIA: i64 = -5 * 3600;

/// Domingo de Pascua (algoritmo gregoriano anónimo).
fn pascua(ano: i32) -> Option<Fecha> {
    let (a, b, c) = (ano % 19, ano / 100, ano % 100);
    let (d, e) = (b / 4, b % 4);
    let g = (b - (b + 8) / 25 + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let l = (32 + 2 * e + 2 * (c / 4) - h - c % 4) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let n = h + l - 7 * m + 114;
    Fecha::desde_iso(&format!("{ano:04}-{:02}-{:02}", n / 31, n % 31 + 1))
}

/// 0 es lunes; el día 0 (1970-01-01) fue jueves.
fn dia_de_semana(fecha: Fecha) -> i32 {
    (fecha.dias() + 3).rem_euclid(7)
}

fn es_festivo(fecha: Fecha) -> bool {
    const FIJOS: [&str; 6] = ["01-01", "05-01", "07-20", "08-07", "12-08", "12-25"];
    // Ley Emiliani: se corren al lunes.
    const AL_LUNES: [&str; 7] = [
        "01-06", "03-19", "06-29", "08-15", "10-12", "11-01", "11-11",
    ];
    let iso = fecha.to_string();
    let Ok(ano) = iso[..4].parse::<i32>() else {
        return false;
    };
    let movido = |texto: &&str| {
        Fecha::desde_iso(&format!("{ano:04}-{texto}"))
            .is_some_and(|f| f.mas_dias((7 - dia_de_semana(f)) % 7) == fecha)
    };
    FIJOS.contains(&&iso[5..])
        || AL_LUNES.iter().any(movido)
        || pascua(ano).is_some_and(|p| [-3, -2, 43, 64, 71].iter().any(|n| p.mas_dias(*n) == fecha))
}

/// Segundos del día en que se puede escribir.
fn franja(fecha: Fecha) -> Option<(i64, i64)> {
    if es_festivo(fecha) {
        return None;
    }
    match dia_de_semana(fecha) {
        0..=4 => Some((7 * 3600, 19 * 3600)),
        5 => Some((8 * 3600, 15 * 3600)),
        _ => None,
    }
}

/// `ahora` si ya se puede; si no, el comienzo de la siguiente franja.
pub fn siguiente_hora_de_contacto(ahora: i64) -> i64 {
    let local = ahora + COLOMBIA;
    let hoy = local.div_euclid(86_400);
    // Nunca hay más de unos pocos días seguidos sin franja.
    for dia in hoy..hoy + 10 {
        let Some(fecha) = i32::try_from(dia).ok().map(Fecha::desde_dias) else {
            break;
        };
        let Some((abre, cierra)) = franja(fecha) else {
            continue;
        };
        let pasado = if dia == hoy { local - dia * 86_400 } else { 0 };
        if pasado < cierra {
            return dia * 86_400 + pasado.max(abre) - COLOMBIA;
        }
    }
    ahora
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Segundos UTC de una hora de Colombia.
    fn en(fecha: &str, hora: i64, minuto: i64) -> i64 {
        i64::from(Fecha::desde_iso(fecha).unwrap().dias()) * 86_400
            + hora * 3600
            + minuto * 60
            + 5 * 3600
    }

    #[test]
    fn dentro_del_horario_es_ya() {
        for ahora in [
            en("2027-01-04", 10, 0),
            en("2027-01-04", 7, 0),
            en("2027-01-02", 14, 59),
        ] {
            assert_eq!(siguiente_hora_de_contacto(ahora), ahora);
        }
    }

    #[test]
    fn fuera_del_horario_espera() {
        let casos = [
            (en("2027-01-04", 6, 0), en("2027-01-04", 7, 0)),
            (en("2027-01-04", 19, 0), en("2027-01-05", 7, 0)),
            (en("2027-01-02", 7, 0), en("2027-01-02", 8, 0)),
            // Sábado por la tarde: el domingo no cuenta.
            (en("2027-01-02", 15, 0), en("2027-01-04", 7, 0)),
            (en("2027-01-08", 20, 0), en("2027-01-09", 8, 0)),
            // El lunes 11 es festivo (Reyes).
            (en("2027-01-09", 15, 0), en("2027-01-12", 7, 0)),
        ];
        for (ahora, esperado) in casos {
            assert_eq!(siguiente_hora_de_contacto(ahora), esperado);
        }
    }

    #[test]
    fn los_festivos_de_2027() {
        let festivos = [
            "2027-01-01",
            "2027-01-11",
            "2027-03-22",
            "2027-03-25",
            "2027-03-26",
            "2027-05-01",
            "2027-05-10",
            "2027-05-31",
            "2027-06-07",
            "2027-07-05",
            "2027-07-20",
            "2027-08-07",
            "2027-08-16",
            "2027-10-18",
            "2027-11-01",
            "2027-11-15",
            "2027-12-08",
            "2027-12-25",
        ];
        let primero = Fecha::desde_iso("2027-01-01").unwrap();
        let hallados: Vec<String> = (0..365)
            .map(|n| primero.mas_dias(n))
            .filter(|f| es_festivo(*f))
            .map(|f| f.to_string())
            .collect();
        assert_eq!(hallados, festivos);
    }
}
