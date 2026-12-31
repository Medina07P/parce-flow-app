//! Lo que de la fidelidad puede ver quien no tiene sesión de equipo (spec 17, §6).

use async_trait::async_trait;
use uuid::Uuid;

use crate::ErrorRepositorio;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Anuncio {
    pub cortes: u8,
    pub descuento: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Avance {
    pub activo: bool,
    pub sellos: u32,
    pub cortes: u8,
    pub premio: Option<u8>,
}

#[async_trait]
pub trait FidelidadPublica: Send + Sync {
    /// `None` con el programa apagado.
    async fn anuncio(&self, barberia: Uuid) -> Result<Option<Anuncio>, ErrorRepositorio>;

    /// `None` si la cita no está atendida.
    async fn avance(&self, barberia: Uuid, cita: Uuid) -> Result<Option<Avance>, ErrorRepositorio>;
}
