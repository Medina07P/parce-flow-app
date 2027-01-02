//! La lista de clientes como archivo de hoja de cálculo (spec 29).

pub struct FilaExportada {
    pub nombre: String,
    pub apellido: String,
    pub celular: String,
    /// `AAAA-MM-DD`.
    pub ultima_visita: Option<String>,
    pub visitas: i64,
}

/// Entre comillas; lo que la hoja tomaría como fórmula se guarda como texto.
fn campo(texto: &str) -> String {
    let texto_plano = if texto.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        "'"
    } else {
        ""
    };
    format!("\"{texto_plano}{}\"", texto.replace('"', "\"\""))
}

/// Con espacios, la hoja no lo toma como número.
fn celular(e164: &str) -> String {
    match e164.strip_prefix("+57") {
        Some(n) if n.len() == 10 && n.is_ascii() => {
            format!("{} {} {}", &n[..3], &n[3..6], &n[6..])
        }
        _ => e164.to_owned(),
    }
}

/// Con la marca de UTF-8 para las tildes y `;`, el separador de Excel en Colombia.
pub fn lista_csv(filas: &[FilaExportada]) -> String {
    let linea = |campos: [&str; 5]| campos.map(campo).join(";") + "\r\n";
    let mut archivo = String::from('\u{feff}');
    archivo += &linea(["Nombre", "Apellido", "Celular", "Última visita", "Visitas"]);
    for f in filas {
        archivo += &linea([
            &f.nombre,
            &f.apellido,
            &celular(&f.celular),
            f.ultima_visita.as_deref().unwrap_or_default(),
            &f.visitas.to_string(),
        ]);
    }
    archivo
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn arma_el_archivo_y_desarma_las_formulas() {
        let fila = |nombre: &str, celular: &str, ultima: Option<&str>, visitas| FilaExportada {
            nombre: nombre.into(),
            apellido: "Peña; \"La\"".into(),
            celular: celular.into(),
            ultima_visita: ultima.map(Into::into),
            visitas,
        };
        let archivo = lista_csv(&[
            fila("=1+1", "+573001234567", Some("2026-12-12"), 3),
            fila("@Andrés", "+34600111222", None, 0),
        ]);
        assert_eq!(
            archivo,
            "\u{feff}\"Nombre\";\"Apellido\";\"Celular\";\"Última visita\";\"Visitas\"\r\n\
             \"'=1+1\";\"Peña; \"\"La\"\"\";\"300 123 4567\";\"2026-12-12\";\"3\"\r\n\
             \"'@Andrés\";\"Peña; \"\"La\"\"\";\"'+34600111222\";\"\";\"0\"\r\n"
        );
    }
}
