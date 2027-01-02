//! Avisos al superadministrador y el de fin de prueba al dueño (spec 20 §6 y §11).

use std::sync::Arc;

use async_trait::async_trait;
use domain::{Fecha, token_valido};
use uuid::Uuid;

use crate::{
    AvisaErrores, Aviso, Entrega, EnviadorDeAvisos, ErrorAcceso, ErrorAviso, ErrorRepositorio,
    Identidades, Reloj,
};

/// Un dispositivo del superadministrador y de qué barbería se le habla.
#[derive(Debug, Clone)]
pub struct DestinoAdmin {
    pub token: String,
    pub nombre: String,
}

/// Un dispositivo del dueño de una barbería que termina su prueba.
#[derive(Debug, Clone)]
pub struct DestinoPrueba {
    pub token: String,
    pub slug: String,
    pub nombre: String,
}

#[async_trait]
pub trait RepositorioNegocio: Send + Sync {
    /// Deja como máximo 5 por usuario.
    async fn guardar_admin(&self, usuario: Uuid, token: &str) -> Result<(), ErrorRepositorio>;
    async fn quitar_admin(&self, usuario: Uuid, token: &str) -> Result<(), ErrorRepositorio>;
    async fn de_admin(&self, barberia: Uuid) -> Result<Vec<DestinoAdmin>, ErrorRepositorio>;
    async fn olvidar_admin(&self, token: &str) -> Result<(), ErrorRepositorio>;
    async fn dispositivos_de_admin(&self) -> Result<Vec<String>, ErrorRepositorio>;
}

/// Lo cumple el repositorio público: la tarea no tiene sesión.
#[async_trait]
pub trait RepositorioPrueba: Send + Sync {
    /// Vacío si ya pagó, cambió la fecha o está suspendida.
    async fn del_dueno(
        &self,
        barberia: Uuid,
        hasta: Fecha,
    ) -> Result<Vec<DestinoPrueba>, ErrorRepositorio>;
    async fn olvidar(&self, barberia: Uuid, token: &str) -> Result<(), ErrorRepositorio>;
}

#[async_trait]
pub trait ProgramadorDeFinDePrueba: Send + Sync {
    async fn programar_fin(
        &self,
        barberia: Uuid,
        hasta: Fecha,
        cuando: i64,
    ) -> Result<(), ErrorAviso>;
}

/// Lo que el registro y la administración cuentan. Nunca falla.
#[async_trait]
pub trait Novedades: Send + Sync {
    async fn registrada(&self, _barberia: Uuid, _hasta: Fecha) {}
    async fn creada(&self, _barberia: Uuid, _hasta: Fecha) {}
    async fn pidio_premium(&self, _barberia: Uuid) {}
}

pub struct SinNovedades;

impl Novedades for SinNovedades {}

pub struct AvisosDeNegocio {
    identidades: Arc<Identidades>,
    negocio: Arc<dyn RepositorioNegocio>,
    prueba: Arc<dyn RepositorioPrueba>,
    enviador: Arc<dyn EnviadorDeAvisos>,
    programador: Arc<dyn ProgramadorDeFinDePrueba>,
    reloj: Arc<dyn Reloj>,
}

/// Las 10:00 en Colombia del penúltimo día.
fn hora_del_aviso(hasta: Fecha) -> i64 {
    i64::from(hasta.dias() - 1) * 86_400 + 15 * 3600
}

impl AvisosDeNegocio {
    pub fn new(
        identidades: Arc<Identidades>,
        negocio: Arc<dyn RepositorioNegocio>,
        prueba: Arc<dyn RepositorioPrueba>,
        enviador: Arc<dyn EnviadorDeAvisos>,
        programador: Arc<dyn ProgramadorDeFinDePrueba>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self {
            identidades,
            negocio,
            prueba,
            enviador,
            programador,
            reloj,
        }
    }

    pub async fn activar(&self, sesion: &str, dispositivo: &str) -> Result<(), ErrorAcceso> {
        let yo = self.identidades.superadmin(sesion).await?;
        if !token_valido(dispositivo) {
            return Err(ErrorAcceso::DatoNoValido("token"));
        }
        self.negocio.guardar_admin(yo.id, dispositivo).await?;
        Ok(())
    }

