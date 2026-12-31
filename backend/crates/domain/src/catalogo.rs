/// Recortado, de 1 a 80 caracteres.
pub fn nombre_valido(texto: &str) -> Option<&str> {
    let nombre = texto.trim();
    (1..=80).contains(&nombre.chars().count()).then_some(nombre)
}

/// Minutos, de 5 en 5.
pub fn duracion_valida(minutos: i32) -> bool {
    (5..=480).contains(&minutos) && minutos % 5 == 0
}

pub fn precio_valido(precio: i64) -> bool {
    precio >= 0
}

/// Posición en la paleta fija de colores de barbero.
pub fn color_valido(color: i32) -> bool {
    (0..=7).contains(&color)
}

/// Recortada, hasta 160 caracteres.
pub fn descripcion_valida(texto: &str) -> Option<&str> {
    let descripcion = texto.trim();
    (descripcion.chars().count() <= 160).then_some(descripcion)
}

/// Minutos entre los inicios posibles de una cita.
pub fn intervalo_valido(minutos: i32) -> bool {
    (10..=120).contains(&minutos)
}

/// Horas antes de la cita hasta las que el cliente puede cancelar.
pub fn plazo_valido(horas: i32) -> bool {
    (0..=48).contains(&horas)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WhatsappInvalido;

/// Deja solo los dígitos, de 10 a 15. Vacío significa que no hay WhatsApp.
pub fn leer_whatsapp(texto: &str) -> Result<Option<String>, WhatsappInvalido> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Ok(None);
    }
    let digitos: String = texto
        .chars()
        .filter(|c| !matches!(c, ' ' | '+' | '-'))
        .collect();
    let valido = (10..=15).contains(&digitos.len()) && digitos.bytes().all(|b| b.is_ascii_digit());
    valido.then_some(Some(digitos)).ok_or(WhatsappInvalido)
}

/// Celular de Colombia: 10 dígitos que empiezan por 3, con o sin +57.
pub fn celular_colombiano(texto: &str) -> Option<String> {
    let digitos: String = texto
        .trim()
        .chars()
        .filter(|c| !matches!(c, ' ' | '-' | '+'))
        .collect();
    let digitos = match digitos.strip_prefix("57") {
        Some(resto) if resto.len() == 10 => resto,
        _ => &digitos,
    };
    (digitos.len() == 10 && digitos.starts_with('3') && digitos.bytes().all(|b| b.is_ascii_digit()))
        .then(|| digitos.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_celular_del_dueno_es_colombiano() {
        assert_eq!(
            celular_colombiano(" 300 111-2233 "),
            Some("3001112233".into())
        );
        assert_eq!(
            celular_colombiano("+57 300 111 2233"),
            Some("3001112233".into())
        );
        for malo in ["6011112233", "300111223", "30011122334", "abc"] {
            assert_eq!(celular_colombiano(malo), None, "{malo}");
        }
    }

    #[test]
    fn el_nombre_va_recortado_y_de_1_a_80() {
        assert_eq!(nombre_valido("  Corte "), Some("Corte"));
        assert_eq!(nombre_valido("   "), None);
        assert!(nombre_valido(&"ñ".repeat(80)).is_some());
        assert!(nombre_valido(&"a".repeat(81)).is_none());
    }

    #[test]
    fn duracion_precio_y_color_tienen_bordes() {
        for minutos in [5, 30, 480] {
            assert!(duracion_valida(minutos));
        }
        for minutos in [0, 7, 485, -5] {
            assert!(!duracion_valida(minutos));
        }
        assert!(precio_valido(0));
        assert!(!precio_valido(-1));
        assert!(color_valido(0) && color_valido(7));
        assert!(!color_valido(-1) && !color_valido(8));
    }

    #[test]
    fn la_descripcion_admite_hasta_160() {
        assert_eq!(descripcion_valida(" x "), Some("x"));
        assert_eq!(descripcion_valida(""), Some(""));
        assert!(descripcion_valida(&"é".repeat(160)).is_some());
        assert!(descripcion_valida(&"a".repeat(161)).is_none());
    }

    #[test]
    fn intervalo_y_plazo_tienen_bordes() {
        assert!(intervalo_valido(10) && intervalo_valido(120));
        assert!(!intervalo_valido(9) && !intervalo_valido(121));
        assert!(plazo_valido(0) && plazo_valido(48));
        assert!(!plazo_valido(-1) && !plazo_valido(49));
    }

    #[test]
    fn el_whatsapp_queda_solo_con_digitos() {
        assert_eq!(leer_whatsapp("  "), Ok(None));
        assert_eq!(
            leer_whatsapp("+57 300-000 0000"),
            Ok(Some("573000000000".into()))
        );
        assert_eq!(leer_whatsapp("3000000000"), Ok(Some("3000000000".into())));
        for malo in ["300000000", "1234567890123456", "30000000ab", "+"] {
            assert_eq!(leer_whatsapp(malo), Err(WhatsappInvalido), "{malo}");
        }
    }
}
