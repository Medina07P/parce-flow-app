//! Tareas de operación: `parce admin agregar <correo>` y `parce borrados aplicar`.

use infrastructure::postgres::{agregar_superadmin, aplicar_borrado, conectar};
use uuid::Uuid;

/// Una línea de la lista de R2 que termina en `borrados/{barbería}/{cliente}`.
fn leer_marca(linea: &str) -> Option<(Uuid, Uuid)> {
    let clave = linea.split_whitespace().next_back()?;
    let (barberia, cliente) = clave.strip_prefix("borrados/")?.split_once('/')?;
    Some((barberia.parse().ok()?, cliente.parse().ok()?))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    match argumentos.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["admin", "agregar", correo] if correo.contains('@') => {
            let pool = conectar(&std::env::var("DATABASE_URL")?)?;
            agregar_superadmin(&pool, correo).await?;
            println!("Listo. Entra con ese correo, ya verificado.");
            Ok(())
        }
        ["borrados", "aplicar"] => {
            let pool = conectar(&std::env::var("DATABASE_URL")?)?;
            let (mut marcas, mut borradas) = (0, 0);
            for linea in std::io::stdin().lines() {
                let linea = linea?;
                if linea.trim().is_empty() {
                    continue;
                }
                let (barberia, cliente) =
                    leer_marca(&linea).ok_or_else(|| format!("línea no reconocida: {linea}"))?;
                marcas += 1;
                if aplicar_borrado(&pool, barberia, cliente).await? {
                    borradas += 1;
                }
            }
            println!("{marcas} marcas revisadas, {borradas} fichas vueltas a borrar.");
            Ok(())
        }
        _ => Err("uso: parce admin agregar <correo> | parce borrados aplicar".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_una_marca_de_la_lista_de_r2() {
        let (b, c) = (uuid::Uuid::from_u128(1), uuid::Uuid::from_u128(2));
        let linea = format!("2026-12-26 10:00:00          8 borrados/{b}/{c}");
        assert_eq!(leer_marca(&linea), Some((b, c)));
        assert_eq!(leer_marca(&format!("borrados/{b}/{c}")), Some((b, c)));
        for mala in ["", "borrados/x/y", "otra/cosa", &format!("borrados/{b}")] {
            assert_eq!(leer_marca(mala), None, "{mala}");
        }
    }
}
