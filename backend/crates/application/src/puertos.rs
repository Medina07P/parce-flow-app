use async_trait::async_trait;
use domain::{Fecha, Rol};
use uuid::Uuid;

/// Lo que dice un token ya validado.
#[derive(Debug, Clone)]
pub struct IdentidadExterna {
    pub uid: String,
    pub correo: String,
    pub nombre: String,
    pub correo_verificado: bool,
}

#[derive(Debug, Clone)]
pub struct Usuario {
    pub id: Uuid,
    pub correo: String,
    pub nombre: String,
    pub es_superadmin: bool,
}

#[derive(Debug, Clone)]
pub struct Membresia {
    pub barberia_id: Uuid,
    pub slug: String,
    pub nombre: String,
    pub rol: Rol,
}

#[derive(Debug, Clone)]
pub struct BarberiaDeUsuario {
    pub id: Uuid,
    pub slug: String,
    pub nombre: String,
    pub zona_horaria: String,
    pub paga_hasta: Fecha,
    pub suspendida: bool,
    pub rol: Rol,
}

#[derive(Debug, thiserror::Error)]
#[error("token no válido")]
pub struct TokenInvalido;

#[derive(Debug, thiserror::Error)]
#[error("fallo de la base de datos: {0}")]
pub struct ErrorRepositorio(pub String);

#[async_trait]
pub trait VerificadorIdentidad: Send + Sync {
    async fn verificar(&self, token: &str) -> Result<IdentidadExterna, TokenInvalido>;
}

pub trait Reloj: Send + Sync {
    /// Fecha de hoy en la zona horaria indicada.
    fn hoy(&self, zona_horaria: &str) -> Fecha;
}

/// Los correos llegan siempre en minúsculas.
#[async_trait]
pub trait RepositorioIdentidad: Send + Sync {
    /// Indica si el correo ya es de un usuario o tiene una invitación.
    async fn conocido(&self, correo: &str) -> Result<bool, ErrorRepositorio>;

    /// Crea o actualiza el usuario y activa sus invitaciones, en una transacción.
    async fn registrar(&self, identidad: &IdentidadExterna) -> Result<Usuario, ErrorRepositorio>;

    async fn membresias(&self, usuario: Uuid) -> Result<Vec<Membresia>, ErrorRepositorio>;

    async fn barberia_de(
        &self,
        usuario: Uuid,
        barberia: Uuid,
    ) -> Result<Option<BarberiaDeUsuario>, ErrorRepositorio>;
}
