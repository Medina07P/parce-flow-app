//! Caja (spec 22). Los ajustes y las cifras son solo del dueño.

use std::sync::Arc;

use async_trait::async_trait;
use domain::{BaseComision, Fecha, Medio, Rol, Totales, porcentajes_validos, totales};
use uuid::Uuid;

use crate::{ErrorAcceso, ErrorRepositorio, Identidades, Miembro};

#[derive(Debug, Clone, Copy)]
pub struct Porcentaje {
    pub barbero: Uuid,
    /// Sin servicio es el general del barbero.
    pub servicio: Option<Uuid>,
    pub porcentaje: u8,
}

pub struct AjustesCaja {
    pub activa: bool,
    pub base: BaseComision,
    pub porcentajes: Vec<Porcentaje>,
}

/// Una cita atendida con la caja encendida.
#[derive(Debug, Clone)]
pub struct Cobro {
    pub cita: Uuid,
    pub hora: String,
    pub nombre: String,
    pub apellido: String,
    pub servicio: String,
    pub barbero: Uuid,
    pub barbero_nombre: String,
    pub precio: i64,
    pub medio: Option<Medio>,
    pub comision: i64,
}

pub struct CuentaBarbero {
    pub id: Uuid,
    pub nombre: String,
    pub atendidas: u32,
    pub cobrado: i64,
    pub comision: i64,
}

pub struct DiaCaja {
    pub fecha: Fecha,
    pub hoy: Fecha,
    pub totales: Totales,
    /// Con valor y sin medio de pago.
    pub sin_anotar: Vec<Cobro>,
    pub barberos: Vec<CuentaBarbero>,
}

#[async_trait]
pub trait RepositorioCaja: Send + Sync {
    async fn ajustes_de_caja(&self, m: &Miembro) -> Result<AjustesCaja, ErrorRepositorio>;
    /// `false` si algún barbero o servicio no es de la barbería.
    async fn guardar_caja(
        &self,
        m: &Miembro,
        ajustes: &AjustesCaja,
        recalcular: bool,
    ) -> Result<bool, ErrorRepositorio>;
    /// Por hora.
    async fn cobros(&self, m: &Miembro, dia: Fecha) -> Result<Vec<Cobro>, ErrorRepositorio>;
}

pub struct Caja {
    identidades: Arc<Identidades>,
    repositorio: Arc<dyn RepositorioCaja>,
}

impl Caja {
    pub fn new(identidades: Arc<Identidades>, repositorio: Arc<dyn RepositorioCaja>) -> Self {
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

    pub async fn ajustes(&self, token: &str, barberia: Uuid) -> Result<AjustesCaja, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        Ok(self.repositorio.ajustes_de_caja(&m).await?)
    }

    pub async fn guardar(
        &self,
        token: &str,
        barberia: Uuid,
        ajustes: AjustesCaja,
        recalcular: bool,
    ) -> Result<AjustesCaja, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        let claves = ajustes
            .porcentajes
            .iter()
            .map(|p| ((p.barbero, p.servicio), p.porcentaje));
        if !porcentajes_validos(claves)
            || !self
                .repositorio
                .guardar_caja(&m, &ajustes, recalcular)
                .await?
        {
            return Err(ErrorAcceso::DatoNoValido("porcentajes"));
        }
        Ok(self.repositorio.ajustes_de_caja(&m).await?)
    }

    /// Sin `fecha`, el día de hoy.
    pub async fn dia(
        &self,
        token: &str,
        barberia: Uuid,
        fecha: Option<Fecha>,
    ) -> Result<DiaCaja, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        let fecha = fecha.unwrap_or(m.hoy);
        let cobros = self.repositorio.cobros(&m, fecha).await?;
        let mut barberos: Vec<CuentaBarbero> = Vec::new();
        for c in &cobros {
            let i = barberos
                .iter()
                .position(|b| b.id == c.barbero)
                .unwrap_or_else(|| {
                    barberos.push(CuentaBarbero {
                        id: c.barbero,
                        nombre: c.barbero_nombre.clone(),
                        atendidas: 0,
                        cobrado: 0,
                        comision: 0,
                    });
                    barberos.len() - 1
                });
            barberos[i].atendidas += 1;
            barberos[i].cobrado += c.precio;
            barberos[i].comision += c.comision;
        }
        barberos.sort_by(|a, b| a.nombre.cmp(&b.nombre));
        Ok(DiaCaja {
            fecha,
            hoy: m.hoy,
            totales: totales(cobros.iter().map(|c| (c.medio, c.precio))),
            sin_anotar: cobros
                .into_iter()
                .filter(|c| c.medio.is_none() && c.precio > 0)
                .collect(),
            barberos,
        })
    }
}
