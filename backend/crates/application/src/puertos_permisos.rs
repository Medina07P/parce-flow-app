//! Lo que necesitan los casos de uso de permisos.

use async_trait::async_trait;
use domain::{EstadoPermiso, Periodo};
use uuid::Uuid;

use crate::Miembro;
use crate::puertos::ErrorRepositorio;

#[derive(Debug, Clone)]
pub struct Permiso {
    pub id: Uuid,
    /// Identificador y nombre; `None` es toda la barbería.
    pub barbero: Option<(Uuid, String)>,
    pub periodo: Periodo,
    pub motivo: String,
    pub estado: EstadoPermiso,
    pub respuesta: String,
    /// Es de la ficha de quien pregunta.
    pub es_mio: bool,
    pub pedido_por_dueno: bool,
    pub solicitado_en: String,
    pub respondido_en: Option<String>,
    pub anulado_en: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DatosPermiso {
    pub barbero: Option<Uuid>,
    pub periodo: Periodo,
    pub motivo: String,
}

/// El permiso ya lo comprobó el caso de uso. Cada escritura queda auditada.
#[async_trait]
pub trait RepositorioPermisos: Send + Sync {
    async fn permisos(&self, m: &Miembro) -> Result<Vec<Permiso>, ErrorRepositorio>;
    async fn ficha_propia(&self, m: &Miembro) -> Result<Option<Uuid>, ErrorRepositorio>;
    /// `None` si el barbero no es de la barbería.
    async fn crear_permiso(
        &self,
        m: &Miembro,
        d: &DatosPermiso,
        estado: EstadoPermiso,
    ) -> Result<Option<Uuid>, ErrorRepositorio>;
    /// Cambia solo si sigue en `desde`; `false` si otro se adelantó.
    async fn responder_permiso(
        &self,
        m: &Miembro,
        id: Uuid,
        desde: EstadoPermiso,
        hacia: EstadoPermiso,
        respuesta: &str,
    ) -> Result<bool, ErrorRepositorio>;
}
