//! «Mi corte» (spec 19).

pub const MAX_FOTOS_CORTE: usize = 3;
const MAX_NOTA_CORTE: usize = 200;

/// Recortada; admite saltos de línea y nada más de control.
pub fn leer_nota_corte(texto: &str) -> Option<String> {
    let limpio = texto.trim().replace("\r\n", "\n");
    let sirve = limpio.chars().count() <= MAX_NOTA_CORTE
        && !limpio.chars().any(|c| c.is_control() && c != '\n');
    sirve.then_some(limpio)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_nota_se_recorta_y_tiene_tope() {
        assert_eq!(
            leer_nota_corte("  Bajo\r\na los lados "),
            Some("Bajo\na los lados".into())
        );
        assert!(leer_nota_corte(&"ñ".repeat(200)).is_some());
        assert_eq!(leer_nota_corte(&"a".repeat(201)), None);
        assert_eq!(leer_nota_corte("a\u{7}"), None);
    }
}
