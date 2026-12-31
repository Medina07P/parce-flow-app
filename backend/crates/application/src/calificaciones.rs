//! Las calificaciones que ve el equipo. Solo el dueño oculta comentarios.

use std::sync::Arc;

use domain::Rol;
use uuid::Uuid;

use crate::{ErrorAcceso, Identidades, PaginaCalificaciones, RepositorioCalificaciones};

pub struct Calificaciones {
    identidades: Arc<Identidades>,
    repositorio: Arc<dyn RepositorioCalificaciones>,
}

impl Calificaciones {
    pub fn new(
        identidades: Arc<Identidades>,
        repositorio: Arc<dyn RepositorioCalificaciones>,
    ) -> Self {
        Self {
            identidades,
            repositorio,
        }
    }

    pub async fn listar(
        &self,
        token: &str,
        barberia: Uuid,
        barbero: Option<Uuid>,
        pagina: u32,
    ) -> Result<PaginaCalificaciones, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        Ok(self.repositorio.calificaciones(&m, barbero, pagina).await?)
    }

    pub async fn ocultar(
        &self,
        token: &str,
        barberia: Uuid,
        cita: Uuid,
        oculta: bool,
    ) -> Result<(), ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        if m.rol != Rol::Dueno {
            return Err(ErrorAcceso::SinPermiso);
        }
        if !self
            .repositorio
            .ocultar_calificacion(&m, cita, oculta)
            .await?
        {
            return Err(ErrorAcceso::NoEncontrada);
        }
        Ok(())
    }
}
