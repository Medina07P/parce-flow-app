//! Cuándo le toca volver a un cliente (spec 18, §4 y §5).

use crate::{Fecha, siguiente_hora_de_contacto};

const DIA: i64 = 86_400;
/// Dos visitas más cercanas que esto son la misma (un retoque).
const SEPARACION: i32 = 7;

#[derive(Debug, Clone, Default)]
pub struct Historial {
    /// Días de las citas pasadas que cuentan, en cualquier orden.
    pub visitas: Vec<Fecha>,
    /// La frecuencia que eligió el cliente.
    pub semanas: Option<u8>,
    /// Segundos UTC en que termina la próxima cita en pie.
    pub proxima_fin: Option<i64>,
    /// Los avisos ya enviados desde la última visita (1 y 2).
    pub enviados: Vec<u8>,
    /// Segundos UTC del último envío, de cualquier canal.
    pub ultimo_envio: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paso {
    /// Volver a mirar: hay una cita por venir.
    Revisar(i64),
    Enviar {
        numero: u8,
        cuando: i64,
    },
}

impl Paso {
    pub fn cuando(self) -> i64 {
        match self {
            Self::Revisar(cuando) | Self::Enviar { cuando, .. } => cuando,
        }
    }
}

pub fn semanas_validas(semanas: u8) -> bool {
    (1..=8).contains(&semanas)
}

/// Días entre visitas; `None` si todavía no se puede saber.
pub fn intervalo_de_volver(visitas: &[Fecha], semanas: Option<u8>) -> Option<i32> {
    let mut orden = visitas.to_vec();
    orden.sort();
    let mut distintas: Vec<Fecha> = Vec::with_capacity(orden.len());
    for v in orden {
        if distintas
            .last()
            .is_none_or(|u| v.dias() - u.dias() >= SEPARACION)
        {
            distintas.push(v);
        }
    }
    if let Some(s) = semanas {
        return (!distintas.is_empty()).then(|| i32::from(s) * 7);
    }
    if distintas.len() < 3 {
        return None;
    }
    let mut pasos: Vec<i32> = distintas
        .windows(2)
        .map(|p| p[1].dias() - p[0].dias())
        .collect();
    let desde = pasos.len().saturating_sub(6);
    let mut ultimos = pasos.split_off(desde);
    ultimos.sort_unstable();
    let n = ultimos.len();
    Some((ultimos[(n - 1) / 2] + ultimos[n / 2]) / 2)
}

/// Las 10:00 de Colombia de `fecha`, o del siguiente día en que se puede escribir.
fn a_las_diez(fecha: Fecha) -> i64 {
    let mut dia = fecha;
    loop {
        let diez = i64::from(dia.dias()) * DIA + 15 * 3600;
        if siguiente_hora_de_contacto(diez) == diez {
            return diez;
        }
        dia = dia.mas_dias(1);
    }
}

pub fn siguiente_paso(h: &Historial, ahora: i64) -> Option<Paso> {
    if let Some(fin) = h.proxima_fin {
        return Some(Paso::Revisar(fin.max(ahora) + 3600));
    }
    let intervalo = intervalo_de_volver(&h.visitas, h.semanas)?;
    let ultima = *h.visitas.iter().max()?;
    let primero = a_las_diez(ultima.mas_dias(intervalo - 1));
    let segundo = a_las_diez(ultima.mas_dias(intervalo * 2));
    if h.enviados.contains(&2) || ahora > segundo + 7 * DIA {
        return None;
    }
    let desde = siguiente_hora_de_contacto(ahora);
    let libre = h
        .ultimo_envio
        .map_or(0, |u| siguiente_hora_de_contacto(u + 7 * DIA));
    let en = |momento: i64| momento.max(desde).max(libre);
    let (numero, cuando) = if !h.enviados.contains(&1) && en(primero) < segundo {
        (1, en(primero))
    } else {
        (2, en(segundo))
    };
    Some(Paso::Enviar { numero, cuando })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Invitacion {
    pub ultima: Fecha,
    /// Días.
    pub intervalo: i32,
    /// El aviso del ciclo que toca: 1 o 2.
    pub numero: u8,
}

/// Si el dueño puede invitarlo hoy (spec 18, §6).
pub fn invitacion(h: &Historial, hoy: Fecha) -> Option<Invitacion> {
    if h.proxima_fin.is_some() {
        return None;
    }
    let intervalo = intervalo_de_volver(&h.visitas, h.semanas)?;
    let ultima = *h.visitas.iter().max()?;
    let pasados = hoy.dias() - ultima.dias();
    if pasados < intervalo - 1 || pasados > intervalo * 2 + 7 {
        return None;
    }
    let numero = if pasados >= intervalo * 2 - 1 { 2 } else { 1 };
    Some(Invitacion {
        ultima,
        intervalo,
        numero,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bloqueo {
    /// Fuera del horario de la Ley 2300.
    Horario,
    /// Hubo un aviso hace menos de 7 días.
    Reciente,
    /// Este aviso del ciclo ya se escribió por WhatsApp.
    Enviado,
}

pub fn bloqueo(
    ahora: i64,
    ultimo_envio: Option<i64>,
    whatsapp: &[u8],
    numero: u8,
) -> Option<Bloqueo> {
    if whatsapp.contains(&numero) {
        Some(Bloqueo::Enviado)
    } else if ultimo_envio.is_some_and(|u| ahora < u + 7 * DIA) {
        Some(Bloqueo::Reciente)
    } else if siguiente_hora_de_contacto(ahora) != ahora {
        Some(Bloqueo::Horario)
    } else {
        None
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn f(texto: &str) -> Fecha {
        Fecha::desde_iso(texto).unwrap()
    }

    /// Segundos UTC de una hora de Colombia.
    fn en(fecha: &str, hora: i64) -> i64 {
        i64::from(f(fecha).dias()) * 86_400 + (hora + 5) * 3600
    }

    fn historial(visitas: &[&str]) -> Historial {
        Historial {
            visitas: visitas.iter().map(|v| f(v)).collect(),
            ..Historial::default()
        }
    }

    const CADA_14: [&str; 3] = ["2027-01-12", "2027-01-26", "2027-02-09"];

    #[test]
    fn la_mediana_casi_no_la_mueve_un_viaje() {
        let v = [
            "2027-01-04",
            "2027-01-18",
            "2027-02-03",
            "2027-02-18",
            "2027-03-30",
        ];
        assert_eq!(intervalo_de_volver(&historial(&v).visitas, None), Some(15));
    }

    #[test]
    fn hacen_falta_tres_visitas_o_una_frecuencia() {
        let dos = historial(&CADA_14[..2]).visitas;
        assert_eq!(intervalo_de_volver(&dos, None), None);
        assert_eq!(intervalo_de_volver(&dos, Some(3)), Some(21));
        assert_eq!(intervalo_de_volver(&[], Some(3)), None);
    }

    #[test]
    fn un_retoque_no_cuenta_como_visita() {
        let v = historial(&["2027-01-04", "2027-01-07", "2027-01-18"]).visitas;
        assert_eq!(intervalo_de_volver(&v, None), None);
        let v = historial(&["2027-01-04", "2027-01-07", "2027-01-18", "2027-02-01"]).visitas;
        assert_eq!(intervalo_de_volver(&v, None), Some(14));
    }

    #[test]
    fn el_primero_sale_la_vispera_a_las_diez() {
        assert_eq!(
            siguiente_paso(&historial(&CADA_14), en("2027-02-10", 12)),
            Some(Paso::Enviar {
                numero: 1,
                cuando: en("2027-02-22", 10)
            })
        );
    }

    #[test]
    fn un_domingo_pasa_al_lunes() {
        let h = historial(&["2027-01-04", "2027-01-18", "2027-02-01"]);
        assert_eq!(
            siguiente_paso(&h, en("2027-02-02", 12)),
            Some(Paso::Enviar {
                numero: 1,
                cuando: en("2027-02-15", 10)
            })
        );
    }

    #[test]
    fn despues_del_primero_va_el_segundo_y_luego_nada() {
        let mut h = historial(&CADA_14);
        h.enviados = vec![1];
        assert_eq!(
            siguiente_paso(&h, en("2027-02-23", 12)),
            Some(Paso::Enviar {
                numero: 2,
                cuando: en("2027-03-09", 10)
            })
        );
        h.enviados = vec![1, 2];
        assert_eq!(siguiente_paso(&h, en("2027-03-10", 12)), None);
    }

    #[test]
    fn activado_tarde_sale_ya_y_pasada_la_semana_no_sale() {
        let h = historial(&CADA_14);
        let ahora = en("2027-03-10", 11);
        assert_eq!(
            siguiente_paso(&h, ahora),
            Some(Paso::Enviar {
                numero: 2,
                cuando: ahora
            })
        );
        assert_eq!(siguiente_paso(&h, en("2027-03-17", 11)), None);
    }

    #[test]
    fn de_noche_espera_la_franja() {
        let h = historial(&CADA_14);
        assert_eq!(
            siguiente_paso(&h, en("2027-02-23", 22)),
            Some(Paso::Enviar {
                numero: 1,
                cuando: en("2027-02-24", 7)
            })
        );
    }

    #[test]
    fn con_cita_futura_solo_se_revisa_al_terminar() {
        let mut h = historial(&CADA_14);
        h.proxima_fin = Some(en("2027-02-20", 11));
        assert_eq!(
            siguiente_paso(&h, en("2027-02-10", 12)),
            Some(Paso::Revisar(en("2027-02-20", 12)))
        );
        // Aun sin visitas todavía: es la primera cita.
        let mut primera = historial(&[]);
        primera.proxima_fin = h.proxima_fin;
        assert!(matches!(
            siguiente_paso(&primera, en("2027-02-10", 12)),
            Some(Paso::Revisar(_))
        ));
    }

    #[test]
    fn un_solo_envio_cada_siete_dias() {
        let mut h = historial(&CADA_14);
        h.ultimo_envio = Some(en("2027-02-19", 10));
        assert_eq!(
            siguiente_paso(&h, en("2027-02-20", 10)),
            Some(Paso::Enviar {
                numero: 1,
                cuando: en("2027-02-26", 10)
            })
        );
    }

    #[test]
    fn entra_la_vispera_y_sale_una_semana_despues_del_doble() {
        let h = historial(&CADA_14);
        // Última 9 de febrero, cada 14: entra el 22, sale después del 16 de marzo.
        assert_eq!(invitacion(&h, f("2027-02-21")), None);
        let i = invitacion(&h, f("2027-02-22")).unwrap();
        assert_eq!((i.ultima, i.intervalo, i.numero), (f("2027-02-09"), 14, 1));
        assert_eq!(invitacion(&h, f("2027-03-09")).unwrap().numero, 2);
        assert!(invitacion(&h, f("2027-03-16")).is_some());
        assert_eq!(invitacion(&h, f("2027-03-17")), None);
    }

    #[test]
    fn con_cita_futura_no_se_invita() {
        let mut h = historial(&CADA_14);
        h.proxima_fin = Some(en("2027-02-25", 11));
        assert_eq!(invitacion(&h, f("2027-02-23")), None);
    }

    #[test]
    fn el_boton_se_bloquea_por_enviado_reciente_u_horario() {
        let lunes = en("2027-02-22", 10);
        assert_eq!(bloqueo(lunes, None, &[], 1), None);
        assert_eq!(bloqueo(lunes, Some(lunes - 7 * DIA), &[], 1), None);
        assert_eq!(
            bloqueo(lunes, Some(lunes - DIA), &[], 1),
            Some(Bloqueo::Reciente)
        );
        assert_eq!(
            bloqueo(lunes, Some(lunes - DIA), &[1], 1),
            Some(Bloqueo::Enviado)
        );
        assert_eq!(bloqueo(lunes, Some(lunes - 30 * DIA), &[1], 2), None);
        assert_eq!(
            bloqueo(en("2027-02-21", 10), None, &[], 1),
            Some(Bloqueo::Horario)
        );
    }
}
