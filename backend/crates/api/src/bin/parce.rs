//! Tareas de operación: `parce admin agregar <correo>`.

use infrastructure::postgres::{agregar_superadmin, conectar};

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
        _ => Err("uso: parce admin agregar <correo>".into()),
    }
}
