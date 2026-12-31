use application::Reloj;
use domain::Fecha;
use jiff::{SignedDuration, Timestamp, civil::date, tz::TimeZone};

pub struct RelojSistema;

impl Reloj for RelojSistema {
    fn zona_valida(&self, zona_horaria: &str) -> bool {
        TimeZone::get(zona_horaria).is_ok()
    }

    fn hoy(&self, zona_horaria: &str) -> Fecha {
        fecha_en(Timestamp::now(), zona_horaria)
    }

    fn ahora(&self, zona_horaria: &str, adelanto_min: i32) -> (Fecha, u16) {
        momento_en(Timestamp::now(), adelanto_min, zona_horaria)
    }
}

/// Fecha y minuto del día que serán dentro de `adelanto_min`, en la zona indicada.
fn momento_en(instante: Timestamp, adelanto_min: i32, zona_horaria: &str) -> (Fecha, u16) {
    let despues = instante + SignedDuration::from_mins(adelanto_min.into());
    let zona = TimeZone::get(zona_horaria).unwrap_or(TimeZone::UTC);
    let hora = zona.to_datetime(despues).time();
    let minuto =
        u16::from(hora.hour().unsigned_abs()) * 60 + u16::from(hora.minute().unsigned_abs());
    (fecha_en(despues, zona_horaria), minuto)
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

    #[test]
    fn el_adelanto_puede_cambiar_de_dia() {
        // 23:30 del 25 en Bogotá.
        let instante: Timestamp = "2026-12-26T04:30:00Z".parse().unwrap();
        let (fecha, minuto) = momento_en(instante, 60, "America/Bogota");
        assert_eq!((fecha.to_string().as_str(), minuto), ("2026-12-26", 30));
        let (fecha, minuto) = momento_en(instante, 0, "America/Bogota");
        assert_eq!((fecha.to_string().as_str(), minuto), ("2026-12-25", 1410));
    }
}
