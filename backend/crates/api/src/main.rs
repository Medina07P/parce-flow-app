use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use application::{
    Administracion, Agenda, AlmacenDeImagenes, Aviso, Avisos, AvisosDeNegocio, AvisosEquipo, Caja,
    Calificaciones, Catalogo, Clientes, CorteDeCita, Cuentas, Enlaces, Entrega, EnviadorDeAvisos,
    ErrorAviso, ErroresDelNavegador, Fidelidad, FirmaDeEnlaces, Identidades, Invitar, PaginaLocal,
    Permisos, Portafolio, ProgramadorDeFinDePrueba, ProgramadorDePremios,
    ProgramadorDeRecordatorios, ProgramadorDeVolver, Registro, RegistroDeBorrados, Reportes,
    Reservas, SenalDeCambios, SinSenal, Tarea, Volver,
};
use async_trait::async_trait;
use domain::Fecha;
use infrastructure::disco::AlmacenEnDisco;
use infrastructure::enlace::FirmaHmac;
use infrastructure::fcm::Fcm;
use infrastructure::firebase::{ClavesDeGoogle, VerificadorFirebase};
use infrastructure::portadas::PortadasPorOembed;
use infrastructure::postgres::{RepositorioPostgres, RepositorioPublico, conectar};
use infrastructure::r2::R2;
use infrastructure::reloj::RelojSistema;
use infrastructure::senal::SenalFirestore;
use infrastructure::tareas::{CloudTasks, VerificadorDeTareas};
use infrastructure::turnstile::Turnstile;
use uuid::Uuid;

fn variable(nombre: &str) -> Result<String, String> {
    std::env::var(nombre)
        .ok()
        .filter(|v| !v.is_empty())
        .ok_or_else(|| format!("falta la variable {nombre}"))
}

const URL_CLAVES_OIDC: &str = "https://www.googleapis.com/oauth2/v3/certs";

/// Sin cola ni cuenta de servicio (desarrollo): no se envía ni se programa nada.
struct SinAvisosConfigurados;

#[async_trait]
impl EnviadorDeAvisos for SinAvisosConfigurados {
    async fn enviar(&self, _: &str, _: &Aviso) -> Result<Entrega, ErrorAviso> {
        Err(ErrorAviso("los avisos no están configurados".into()))
    }
}

#[async_trait]
impl ProgramadorDeRecordatorios for SinAvisosConfigurados {
    async fn programar(&self, _: &Tarea, _: i64) -> Result<(), ErrorAviso> {
        Err(ErrorAviso("los avisos no están configurados".into()))
    }
}

#[async_trait]
impl ProgramadorDeFinDePrueba for SinAvisosConfigurados {
    async fn programar_fin(&self, _: Uuid, _: Fecha, _: i64) -> Result<(), ErrorAviso> {
        Err(ErrorAviso("los avisos no están configurados".into()))
    }
}

#[async_trait]
impl ProgramadorDeVolver for SinAvisosConfigurados {
    async fn programar_volver(&self, _: Uuid, _: Uuid, _: i64) -> Result<(), ErrorAviso> {
        Err(ErrorAviso("los avisos no están configurados".into()))
    }
}

#[async_trait]
impl ProgramadorDePremios for SinAvisosConfigurados {
    async fn programar_premio(&self, _: Uuid, _: Uuid, _: i64) -> Result<(), ErrorAviso> {
        Err(ErrorAviso("los avisos no están configurados".into()))
    }
}

type AdaptadoresDeAvisos = (
    Arc<dyn EnviadorDeAvisos>,
    Arc<dyn ProgramadorDeRecordatorios>,
    Option<Arc<dyn api::VerificaTareas>>,
    Arc<dyn ProgramadorDeFinDePrueba>,
    Arc<dyn ProgramadorDePremios>,
    Arc<dyn ProgramadorDeVolver>,
);

