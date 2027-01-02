//! Quita los datos personales de un texto que viene del navegador (spec 28).

pub fn tachar(texto: &str) -> String {
    numeros(&correos(&direcciones(texto)))
}

/// A las direcciones se les quita lo que va tras `?` o `#`: ahí va el código de una cita.
fn direcciones(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len());
    let (mut con_barra, mut cortando) = (false, false);
    for c in texto.chars() {
        if c.is_whitespace() || c == ')' {
            (con_barra, cortando) = (false, false);
        } else if c == '/' {
            con_barra = true;
        } else if con_barra && matches!(c, '?' | '#') {
            cortando = true;
        }
        if !cortando {
            salida.push(c);
        }
    }
    salida
}

fn correos(texto: &str) -> String {
    let local = |c: char| c.is_ascii_alphanumeric() || "._%+-".contains(c);
    let dominio = |c: char| c.is_ascii_alphanumeric() || ".-".contains(c);
    let mut salida = String::with_capacity(texto.len());
    let mut resto = texto;
    while let Some(arroba) = resto.find('@') {
        let (antes, despues) = (&resto[..arroba], &resto[arroba + 1..]);
        let usuario = antes.trim_end_matches(local).len();
        let cola = despues.len() - despues.trim_start_matches(dominio).len();
        // El punto final de la frase no es del correo.
        let cola = despues[..cola].trim_end_matches(['.', '-']).len();
        if usuario < antes.len() && despues[..cola].contains('.') {
            salida.push_str(&antes[..usuario]);
            salida.push_str("[correo]");
            resto = &despues[cola..];
        } else {
            salida.push_str(&resto[..=arroba]);
            resto = despues;
        }
    }
    salida.push_str(resto);
    salida
}

/// 7 cifras o más, juntas o separadas de a un espacio, punto o guion. Los `:` separan, así que
/// línea y columna de una traza se conservan.
fn numeros(texto: &str) -> String {
    let letras: Vec<char> = texto.chars().collect();
    let es_cifra = |i: usize| letras.get(i).is_some_and(char::is_ascii_digit);
    let mut salida = String::with_capacity(texto.len());
    let mut i = 0;
    while i < letras.len() {
        let inicio = i;
        if letras[i] == '+' && es_cifra(i + 1) {
            i += 1;
        }
        let mut cifras = 0;
        while es_cifra(i)
            || (cifras > 0 && matches!(letras.get(i), Some(' ' | '.' | '-')) && es_cifra(i + 1))
        {
            cifras += usize::from(es_cifra(i));
            i += 1;
        }
        if cifras >= 7 {
            salida.push_str("[número]");
        } else if i > inicio {
            salida.extend(&letras[inicio..i]);
        } else {
            salida.push(letras[i]);
            i += 1;
        }
    }
    salida
}

#[cfg(test)]
mod pruebas {
    use super::tachar;

    #[test]
    fn tacha_correos_numeros_largos_y_codigos() {
        for (antes, despues) in [
            ("falló ana.p+x@correo.com.co hoy", "falló [correo] hoy"),
            ("cel +57 300 123 4567.", "cel [número]."),
            ("doc 1.065.123.456", "doc [número]"),
            (
                "en https://x.co/c#AbC123 al abrir",
                "en https://x.co/c al abrir",
            ),
            ("GET /v1/x?celular=30 falló", "GET /v1/x falló"),
        ] {
            assert_eq!(tachar(antes), despues);
        }
    }

    #[test]
    fn deja_las_lineas_de_la_traza() {
        let traza =
            "at f (https://x.co/assets/index-Cby84FVb.js:12:34567)\n g@https://x.co/a.js:1:2";
        assert_eq!(tachar(traza), traza);
    }
}
