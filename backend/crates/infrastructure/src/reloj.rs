use application::Reloj;
use domain::Fecha;
use jiff::{Timestamp, civil::date, tz::TimeZone};

pub struct RelojSistema;

impl Reloj for RelojSistema {
    fn zona_valida(&self, zona_horaria: &str) -> bool {
        TimeZone::get(zona_horaria).is_ok()
    }

    fn hoy(&self, zona_horaria: &str) -> Fecha {
        fecha_en(Timestamp::now(), zona_horaria)
    }
}

/// Una zona desconocida se trata como UTC.
fn fecha_en(instante: Timestamp, zona_horaria: &str) -> Fecha {
    let zona = TimeZone::get(zona_horaria).unwrap_or(TimeZone::UTC);
    let dia = zona.to_datetime(instante).date();
    let desde_1970 = date(1970, 1, 1)
        .until(dia)
        .expect("la diferencia entre dos fechas válidas cabe en un periodo");
    Fecha::desde_dias(desde_1970.get_days())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_dia_depende_de_la_zona_horaria() {
        let instante: Timestamp = "2026-12-26T03:00:00Z".parse().unwrap();
        let utc = fecha_en(instante, "UTC").dias();
        assert_eq!(fecha_en(instante, "America/Bogota").dias(), utc - 1);
        assert_eq!(fecha_en(instante, "no/existe").dias(), utc);
    }
}
