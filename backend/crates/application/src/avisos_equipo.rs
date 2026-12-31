//! Los dispositivos del equipo que quieren avisos (spec 12c §3).

use std::sync::Arc;

use domain::token_valido;
use uuid::Uuid;

use crate::{ErrorAcceso, Identidades, RepositorioAvisosEquipo};

pub struct AvisosEquipo {
    identidades: Arc<Identidades>,
    repositorio: Arc<dyn RepositorioAvisosEquipo>,
}

impl AvisosEquipo {
    pub fn new(
        identidades: Arc<Identidades>,
        repositorio: Arc<dyn RepositorioAvisosEquipo>,
    ) -> Self {
        Self {
            identidades,
            repositorio,
        }
    }

    pub async fn activar(
        &self,
        token: &str,
        barberia: Uuid,
        dispositivo: &str,
    ) -> Result<(), ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        if !token_valido(dispositivo) {
            return Err(ErrorAcceso::DatoNoValido("token"));
        }
        self.repositorio
            .guardar_dispositivo(&m, dispositivo)
            .await?;
        Ok(())
    }

    pub async fn quitar(
        &self,
        token: &str,
        barberia: Uuid,
        dispositivo: &str,
    ) -> Result<(), ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        self.repositorio.quitar_dispositivo(&m, dispositivo).await?;
        Ok(())
    }
}
