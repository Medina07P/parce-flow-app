//! Lo que la barbería ve del cliente de una cita (spec 19). Quién y cuándo lo decide la base.

use std::sync::Arc;

use async_trait::async_trait;
use domain::TipoImagen;
use uuid::Uuid;

use crate::{AlmacenDeImagenes, Corte, ErrorAcceso, ErrorRepositorio, Identidades, Miembro};

#[async_trait]
pub trait RepositorioCorte: Send + Sync {
    /// `None`: no hay nada que este miembro pueda ver.
    async fn corte_de_cita(
        &self,
        m: &Miembro,
        cita: Uuid,
    ) -> Result<Option<Corte>, ErrorRepositorio>;
}

pub struct CorteDeCita {
    identidades: Arc<Identidades>,
    repositorio: Arc<dyn RepositorioCorte>,
    /// El almacén privado.
    fotos: Arc<dyn AlmacenDeImagenes>,
}

impl CorteDeCita {
    pub fn new(
        identidades: Arc<Identidades>,
        repositorio: Arc<dyn RepositorioCorte>,
        fotos: Arc<dyn AlmacenDeImagenes>,
    ) -> Self {
        Self {
            identidades,
            repositorio,
            fotos,
        }
    }

    pub async fn ver(&self, token: &str, barberia: Uuid, cita: Uuid) -> Result<Corte, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let corte = self.repositorio.corte_de_cita(&m, cita).await?;
        corte.ok_or(ErrorAcceso::NoEncontrada)
    }

    pub async fn foto(
        &self,
        token: &str,
        barberia: Uuid,
        cita: Uuid,
        foto: Uuid,
    ) -> Result<(TipoImagen, Vec<u8>), ErrorAcceso> {
        let corte = self.ver(token, barberia, cita).await?;
        let pedida = corte.fotos.into_iter().find(|f| f.id == foto);
        let archivo = pedida.ok_or(ErrorAcceso::NoEncontrada)?.archivo;
        let imagen = self.fotos.leer(&archivo).await?;
        imagen.ok_or(ErrorAcceso::NoEncontrada)
    }
}
