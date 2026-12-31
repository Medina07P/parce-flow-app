//! El aviso de «tienes un premio» (spec 17, §7).

use async_trait::async_trait;
use uuid::Uuid;

use crate::{ErrorAviso, ErrorRepositorio};

#[derive(Debug, Clone)]
pub struct DestinoDePremio {
    pub barberia: String,
    pub token: String,
    /// La cita con la que se suscribió: es el enlace que abre.
    pub cita: Uuid,
}

#[async_trait]
pub trait RepositorioPremios: Send + Sync {
    /// Sobre una suscripción que ya existe.
    async fn aceptar(
        &self,
        barberia: Uuid,
        cita: Uuid,
        token: &str,
        si: bool,
    ) -> Result<(), ErrorRepositorio>;

    /// El premio que completó esa cita y aún no se avisó.
    async fn por_avisar(
        &self,
        barberia: Uuid,
        cita: Uuid,
    ) -> Result<Option<Uuid>, ErrorRepositorio>;

    /// Vacía si el premio ya se usó, ya se avisó o venció.
    async fn destinos(
        &self,
        barberia: Uuid,
        premio: Uuid,
    ) -> Result<Vec<DestinoDePremio>, ErrorRepositorio>;

    async fn avisado(&self, barberia: Uuid, premio: Uuid) -> Result<(), ErrorRepositorio>;
}

#[async_trait]
pub trait ProgramadorDePremios: Send + Sync {
    async fn programar_premio(
        &self,
        barberia: Uuid,
        premio: Uuid,
        cuando: i64,
    ) -> Result<(), ErrorAviso>;
}
