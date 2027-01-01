use async_trait::async_trait;
use domain::{Fecha, Slug};
use uuid::Uuid;

use crate::ErrorRepositorio;

#[derive(Debug, Clone)]
pub struct NuevoRegistro {
    pub uid: String,
    pub correo: String,
    pub persona: String,
    pub slug: Slug,
    pub nombre: String,
    pub celular: String,
    /// El nombre con el que el dueño sale en la reserva, si también corta.
    pub barbero: Option<String>,
    pub version: &'static str,
    pub paga_hasta: Fecha,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultadoRegistro {
    Creada(Uuid),
    EnlaceOcupado,
    PruebaUsada,
}

#[async_trait]
pub trait RepositorioRegistro: Send + Sync {
    async fn enlace_libre(&self, slug: &str) -> Result<bool, ErrorRepositorio>;
    async fn registrar_barberia(
        &self,
        nuevo: &NuevoRegistro,
    ) -> Result<ResultadoRegistro, ErrorRepositorio>;
    /// `false` si no es el dueño o ya la había pedido hoy.
    async fn pedir_premium(&self, usuario: Uuid, barberia: Uuid) -> Result<bool, ErrorRepositorio>;
}
