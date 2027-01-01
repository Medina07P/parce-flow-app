//! Lo que los recordatorios para volver necesitan de fuera (spec 18).

use async_trait::async_trait;
use domain::{Fecha, Historial};
use uuid::Uuid;

use crate::{ErrorAviso, ErrorRepositorio};

#[derive(Debug, Clone)]
pub struct EstadoVolver {
    /// El cliente aceptó y la barbería lo tiene encendido.
    pub activo: bool,
    pub barberia: String,
    pub slug: String,
    pub zona_horaria: String,
    pub paga_hasta: Fecha,
    pub suspendida: bool,
    pub en_prueba: bool,
    pub historial: Historial,
    /// La hora de la única tarea viva.
    pub programado: Option<i64>,
}
#[derive(Debug, Clone)]
pub struct DestinoDeVolver {
    pub token: String,
    pub cita: Uuid,
    pub barbero: String,
    pub servicios: Vec<Uuid>,
}
#[derive(Debug, Clone)]
pub struct Preferencia {
    pub ofrece: bool,
    pub activo: bool,
    pub semanas: Option<u8>,
}

#[async_trait]
pub trait RepositorioVolver: Send + Sync {
    async fn ofrece(&self, barberia: Uuid) -> Result<bool, ErrorRepositorio>;
    async fn ficha(&self, barberia: Uuid, cita: Uuid) -> Result<Option<Uuid>, ErrorRepositorio>;
    async fn preferencia(
        &self,
        barberia: Uuid,
        cita: Uuid,
    ) -> Result<Option<Preferencia>, ErrorRepositorio>;
    async fn guardar_permiso(
        &self,
        barberia: Uuid,
        cita: Uuid,
        si: bool,
        semanas: Option<u8>,
    ) -> Result<(), ErrorRepositorio>;
    /// Sobre una suscripción que ya existe.
    async fn marcar(&self, barberia: Uuid, cita: Uuid, token: &str)
    -> Result<(), ErrorRepositorio>;
    async fn estado(
        &self,
        barberia: Uuid,
        cliente: Uuid,
    ) -> Result<Option<EstadoVolver>, ErrorRepositorio>;
    async fn programado(
        &self,
        barberia: Uuid,
        cliente: Uuid,
        cuando: Option<i64>,
    ) -> Result<(), ErrorRepositorio>;
    async fn destinos(
        &self,
        barberia: Uuid,
        cliente: Uuid,
    ) -> Result<Vec<DestinoDeVolver>, ErrorRepositorio>;
    async fn enviado(
        &self,
        barberia: Uuid,
        cliente: Uuid,
        ultima: Fecha,
        numero: u8,
    ) -> Result<(), ErrorRepositorio>;
}

#[async_trait]
pub trait ProgramadorDeVolver: Send + Sync {
    async fn programar_volver(
        &self,
        barberia: Uuid,
        cliente: Uuid,
        cuando: i64,
    ) -> Result<(), ErrorAviso>;
}
