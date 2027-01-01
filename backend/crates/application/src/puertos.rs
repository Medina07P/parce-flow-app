use async_trait::async_trait;
use domain::{Fecha, Hechos, MedioPago, Rol, Slug};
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
    pub moneda: String,
    pub paga_hasta: Fecha,
    pub suspendida: bool,
    pub en_prueba: bool,
    pub pidio_premium: bool,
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

    /// Fecha y minuto del día, `adelanto_min` después de ahora, en la zona indicada.
    fn ahora(&self, zona_horaria: &str, adelanto_min: i32) -> (Fecha, u16);

    fn zona_valida(&self, _zona_horaria: &str) -> bool {
        false
    }

    /// Segundos desde 1970, en UTC.
    fn segundos(&self) -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64)
    }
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

#[derive(Debug, Clone)]
pub struct DatosBarberia {
    pub id: Uuid,
    pub slug: String,
    pub nombre: String,
    pub zona_horaria: String,
    pub moneda: String,
    pub paga_hasta: Fecha,
    pub suspendida: bool,
    pub en_prueba: bool,
}

/// Lo que el superadministrador sabe de una barbería además de sus datos.
#[derive(Debug, Clone)]
pub struct EnEmbudo {
    pub barberia: Uuid,
    pub hechos: Hechos,
    pub celular: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Dueno {
    /// Identificador de la membresía.
    pub id: Uuid,
    pub correo: String,
    /// Ya entró al menos una vez.
    pub activo: bool,
}

#[derive(Debug, Clone)]
pub struct Pago {
    pub fecha: Fecha,
    pub valor: i64,
    pub moneda: String,
    pub medio: MedioPago,
    pub paga_hasta: Fecha,
}

#[derive(Debug, Clone)]
pub struct Expediente {
    pub barberia: DatosBarberia,
    pub duenos: Vec<Dueno>,
    pub pagos: Vec<Pago>,
}

#[derive(Debug, Clone)]
pub struct NuevaBarberia {
    pub slug: Slug,
    pub nombre: String,
    pub zona_horaria: String,
    pub moneda: String,
    pub correo_dueno: String,
    pub paga_hasta: Fecha,
}

#[derive(Debug, Clone)]
pub struct Cambios {
    pub suspendida: Option<bool>,
    pub paga_hasta: Option<Fecha>,
}

#[derive(Debug, Clone)]
pub struct PagoNuevo {
    pub clave: Uuid,
    pub fecha: Fecha,
    pub valor: i64,
    pub medio: MedioPago,
    pub paga_hasta: Fecha,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alta {
    Creada(Uuid),
    EnlaceOcupado,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Retiro {
    Quitado,
    NoExiste,
    UltimoDueno,
}

/// Solo lo usa el superadministrador. Cada escritura queda auditada a nombre de `actor`,
/// en la misma transacción. `false` significa que la barbería no existe.
#[async_trait]
pub trait RepositorioAdmin: Send + Sync {
    async fn embudo(&self) -> Result<Vec<EnEmbudo>, ErrorRepositorio> {
        Ok(Vec::new())
    }
    async fn listar(&self) -> Result<Vec<DatosBarberia>, ErrorRepositorio>;
    async fn ver(&self, id: Uuid) -> Result<Option<Expediente>, ErrorRepositorio>;
    async fn crear(&self, actor: Uuid, nueva: &NuevaBarberia) -> Result<Alta, ErrorRepositorio>;
    async fn cambiar(
        &self,
        actor: Uuid,
        id: Uuid,
        cambios: &Cambios,
    ) -> Result<bool, ErrorRepositorio>;
    async fn agregar_dueno(
        &self,
        actor: Uuid,
        id: Uuid,
        correo: &str,
    ) -> Result<bool, ErrorRepositorio>;
    async fn quitar_dueno(
        &self,
        actor: Uuid,
        id: Uuid,
        membresia: Uuid,
    ) -> Result<Retiro, ErrorRepositorio>;
    async fn registrar_pago(
        &self,
        actor: Uuid,
        id: Uuid,
        pago: &PagoNuevo,
    ) -> Result<bool, ErrorRepositorio>;
}

/// Le dice al panel que las citas cambiaron (ADR 009). No devuelve error: un aviso
/// perdido no puede deshacer lo que ya se guardó.
#[async_trait]
pub trait SenalDeCambios: Send + Sync {
    /// `senal` identifica el documento de la barbería; no lleva datos personales.
    async fn avisar(&self, senal: Uuid);
}

/// Cuando no hay a quién avisar.
pub struct SinSenal;

#[async_trait]
impl SenalDeCambios for SinSenal {
    async fn avisar(&self, _: Uuid) {}
}
