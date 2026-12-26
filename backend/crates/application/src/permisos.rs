use std::sync::Arc;

use domain::{AccionPermiso, EstadoPermiso, Rol, nota_valida, tras};
use uuid::Uuid;

use crate::puertos_permisos::*;
use crate::{ErrorAcceso, Identidades, Miembro};

/// Días libres y permisos (RF-29 y RF-30). Niega por defecto.
pub struct Permisos {
    identidades: Arc<Identidades>,
    repositorio: Arc<dyn RepositorioPermisos>,
}

impl Permisos {
    pub fn new(identidades: Arc<Identidades>, repositorio: Arc<dyn RepositorioPermisos>) -> Self {
        Self {
            identidades,
            repositorio,
        }
    }

    /// El barbero ve los suyos y los de toda la barbería.
    async fn visibles(&self, m: &Miembro) -> Result<Vec<Permiso>, ErrorAcceso> {
        let mut lista = self.repositorio.permisos(m).await?;
        if m.rol == Rol::Barbero {
            lista.retain(|p| p.es_mio || p.barbero.is_none());
        }
        Ok(lista)
    }

    async fn uno(&self, m: &Miembro, id: Uuid) -> Result<Permiso, ErrorAcceso> {
        self.visibles(m)
            .await?
            .into_iter()
            .find(|p| p.id == id)
            .ok_or(ErrorAcceso::NoEncontrada)
    }

    pub async fn listar(&self, token: &str, barberia: Uuid) -> Result<Vec<Permiso>, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        self.visibles(&m).await
    }

    /// Lo del dueño nace aprobado; lo del barbero, pendiente.
    pub async fn crear(
        &self,
        token: &str,
        barberia: Uuid,
        mut datos: DatosPermiso,
    ) -> Result<Permiso, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let estado = match m.rol {
            Rol::Dueno => EstadoPermiso::Aprobado,
            Rol::Barbero => {
                let ficha = self.repositorio.ficha_propia(&m).await?;
                if ficha.is_none() || datos.barbero != ficha {
                    return Err(ErrorAcceso::SinPermiso);
                }
                EstadoPermiso::Pendiente
            }
        };
        let periodo = datos.periodo;
        let pasado = m.rol == Rol::Barbero && periodo.desde < m.hoy;
        if periodo.desde > periodo.hasta || pasado {
            return Err(ErrorAcceso::DatoNoValido("fechas"));
        }
        if !periodo.valido() {
            return Err(ErrorAcceso::DatoNoValido("horas"));
        }
        datos.motivo = nota_valida(&datos.motivo)
            .ok_or(ErrorAcceso::DatoNoValido("motivo"))?
            .to_owned();
        let id = self
            .repositorio
            .crear_permiso(&m, &datos, estado)
            .await?
            .ok_or(ErrorAcceso::DatoNoValido("barbero_id"))?;
        self.uno(&m, id).await
    }

    /// El dueño aprueba, rechaza y anula; el barbero retira lo suyo.
    pub async fn responder(
        &self,
        token: &str,
        barberia: Uuid,
        id: Uuid,
        accion: AccionPermiso,
        respuesta: &str,
    ) -> Result<Permiso, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let retira = accion == AccionPermiso::Retirar;
        if retira != (m.rol == Rol::Barbero) {
            return Err(ErrorAcceso::SinPermiso);
        }
        let permiso = self.uno(&m, id).await?;
        if retira && !permiso.es_mio {
            return Err(ErrorAcceso::SinPermiso);
        }
        let decide = matches!(accion, AccionPermiso::Aprobar | AccionPermiso::Rechazar);
        let respuesta = if decide {
            nota_valida(respuesta).ok_or(ErrorAcceso::DatoNoValido("respuesta"))?
        } else {
            ""
        };
        let hacia = tras(permiso.estado, accion).ok_or(ErrorAcceso::PermisoYaRespondido)?;
        if !self
            .repositorio
            .responder_permiso(&m, id, permiso.estado, hacia, respuesta)
            .await?
        {
            return Err(ErrorAcceso::PermisoYaRespondido);
        }
        self.uno(&m, id).await
    }
}
