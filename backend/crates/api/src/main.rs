use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use application::{Administracion, Catalogo, Identidades, Permisos};
use infrastructure::disco::AlmacenEnDisco;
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
    let base = conectar(&variable("APP_DATABASE_URL")?)?;
    let identidades = Arc::new(Identidades::new(
        Arc::new(verificador),
        Arc::new(RepositorioPostgres::new(base.clone())),
        Arc::new(RelojSistema),
    ));
    let administracion = Administracion::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(base.clone())),
        Arc::new(RelojSistema),
    );
    let carpeta = variable("CARPETA_FOTOS").unwrap_or_else(|_| "datos/fotos".into());
    let catalogo = Catalogo::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(base.clone())),
        Arc::new(AlmacenEnDisco::new(carpeta.into())),
    );
    let permisos = Permisos::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(base)),
    );
    let direccion = SocketAddr::from((Ipv4Addr::UNSPECIFIED, puerto));
    let escucha = tokio::net::TcpListener::bind(direccion).await?;
    let app = api::app(
        identidades,
        Arc::new(administracion),
        Arc::new(catalogo),
        Arc::new(permisos),
    );
    axum::serve(escucha, app).await?;
    Ok(())
}
