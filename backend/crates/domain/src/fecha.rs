use std::fmt;

/// Día del calendario, contado desde el 1 de enero de 1970.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fecha(i32);

/// Conversión de días a año, mes y día (algoritmo de Howard Hinnant).
fn civil_de_dias(dias: i32) -> (i32, u32, u32) {
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i32::from(mes <= 2), mes, dia)
}

fn dias_de_civil(anio: i32, mes: u32, dia: u32) -> i32 {
    let anio = anio - i32::from(mes <= 2);
    let era = anio.div_euclid(400);
    let yoe = anio.rem_euclid(400);
    let mp = (mes as i32 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + dia as i32 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn dias_del_mes(anio: i32, mes: u32) -> u32 {
    match mes {
        2 if anio % 4 == 0 && (anio % 100 != 0 || anio % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Fecha {
    pub fn desde_dias(dias: i32) -> Self {
        Self(dias)
    }

    pub fn dias(self) -> i32 {
        self.0
    }

    /// Lee `AAAA-MM-DD`; una fecha que no existe no se puede construir.
    pub fn desde_iso(texto: &str) -> Option<Self> {
        let formato = texto.len() == 10
            && texto.bytes().enumerate().all(|(i, b)| match i {
                4 | 7 => b == b'-',
                _ => b.is_ascii_digit(),
            });
        if !formato {
            return None;
        }
        let anio: i32 = texto[..4].parse().ok()?;
        let mes: u32 = texto[5..7].parse().ok()?;
        let dia: u32 = texto[8..].parse().ok()?;
        let existe = (1..=12).contains(&mes) && (1..=dias_del_mes(anio, mes)).contains(&dia);
        existe.then(|| Self(dias_de_civil(anio, mes, dia)))
    }

    pub fn mas_dias(self, dias: i32) -> Self {
        Self(self.0 + dias)
    }

    /// De 0 (lunes) a 6 (domingo). El 1 de enero de 1970 fue jueves.
    pub fn dia_semana(self) -> u8 {
        (self.0 + 3).rem_euclid(7) as u8
    }

    pub fn primero_del_mes(self) -> Self {
        let (anio, mes, _) = civil_de_dias(self.0);
        Self(dias_de_civil(anio, mes, 1))
    }

    /// El mismo día del mes siguiente, o el último si ese mes es más corto.
    pub fn mas_un_mes(self) -> Self {
        let (anio, mes, dia) = civil_de_dias(self.0);
        let (anio, mes) = if mes == 12 {
            (anio + 1, 1)
        } else {
            (anio, mes + 1)
        };
        Self(dias_de_civil(anio, mes, dia.min(dias_del_mes(anio, mes))))
    }
}

impl fmt::Display for Fecha {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (anio, mes, dia) = civil_de_dias(self.0);
        write!(f, "{anio:04}-{mes:02}-{dia:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(texto: &str) -> Fecha {
        Fecha::desde_iso(texto).unwrap()
    }

    #[test]
    fn el_texto_iso_va_y_vuelve() {
        assert_eq!(f("1970-01-01").dias(), 0);
        for texto in ["1969-12-31", "2000-02-29", "2026-12-26", "2028-02-29"] {
            assert_eq!(f(texto).to_string(), texto);
        }
        assert_eq!(f("2026-12-31").mas_dias(1), f("2027-01-01"));
    }

    #[test]
    fn sabe_el_dia_de_la_semana() {
        assert_eq!(f("1970-01-01").dia_semana(), 3);
        assert_eq!(f("2026-12-28").dia_semana(), 0);
        assert_eq!(f("2027-01-03").dia_semana(), 6);
        assert_eq!(f("1969-12-31").dia_semana(), 2);
    }

    #[test]
    fn rechaza_fechas_que_no_existen_o_mal_escritas() {
        for texto in [
            "2027-02-29",
            "2027-13-01",
            "2027-00-10",
            "2027-04-31",
            "2027-1-01",
            "27-01-2027",
            "2027/01/01",
            "",
        ] {
            assert_eq!(Fecha::desde_iso(texto), None, "{texto}");
        }
    }

    #[test]
    fn un_mes_despues_respeta_el_largo_del_mes() {
        for (desde, hasta) in [
            ("2027-01-18", "2027-02-18"),
            ("2027-01-31", "2027-02-28"),
            ("2028-01-31", "2028-02-29"),
            ("2027-03-31", "2027-04-30"),
            ("2026-12-15", "2027-01-15"),
        ] {
            assert_eq!(f(desde).mas_un_mes(), f(hasta), "{desde}");
        }
    }
}
