use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use application::Identidades;
use infrastructure::firebase::{ClavesDeGoogle, VerificadorFirebase};
use infrastructure::postgres::{RepositorioPostgres, conectar};
use infrastructure::reloj::RelojSistema;

fn variable(nombre: &str) -> Result<String, String> {
    std::env::var(nombre)
        .ok()
        .filter(|v| !v.is_empty())
        .ok_or_else(|| format!("falta la variable {nombre}"))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let puerto: u16 = match std::env::var("PORT") {
        Ok(valor) => valor.parse()?,
        Err(_) => 8080,
    };
    let verificador = VerificadorFirebase::new(
        variable("FIREBASE_PROJECT_ID")?,
        Box::new(ClavesDeGoogle::new()),
    );
    let repositorio = RepositorioPostgres::new(conectar(&variable("APP_DATABASE_URL")?)?);
    let identidades = Identidades::new(
        Arc::new(verificador),
        Arc::new(repositorio),
        Arc::new(RelojSistema),
    );
    let direccion = SocketAddr::from((Ipv4Addr::UNSPECIFIED, puerto));
    let escucha = tokio::net::TcpListener::bind(direccion).await?;
    axum::serve(escucha, api::app(Arc::new(identidades))).await?;
    Ok(())
}