    pub async fn quitar(&self, sesion: &str, dispositivo: &str) -> Result<(), ErrorAcceso> {
        let yo = self.identidades.superadmin(sesion).await?;
        self.negocio.quitar_admin(yo.id, dispositivo).await?;
        Ok(())
    }

    async fn al_admin(&self, barberia: Uuid, titulo: &str) {
        let destinos = match self.negocio.de_admin(barberia).await {
            Ok(destinos) => destinos,
            Err(e) => return eprintln!("No se pudo avisar al superadministrador: {e}"),
        };
        for d in destinos {
            let aviso = Aviso {
                titulo: titulo.into(),
                cuerpo: d.nombre,
                cita: barberia,
                ruta: Some("/admin".into()),
            };
            self.al_dispositivo(&d.token, &aviso).await;
        }
    }

    async fn al_dispositivo(&self, token: &str, aviso: &Aviso) {
        match self.enviador.enviar(token, aviso).await {
            Ok(Entrega::Entregada) => {}
            Ok(Entrega::Desaparecida) => {
                if let Err(e) = self.negocio.olvidar_admin(token).await {
                    eprintln!("No se pudo olvidar un dispositivo: {e}");
                }
            }
            Err(e) => eprintln!("No se pudo avisar al superadministrador: {e}"),
        }
    }

    async fn programar(&self, barberia: Uuid, hasta: Fecha) {
        let cuando = hora_del_aviso(hasta);
        if cuando <= self.reloj.segundos() {
            return;
        }
        if let Err(e) = self
            .programador
            .programar_fin(barberia, hasta, cuando)
            .await
        {
            eprintln!("No se pudo programar el aviso de fin de prueba: {e}");
        }
    }

    /// Con error, Cloud Tasks reintenta.
    pub async fn fin_de_prueba(&self, barberia: Uuid, hasta: Fecha) -> Result<(), ErrorAviso> {
        let destinos = self
            .prueba
            .del_dueno(barberia, hasta)
            .await
            .map_err(|e| ErrorAviso(e.to_string()))?;
        let mut fallo = Ok(());
        for d in destinos {
            let aviso = Aviso {
                titulo: "Mañana termina tu prueba".into(),
                cuerpo: format!(
                    "{}: pide premium para seguir recibiendo reservas.",
                    d.nombre
                ),
                cita: barberia,
                ruta: Some(format!("/b/{}/mas", d.slug)),
            };
            match self.enviador.enviar(&d.token, &aviso).await {
                Ok(Entrega::Entregada) => {}
                Ok(Entrega::Desaparecida) => self
                    .prueba
                    .olvidar(barberia, &d.token)
                    .await
                    .map_err(|e| ErrorAviso(e.to_string()))?,
                Err(e) => fallo = Err(e),
            }
        }
        fallo
    }
}

#[async_trait]
impl Novedades for AvisosDeNegocio {
    async fn registrada(&self, barberia: Uuid, hasta: Fecha) {
        self.al_admin(barberia, "Barbería nueva").await;
        self.programar(barberia, hasta).await;
    }
    async fn creada(&self, barberia: Uuid, hasta: Fecha) {
        self.programar(barberia, hasta).await;
    }
    async fn pidio_premium(&self, barberia: Uuid) {
        self.al_admin(barberia, "Pidió premium").await;
    }
}

#[async_trait]
impl AvisaErrores for AvisosDeNegocio {
    async fn error_nuevo(&self, pantalla: &str) {
        let destinos = match self.negocio.dispositivos_de_admin().await {
            Ok(destinos) => destinos,
            Err(e) => return eprintln!("No se pudo avisar al superadministrador: {e}"),
        };
        let aviso = Aviso {
            titulo: "Error nuevo en la aplicación".into(),
            cuerpo: pantalla.into(),
            cita: Uuid::nil(),
            ruta: Some("/admin/errores".into()),
        };
        for token in destinos {
            self.al_dispositivo(&token, &aviso).await;
        }
    }
}
