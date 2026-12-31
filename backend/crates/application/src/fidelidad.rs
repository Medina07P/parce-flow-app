//! Fidelidad (spec 17). El dueño configura y ve fichas; quien atiende aplica.

use std::sync::Arc;

use async_trait::async_trait;
use domain::{Fecha, Programa, Rol, programa_invalido};
use uuid::Uuid;

use crate::{ErrorAcceso, ErrorRepositorio, Identidades, Miembro};

pub struct FidelidadDeCita {
    pub activo: bool,
    pub sellos: u32,
    pub cortes: u8,
    /// El descuento disponible para esta cita.
    pub premio: Option<u8>,
    /// (descuento, valor) ya aplicado aquí.
    pub aplicado: Option<(u8, i64)>,
    pub participa: bool,
    /// El premio que esta cita completó y sigue sin usar.
    pub ganado: Option<u8>,
}

pub struct PremioDeCliente {
    pub descuento: u8,
    pub ganado: Fecha,
    pub usado: Option<Fecha>,
}

pub struct FidelidadDeCliente {
    pub activo: bool,
    pub sellos: u32,
    pub cortes: u8,
    pub premios: Vec<PremioDeCliente>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultadoPremio {
    Hecho,
    NoExiste,
    NoDisponible,
}

#[async_trait]
pub trait RepositorioFidelidad: Send + Sync {
    async fn programa(&self, m: &Miembro) -> Result<(Programa, Vec<Uuid>), ErrorRepositorio>;
    /// `false` si algún servicio no es de la barbería.
    async fn guardar_programa(
        &self,
        m: &Miembro,
        programa: &Programa,
        servicios: &[Uuid],
    ) -> Result<bool, ErrorRepositorio>;
    async fn de_cita(
        &self,
        m: &Miembro,
        cita: Uuid,
    ) -> Result<Option<FidelidadDeCita>, ErrorRepositorio>;
    async fn aplicar_premio(
        &self,
        m: &Miembro,
        cita: Uuid,
    ) -> Result<ResultadoPremio, ErrorRepositorio>;
    async fn quitar_premio(
        &self,
        m: &Miembro,
        cita: Uuid,
    ) -> Result<ResultadoPremio, ErrorRepositorio>;
    async fn de_cliente(
        &self,
        m: &Miembro,
        cliente: Uuid,
    ) -> Result<Option<FidelidadDeCliente>, ErrorRepositorio>;
}

pub struct Fidelidad {
    identidades: Arc<Identidades>,
    repositorio: Arc<dyn RepositorioFidelidad>,
}

impl Fidelidad {
    pub fn new(identidades: Arc<Identidades>, repositorio: Arc<dyn RepositorioFidelidad>) -> Self {
        Self {
            identidades,
            repositorio,
        }
    }

    async fn del_dueno(&self, token: &str, barberia: Uuid) -> Result<Miembro, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        match m.rol {
            Rol::Dueno => Ok(m),
            Rol::Barbero => Err(ErrorAcceso::SinPermiso),
        }
    }

    pub async fn programa(
        &self,
        token: &str,
        barberia: Uuid,
    ) -> Result<(Programa, Vec<Uuid>), ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        Ok(self.repositorio.programa(&m).await?)
    }

    pub async fn guardar(
        &self,
        token: &str,
        barberia: Uuid,
        programa: Programa,
        mut servicios: Vec<Uuid>,
    ) -> Result<(Programa, Vec<Uuid>), ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        servicios.sort_unstable();
        servicios.dedup();
        if let Some(campo) = programa_invalido(&programa, servicios.len()) {
            return Err(ErrorAcceso::DatoNoValido(campo));
        }
        if !self
            .repositorio
            .guardar_programa(&m, &programa, &servicios)
            .await?
        {
            return Err(ErrorAcceso::DatoNoValido("servicios"));
        }
        Ok(self.repositorio.programa(&m).await?)
    }

    pub async fn de_cita(
        &self,
        token: &str,
        barberia: Uuid,
        cita: Uuid,
    ) -> Result<FidelidadDeCita, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let estado = self.repositorio.de_cita(&m, cita).await?;
        estado.ok_or(ErrorAcceso::NoEncontrada)
    }

    /// `aplicar` en falso quita el premio de la cita.
    pub async fn premio(
        &self,
        token: &str,
        barberia: Uuid,
        cita: Uuid,
        aplicar: bool,
    ) -> Result<FidelidadDeCita, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let resultado = if aplicar {
            self.repositorio.aplicar_premio(&m, cita).await?
        } else {
            self.repositorio.quitar_premio(&m, cita).await?
        };
        match resultado {
            ResultadoPremio::Hecho => {}
            ResultadoPremio::NoExiste => return Err(ErrorAcceso::NoEncontrada),
            ResultadoPremio::NoDisponible => return Err(ErrorAcceso::CitaCambio),
        }
        let estado = self.repositorio.de_cita(&m, cita).await?;
        estado.ok_or(ErrorAcceso::NoEncontrada)
    }

    pub async fn de_cliente(
        &self,
        token: &str,
        barberia: Uuid,
        cliente: Uuid,
    ) -> Result<FidelidadDeCliente, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        let estado = self.repositorio.de_cliente(&m, cliente).await?;
        estado.ok_or(ErrorAcceso::NoEncontrada)
    }
}