fn adaptadores_de_avisos() -> Result<AdaptadoresDeAvisos, Box<dyn std::error::Error>> {
    let (Ok(ruta), Ok(cola), Ok(destino)) = (
        variable("FIREBASE_CUENTA_SERVICIO"),
        variable("TAREAS_COLA"),
        variable("TAREAS_URL"),
    ) else {
        let sin = Arc::new(SinAvisosConfigurados);
        return Ok((
            sin.clone(),
            sin.clone(),
            None,
            sin.clone(),
            sin.clone(),
            sin,
        ));
    };
    let cuenta = std::fs::read_to_string(ruta)?;
    let tareas = CloudTasks::new(&cuenta, cola, destino.clone())?;
    let verificador = VerificadorDeTareas::new(
        destino,
        tareas.correo().to_owned(),
        Box::new(ClavesDeGoogle::en(URL_CLAVES_OIDC)),
    );
    let tareas = Arc::new(tareas);
    Ok((
        Arc::new(Fcm::new(&cuenta)?),
        tareas.clone(),
        Some(Arc::new(verificador)),
        tareas.clone(),
        tareas.clone(),
        tareas,
    ))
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
    // El mismo para el equipo y para las cuentas de cliente.
    let sesiones = Arc::new(VerificadorFirebase::new(
        variable("FIREBASE_PROJECT_ID")?,
        Box::new(ClavesDeGoogle::new()),
    ));
    let base = conectar(&variable("APP_DATABASE_URL")?)?;
    let identidades = Arc::new(Identidades::new(
        sesiones.clone(),
        Arc::new(RepositorioPostgres::new(base.clone())),
        Arc::new(RelojSistema),
    ));
    // Con R2 configurado las fotos y las marcas van allá; si no, a una carpeta local.
    // Las de los clientes van aparte, bajo `privadas/`.
    type Almacenes = (
        Arc<dyn AlmacenDeImagenes>,
        Arc<dyn AlmacenDeImagenes>,
        Arc<dyn RegistroDeBorrados>,
    );
    let (fotos, privadas, borrados): Almacenes = match variable("R2_BUCKET") {
        Ok(bucket) => {
            let nuevo = || -> Result<R2, Box<dyn std::error::Error>> {
                Ok(R2::new(
                    &variable("R2_CUENTA")?,
                    &bucket,
                    variable("R2_ACCESS_KEY_ID")?,
                    variable("R2_SECRET_ACCESS_KEY")?,
                )?)
            };
            let r2 = Arc::new(nuevo()?);
            (r2.clone(), Arc::new(nuevo()?.privado()), r2)
        }
        Err(_) => {
            let carpeta = variable("CARPETA_FOTOS").unwrap_or_else(|_| "datos/fotos".into());
            let disco = Arc::new(AlmacenEnDisco::new(carpeta.clone().into()));
            let privado = Arc::new(AlmacenEnDisco::privado(carpeta.into()));
            (disco.clone(), privado, disco)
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
    let publico = Arc::new(RepositorioPublico::new(conectar(&variable(
        "PUBLICO_DATABASE_URL",
    )?)?));
    let (enviador, programador, verificador, fin_de_prueba, premios, programador_volver) =
        adaptadores_de_avisos()?;
    let volver = Arc::new(Volver::new(
        publico.clone(),
        publico.clone(),
        enviador.clone(),
        programador_volver,
        Arc::new(RelojSistema),
    ));
    let negocio = Arc::new(AvisosDeNegocio::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(base.clone())),
        publico.clone(),
        enviador.clone(),
        fin_de_prueba,
        Arc::new(RelojSistema),
    ));
    let avisos = Arc::new(
        Avisos::new(
            publico.clone(),
            enviador,
            programador,
            firma.clone(),
            Arc::new(RelojSistema),
        )
        .con_prueba(negocio.clone())
        .con_premios(publico.clone(), premios)
        .con_volver(publico.clone(), volver.clone()),
    );
    let invitar = Invitar::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(base.clone())),
        volver,
        firma.clone(),
        Arc::new(RelojSistema),
    );
    let administracion = Administracion::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(base.clone())),
        Arc::new(RelojSistema),
    )
    .con_novedades(negocio.clone());
    let agenda = Agenda::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(base.clone())),
    )
    .con_senal(senal.clone())
    .con_enlaces(firma.clone())
    .con_avisos(avisos.clone());
    let reservas = Reservas::new(
        publico.clone(),
        Arc::new(Turnstile::new(variable("TURNSTILE_SECRET")?)),
        Arc::new(RelojSistema),
    )
    .con_senal(senal.clone())
    .con_avisos(avisos.clone())
    .con_fidelidad(publico.clone())
    .con_volver(publico.clone());
    let enlaces = Arc::new(
        Enlaces::new(publico.clone(), firma, Arc::new(RelojSistema))
            .con_senal(senal)
            .con_avisos(avisos.clone())
            .con_fidelidad(publico.clone()),
    );
    let registro = Registro::new(
        identidades.clone(),
        sesiones.clone(),
        Arc::new(Turnstile::new(variable("TURNSTILE_SECRET")?)),
        Arc::new(RepositorioPostgres::new(base.clone())),
        Arc::new(RelojSistema),
    )
    .con_novedades(negocio.clone());
    let errores = ErroresDelNavegador::new(
        identidades.clone(),
        publico.clone(),
        Arc::new(RepositorioPostgres::new(base.clone())),
        negocio.clone(),
    );
    let cuentas = Cuentas::new(sesiones, publico, enlaces.clone(), privadas.clone());
    let base_del_corte = Arc::new(RepositorioPostgres::new(base.clone()));
    let fidelidad = Fidelidad::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(base.clone())),
    );
    let caja = Caja::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(base.clone())),
    );
    let reportes = Reportes::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(base.clone())),
    );
    let avisos_equipo = AvisosEquipo::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(base)),
    );
    let corte = CorteDeCita::new(identidades.clone(), base_del_corte, privadas);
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
    .merge(api::fidelidad(Arc::new(fidelidad)))
    .merge(api::caja(Arc::new(caja)))
    .merge(api::reportes(Arc::new(reportes)))
    .merge(api::invitar(Arc::new(invitar)))
    .merge(api::portafolio(Arc::new(portafolio)))
    .merge(api::pagina(Arc::new(pagina)))
    .merge(api::calificaciones(Arc::new(calificaciones)))
    .merge(api::corte(Arc::new(corte)))
    .merge(api::registro(
        Arc::new(registro),
        variable("CABECERA_IP").ok(),
    ))
    .merge(api::avisos_equipo(Arc::new(avisos_equipo)))
    .merge(api::avisos_admin(negocio))
    .merge(api::errores_navegador(
        Arc::new(errores),
        variable("CABECERA_IP").ok(),
    ))
    .merge(api::avisos(
        avisos,
        verificador,
        variable("CABECERA_IP").ok(),
    ))
    .merge(api::publico(
        Arc::new(reservas),
        enlaces,
        variable("CABECERA_IP").ok(),
    ))
    .merge(api::cuentas(
        Arc::new(cuentas),
        variable("CABECERA_IP").ok(),
    ));
    let app = api::borde(app, variable("PROXY_SECRETO").ok());
    // La IP de la conexión es la que limita las reservas si no hay proxy.
    let servicio = app.into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(escucha, servicio).await?;
    Ok(())
}
