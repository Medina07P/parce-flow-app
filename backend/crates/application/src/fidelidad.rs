//! Fidelidad (spec 17). El dueño configura y ve fichas; quien atiende aplica.

use std::sync::Arc;

use async_trait::async_trait;
use domain::{Cortesia, Fecha, Programa, Rol, cumple_valido, programa_invalido};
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
    /// La cortesía aplicada aquí o, si no, la que le toca.
    pub cumple: Option<CumpleDeCita>,
}

pub struct CumpleDeCita {
    pub descuento: Option<u8>,
    pub texto: Option<String>,
    pub aplicado: bool,
    pub valor: Option<i64>,
}

pub struct Cumpleanero {
    pub id: Uuid,
    pub nombre: String,
    pub apellido: String,
    pub celular: String,
    pub hasta: Fecha,
    pub descuento: Option<u8>,
    pub texto: Option<String>,
    pub entregada: bool,
}

/// Lo que configura el dueño.
pub struct Configuracion {
    pub programa: Programa,
    pub cortesia: Option<Cortesia>,
    pub servicios: Vec<Uuid>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Beneficio {
    Fidelidad,
    Cumpleanos,
}

pub struct PremioDeCliente {
    pub descuento: Option<u8>,
    pub texto: Option<String>,
    pub cumple: bool,
    pub ganado: Fecha,
    pub usado: Option<Fecha>,
}

pub struct FidelidadDeCliente {
    pub activo: bool,
    pub sellos: u32,
    pub cortes: u8,
    pub premios: Vec<PremioDeCliente>,
    /// (día, mes).
    pub cumple: Option<(u8, u8)>,
    /// La barbería tiene cortesía.
    pub pide_cumple: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultadoPremio {
    Hecho,
    NoExiste,
    NoDisponible,
    Pagada,
}

#[async_trait]
pub trait RepositorioFidelidad: Send + Sync {
    async fn programa(&self, m: &Miembro) -> Result<Configuracion, ErrorRepositorio>;
    /// `false` si algún servicio no es de la barbería.
    async fn guardar_programa(
        &self,
        m: &Miembro,
        c: &Configuracion,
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
    async fn aplicar_cortesia(
        &self,
        m: &Miembro,
        cita: Uuid,
    ) -> Result<ResultadoPremio, ErrorRepositorio>;
    async fn quitar_cortesia(
        &self,
        m: &Miembro,
        cita: Uuid,
    ) -> Result<ResultadoPremio, ErrorRepositorio>;
    /// `false` si la ficha no existe.
    async fn guardar_cumple(
        &self,
        m: &Miembro,
        cliente: Uuid,
        cumple: Option<(u8, u8)>,
    ) -> Result<bool, ErrorRepositorio>;
    async fn cumpleanos(&self, m: &Miembro) -> Result<Vec<Cumpleanero>, ErrorRepositorio>;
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
    ) -> Result<Configuracion, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        Ok(self.repositorio.programa(&m).await?)
    }

    pub async fn guardar(
        &self,
        token: &str,
        barberia: Uuid,
        mut c: Configuracion,
    ) -> Result<Configuracion, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        c.servicios.sort_unstable();
        c.servicios.dedup();
        if let Some(campo) = programa_invalido(&c.programa, c.servicios.len()) {
            return Err(ErrorAcceso::DatoNoValido(campo));
        }
        if matches!(c.cortesia, Some(Cortesia::Descuento(_))) && c.servicios.is_empty() {
            return Err(ErrorAcceso::DatoNoValido("servicios"));
        }
        if !self.repositorio.guardar_programa(&m, &c).await? {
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

    /// `aplicar` en falso lo quita de la cita.
    pub async fn premio(
        &self,
        token: &str,
        barberia: Uuid,
        cita: Uuid,
        de: Beneficio,
        aplicar: bool,
    ) -> Result<FidelidadDeCita, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let r = &self.repositorio;
        let resultado = match (de, aplicar) {
            (Beneficio::Fidelidad, true) => r.aplicar_premio(&m, cita).await?,
            (Beneficio::Fidelidad, false) => r.quitar_premio(&m, cita).await?,
            (Beneficio::Cumpleanos, true) => r.aplicar_cortesia(&m, cita).await?,
            (Beneficio::Cumpleanos, false) => r.quitar_cortesia(&m, cita).await?,
        };
        match resultado {
            ResultadoPremio::Hecho => {}
            ResultadoPremio::NoExiste => return Err(ErrorAcceso::NoEncontrada),
            ResultadoPremio::NoDisponible => return Err(ErrorAcceso::CitaCambio),
            ResultadoPremio::Pagada => return Err(ErrorAcceso::CitaPagada),
        }
        let estado = r.de_cita(&m, cita).await?;
        estado.ok_or(ErrorAcceso::NoEncontrada)
    }

    pub async fn guardar_cumple(
        &self,
        token: &str,
        barberia: Uuid,
        cliente: Uuid,
        cumple: Option<(u8, u8)>,
    ) -> Result<(), ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        if cumple.is_some_and(|(dia, mes)| !cumple_valido(dia, mes)) {
            return Err(ErrorAcceso::DatoNoValido("cumple"));
        }
        if !self.repositorio.guardar_cumple(&m, cliente, cumple).await? {
            return Err(ErrorAcceso::NoEncontrada);
        }
        Ok(())
    }

    pub async fn cumpleanos(
        &self,
        token: &str,
        barberia: Uuid,
    ) -> Result<Vec<Cumpleanero>, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        Ok(self.repositorio.cumpleanos(&m).await?)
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
