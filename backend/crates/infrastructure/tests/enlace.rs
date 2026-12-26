use application::FirmaDeEnlaces;
use infrastructure::enlace::FirmaHmac;
use uuid::Uuid;

const SECRETO: &str = "secreto-de-prueba-de-32-caracteres!!";

#[test]
fn solo_abre_lo_que_firmo_con_su_clave() {
    let firma = FirmaHmac::new(SECRETO).unwrap();
    let (barberia, cita) = (Uuid::new_v4(), Uuid::new_v4());
    let codigo = firma.codigo(barberia, cita);
    assert_eq!(codigo.len(), 86);
    assert_eq!(firma.leer(&codigo), Some((barberia, cita)));

    for posicion in [0, 30, 60, 85] {
        let mut alterado = codigo.clone().into_bytes();
        alterado[posicion] = if alterado[posicion] == b'A' {
            b'B'
        } else {
            b'A'
        };
        assert_eq!(firma.leer(&String::from_utf8(alterado).unwrap()), None);
    }
    for malo in ["", "corto", &"ñ".repeat(43), &"=".repeat(86)] {
        assert_eq!(firma.leer(malo), None);
    }
    let otra = FirmaHmac::new("otro-secreto-de-prueba-de-32-letras!").unwrap();
    assert_eq!(otra.leer(&codigo), None);
}

#[test]
fn una_clave_corta_no_sirve() {
    assert!(FirmaHmac::new("corta").is_err());
}
