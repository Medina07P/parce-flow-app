//! La lista de espera que ve el equipo (spec 31).

use domain::Fecha;
use uuid::Uuid;

use crate::{Agenda, EnEspera, ErrorAcceso};

impl Agenda {
    pub async fn espera(
        &self,
        token: &str,
        barberia: Uuid,
        fecha: &str,
    ) -> Result<Vec<EnEspera>, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let actor = self.actor(&m).await?;
        let fecha = Fecha::desde_iso(fecha).ok_or(ErrorAcceso::DatoNoValido("fecha"))?;
        let mut lista = self.repositorio.espera(&m, fecha).await?;
        if !actor.permisos.ver_celular {
            lista.iter_mut().for_each(|e| e.celular = None);
        }
        Ok(lista)
    }

    pub async fn quitar_espera(
        &self,
        token: &str,
        barberia: Uuid,
        id: Uuid,
    ) -> Result<(), ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        if !self.repositorio.quitar_espera(&m, id).await? {
            return Err(ErrorAcceso::NoEncontrada);
        }
        Ok(())
    }
}
