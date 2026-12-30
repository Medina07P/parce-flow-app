//! Lo que necesitan los casos de uso de catálogo y barberos.

use async_trait::async_trait;
use domain::{Jornada, TipoImagen};
use uuid::Uuid;

use crate::Miembro;
use crate::puertos::ErrorRepositorio;

#[derive(Debug, Clone)]
pub struct Servicio {
    pub id: Uuid,
    pub nombre: String,
    pub duracion_min: i32,
    pub precio: i64,
    pub visible: bool,
    pub activo: bool,
}

#[derive(Debug, Clone)]
pub struct DatosServicio {
    pub nombre: String,
    pub duracion_min: i32,
    pub precio: i64,
    pub visible: bool,
    pub activo: bool,
}

#[derive(Debug, Clone)]
pub struct Acceso {
    pub correo: String,
    /// Ya entró al menos una vez.
    pub activo: bool,
    pub es_dueno: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Redes {
    pub instagram: Option<String>,
    pub tiktok: Option<String>,
    pub youtube: Option<String>,
    pub facebook: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DatosPerfil {
    pub descripcion: String,
    pub especialidades: Vec<String>,
    pub redes: Redes,
}

#[derive(Debug, Clone)]
pub struct Barbero {
    pub id: Uuid,
    pub nombre: String,
    pub color: i32,
    /// Lo que va en la dirección de su página.
    pub identificador: String,
    pub descripcion: String,
    pub especialidades: Vec<String>,
    pub redes: Redes,
    /// Nombre del archivo en el almacén.
    pub foto: Option<String>,
    pub activo: bool,
    pub servicios: Vec<Uuid>,
    pub acceso: Option<Acceso>,
    /// Es la ficha de quien pregunta.
    pub es_mio: bool,
    pub horario: Vec<Jornada>,
}

#[derive(Debug, Clone)]
pub struct DatosBarbero {
    pub nombre: String,
    pub color: i32,
    pub servicios: Vec<Uuid>,
    pub activo: bool,
}

#[derive(Debug, Clone)]
pub struct Ajustes {
    pub nombre: String,
    pub whatsapp: Option<String>,
    pub intervalo_min: i32,
    pub confirma_sola: bool,
    pub plazo_cancelacion_h: i32,
    pub anticipacion_min: i32,
}

/// Resultado de crear o cambiar un barbero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Guardado {
    Hecho(Uuid),
    NoExiste,
    /// Algún servicio no es de la barbería.
    ServicioAjeno,
    YaTieneFicha,
}

/// Resultado de dar acceso a una ficha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ligado {
    Hecho,
    NoExiste,
    /// El correo ya es de otra ficha.
    CorreoOcupado,
    /// La ficha ya tiene otro acceso; hay que quitarlo antes.
    ConAcceso,
}

/// El permiso ya lo comprobó el caso de uso. Cada escritura queda auditada a nombre
/// del miembro, en la misma transacción.
#[async_trait]
pub trait RepositorioCatalogo: Send + Sync {
    async fn servicios(&self, m: &Miembro) -> Result<Vec<Servicio>, ErrorRepositorio>;
    async fn crear_servicio(
        &self,
        m: &Miembro,
        d: &DatosServicio,
    ) -> Result<Uuid, ErrorRepositorio>;
    async fn cambiar_servicio(
        &self,
        m: &Miembro,
        id: Uuid,
        d: &DatosServicio,
    ) -> Result<bool, ErrorRepositorio>;
    async fn barberos(&self, m: &Miembro) -> Result<Vec<Barbero>, ErrorRepositorio>;
    /// `ligar_actor` crea la ficha propia de quien la pide.
    async fn crear_barbero(
        &self,
        m: &Miembro,
        d: &DatosBarbero,
        ligar_actor: bool,
    ) -> Result<Guardado, ErrorRepositorio>;
    async fn cambiar_barbero(
        &self,
        m: &Miembro,
        id: Uuid,
        d: &DatosBarbero,
    ) -> Result<Guardado, ErrorRepositorio>;
    /// Reemplaza la semana entera; `false` si el barbero no existe.
    async fn cambiar_horario(
        &self,
        m: &Miembro,
        id: Uuid,
        semana: &[Jornada],
    ) -> Result<bool, ErrorRepositorio>;
    async fn dar_acceso(
        &self,
        m: &Miembro,
        id: Uuid,
        correo: &str,
    ) -> Result<Ligado, ErrorRepositorio>;
    async fn quitar_acceso(&self, m: &Miembro, id: Uuid) -> Result<bool, ErrorRepositorio>;
    async fn cambiar_perfil(
        &self,
        m: &Miembro,
        id: Uuid,
        datos: &DatosPerfil,
    ) -> Result<bool, ErrorRepositorio>;
    /// Devuelve la foto anterior para borrarla; `None` si el barbero no existe.
    async fn cambiar_foto(
        &self,
        m: &Miembro,
        id: Uuid,
        foto: Option<&str>,
    ) -> Result<Option<Option<String>>, ErrorRepositorio>;
    async fn ajustes(&self, m: &Miembro) -> Result<Ajustes, ErrorRepositorio>;
    async fn cambiar_ajustes(&self, m: &Miembro, a: &Ajustes) -> Result<(), ErrorRepositorio>;
}

#[async_trait]
pub trait AlmacenDeImagenes: Send + Sync {
    /// Guarda con un nombre aleatorio y lo devuelve.
    async fn guardar(&self, tipo: TipoImagen, bytes: &[u8]) -> Result<String, ErrorRepositorio>;
    async fn leer(&self, nombre: &str) -> Result<Option<(TipoImagen, Vec<u8>)>, ErrorRepositorio>;
    async fn borrar(&self, nombre: &str) -> Result<(), ErrorRepositorio>;
}
