use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use application::{
    Administracion, Agenda, AlmacenDeImagenes, Calificaciones, Catalogo, Clientes, Enlaces,
    FirmaDeEnlaces, Identidades, PaginaLocal, Permisos, Portafolio, RegistroDeBorrados, Reservas,
    SenalDeCambios, SinSenal,
};
use infrastructure::disco::AlmacenEnDisco;
use infrastructure::enlace::FirmaHmac;
use infrastructure::firebase::{ClavesDeGoogle, VerificadorFirebase};
use infrastructure::portadas::PortadasPorOembed;
use infrastructure::postgres::{RepositorioPostgres, RepositorioPublico, conectar};
use infrastructure::r2::R2;
use infrastructure::reloj::RelojSistema;
use infrastructure::senal::SenalFirestore;
use infrastructure::turnstile::Turnstile;

fn variable(nombre: &str) -> Result<String, String> {
    std::env::var(nombre)
        .ok()
        .filter(|v| !v.is_empty())
        .ok_or_else(|| format!("falta la variable {nombre}"))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Publicada, los secretos llegan juntos en un archivo montado.
    match std::env::var("ENV_ARCHIVO") {
        Ok(ruta) => dotenvy::from_path(ruta)?,
        Err(_) => {
            dotenvy::dotenv().ok();
        }
    }
    // En Cloud Run, sin estas dos quedaría abierta o perdería las fotos al reiniciar.
    if std::env::var_os("K_SERVICE").is_some() {
        variable("PROXY_SECRETO")?;
        variable("R2_BUCKET")?;
    }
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
    // Con R2 configurado las fotos y las marcas van allá; si no, a una carpeta local.
    let (fotos, borrados): (Arc<dyn AlmacenDeImagenes>, Arc<dyn RegistroDeBorrados>) =
        match variable("R2_BUCKET") {
            Ok(bucket) => {
                let r2 = Arc::new(R2::new(
                    &variable("R2_CUENTA")?,
                    &bucket,
                    variable("R2_ACCESS_KEY_ID")?,
                    variable("R2_SECRET_ACCESS_KEY")?,
                )?);
                (r2.clone(), r2)
            }
            Err(_) => {
                let carpeta = variable("CARPETA_FOTOS").unwrap_or_else(|_| "datos/fotos".into());
                let disco = Arc::new(AlmacenEnDisco::new(carpeta.into()));
                (disco.clone(), disco)
            }
        };
    let catalogo = Catalogo::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(base.clone())),
        fotos.clone(),
    );
    let catalogo = Arc::new(catalogo);
    let portafolio = Portafolio::new(
        catalogo.clone(),
        Arc::new(RepositorioPostgres::new(base.clone())),
        Arc::new(PortadasPorOembed::new()?),
    );
    let pagina = PaginaLocal::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(base.clone())),
        fotos.clone(),
    );
    let calificaciones = Calificaciones::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(base.clone())),
    );
    let permisos = Permisos::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(base.clone())),
    );
    // Sin la cuenta de servicio (desarrollo), el panel solo se actualiza al volver a él.
    let senal: Arc<dyn SenalDeCambios> = match variable("FIREBASE_CUENTA_SERVICIO") {
        Ok(ruta) => Arc::new(SenalFirestore::new(&std::fs::read_to_string(ruta)?)?),
        Err(_) => Arc::new(SinSenal),
    };
    let firma: Arc<dyn FirmaDeEnlaces> = Arc::new(FirmaHmac::new(&variable("ENLACE_SECRETO")?)?);
    let clientes = Clientes::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(base.clone())),
        borrados,
    );
    let agenda = Agenda::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(base)),
    )
    .con_senal(senal.clone())
    .con_enlaces(firma.clone());
    let publico = Arc::new(RepositorioPublico::new(conectar(&variable(
        "PUBLICO_DATABASE_URL",
    )?)?));
    let reservas = Reservas::new(
        publico.clone(),
        Arc::new(Turnstile::new(variable("TURNSTILE_SECRET")?)),
        Arc::new(RelojSistema),
    )
    .con_senal(senal.clone());
    let enlaces = Enlaces::new(publico, firma, Arc::new(RelojSistema)).con_senal(senal);
    let direccion = SocketAddr::from((Ipv4Addr::UNSPECIFIED, puerto));
    let escucha = tokio::net::TcpListener::bind(direccion).await?;
    let app = api::app(
        identidades,
        Arc::new(administracion),
        catalogo,
        Arc::new(permisos),
        Arc::new(agenda),
    )
    .merge(api::clientes(Arc::new(clientes)))
    .merge(api::portafolio(Arc::new(portafolio)))
    .merge(api::pagina(Arc::new(pagina)))
    .merge(api::calificaciones(Arc::new(calificaciones)))
    .merge(api::publico(
        Arc::new(reservas),
        Arc::new(enlaces),
        variable("CABECERA_IP").ok(),
    ));
    let app = api::borde(app, variable("PROXY_SECRETO").ok());
    // La IP de la conexión es la que limita las reservas si no hay proxy.
    let servicio = app.into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(escucha, servicio).await?;
    Ok(())
}
