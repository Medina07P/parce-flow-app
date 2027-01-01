//! «Por invitar» (spec 18, §6): solo el dueño.

use async_trait::async_trait;
use domain::{Fecha, Historial};
use uuid::Uuid;

use crate::{ErrorRepositorio, Miembro};

#[derive(Debug, Clone)]
pub struct Invitable {
    pub cliente: Uuid,
    pub nombre: String,
    pub celular: String,
    pub paga_hasta: Fecha,
    pub suspendida: bool,
    pub en_prueba: bool,
    pub historial: Historial,
    /// Los avisos ya escritos por WhatsApp en este ciclo.
    pub whatsapp: Vec<u8>,
    /// La cita más reciente: de ahí sale el enlace para darse de baja.
    pub cita: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub struct DatosDeInvitar {
    pub activo: bool,
    pub avisos_mes: i64,
    pub reservaron_mes: i64,
    pub clientes: Vec<Invitable>,
}

#[async_trait]
pub trait RepositorioInvitar: Send + Sync {
    async fn datos(&self, m: &Miembro) -> Result<DatosDeInvitar, ErrorRepositorio>;
    async fn encender(&self, m: &Miembro, si: bool) -> Result<(), ErrorRepositorio>;
    async fn anotar_whatsapp(
        &self,
        m: &Miembro,
        cliente: Uuid,
        ultima: Fecha,
        numero: u8,
    ) -> Result<(), ErrorRepositorio>;
    /// `false`: no existe.
    async fn apagar(&self, m: &Miembro, cliente: Uuid) -> Result<bool, ErrorRepositorio>;
}
