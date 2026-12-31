use async_trait::async_trait;
use domain::Fecha;
use uuid::Uuid;

use crate::{ErrorRepositorio, Miembro};

#[derive(Debug, Clone)]
pub struct CalificacionEquipo {
    pub cita_id: Uuid,
    pub barbero_id: Uuid,
    pub barbero: String,
    pub estrellas: u8,
    pub nombre: String,
    pub comentario: String,
    /// La de la cita, en la zona de la barbería.
    pub fecha: Fecha,
    pub oculta: bool,
}

#[derive(Debug, Clone, Default)]
pub struct PaginaCalificaciones {
    pub promedio: Option<f64>,
    pub total: u32,
    pub hay_mas: bool,
    pub lista: Vec<CalificacionEquipo>,
}

#[async_trait]
pub trait RepositorioCalificaciones: Send + Sync {
    /// Solo las que ve quien pregunta: el barbero, las suyas.
    async fn calificaciones(
        &self,
        m: &Miembro,
        barbero: Option<Uuid>,
        pagina: u32,
    ) -> Result<PaginaCalificaciones, ErrorRepositorio>;

    /// Oculta o muestra el comentario y lo audita; `false` si no existe.
    async fn ocultar_calificacion(
        &self,
        m: &Miembro,
        cita: Uuid,
        oculta: bool,
    ) -> Result<bool, ErrorRepositorio>;
}
