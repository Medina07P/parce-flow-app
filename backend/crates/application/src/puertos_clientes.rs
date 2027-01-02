use async_trait::async_trait;
use domain::{EstadoCita, Fecha, FilaExportada, ResumenCliente};
use uuid::Uuid;

use crate::{ErrorRepositorio, Miembro};

#[derive(Debug, Clone)]
pub struct ClienteFila {
    pub id: Uuid,
    pub nombre: String,
    pub apellido: String,
    pub celular: String,
    pub ultima_visita: Option<Fecha>,
}

#[derive(Debug, Clone)]
pub struct CitaCliente {
    pub id: Uuid,
    pub barbero_id: Uuid,
    pub fecha: Fecha,
    pub minuto: u16,
    pub servicio: String,
    pub barbero: String,
    pub precio: i64,
    pub estado: EstadoCita,
    /// Sigue en pie y no ha llegado su hora.
    pub por_venir: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Nota {
    pub texto: String,
    /// El barbero que la cambió; `None` es el dueño.
    pub autor: Option<String>,
    /// `None` si nunca se ha escrito.
    pub cambiada: Option<Fecha>,
}

pub struct FichaCliente {
    pub cliente: ClienteFila,
    pub nota: Nota,
    pub resumen: ResumenCliente,
    /// De la más reciente a la más antigua.
    pub citas: Vec<CitaCliente>,
}

/// La ficha de una cita que el miembro alcanza a ver.
pub struct CitaConFicha {
    pub cliente: Option<Uuid>,
    /// La cuenta del barbero que la atiende.
    pub usuario_del_barbero: Option<Uuid>,
}

pub struct OrdenNota {
    pub clave: Uuid,
    /// Lo que se estaba viendo.
    pub vista: String,
    pub nueva: String,
}

pub struct OrdenCliente {
    pub clave: Uuid,
    pub nombre: String,
    pub apellido: String,
    pub celular: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoEdicion {
    Hecho,
    Repetido,
    /// El celular ya es de la ficha de esta persona.
    CelularDe(String),
    NoExiste,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultadoNota {
    Hecho,
    Repetido,
    Cambio,
    NoExiste,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Borrado {
    Hecho,
    Repetido,
    ConCitas,
    NoExiste,
}

#[async_trait]
pub trait RepositorioClientes: Send + Sync {
    /// Hasta `tope` fichas desde `salto`, la visitada más recientemente primero.
    async fn lista(
        &self,
        m: &Miembro,
        buscar: &str,
        salto: i64,
        tope: i64,
    ) -> Result<Vec<ClienteFila>, ErrorRepositorio>;
    /// Cuántas fichas tiene la barbería.
    async fn total(&self, m: &Miembro) -> Result<i64, ErrorRepositorio>;
    async fn cliente(&self, m: &Miembro, id: Uuid)
    -> Result<Option<ClienteFila>, ErrorRepositorio>;
    async fn historial(&self, m: &Miembro, id: Uuid) -> Result<Vec<CitaCliente>, ErrorRepositorio>;
    async fn nota(&self, m: &Miembro, id: Uuid) -> Result<Option<Nota>, ErrorRepositorio>;
    async fn de_cita(
        &self,
        m: &Miembro,
        cita: Uuid,
    ) -> Result<Option<CitaConFicha>, ErrorRepositorio>;
    async fn guardar_nota(
        &self,
        m: &Miembro,
        id: Uuid,
        orden: &OrdenNota,
    ) -> Result<ResultadoNota, ErrorRepositorio>;
    /// Todos, por nombre. Deja constancia de quién los pidió.
    async fn exportar(&self, m: &Miembro) -> Result<Vec<FilaExportada>, ErrorRepositorio>;
    async fn editar(
        &self,
        m: &Miembro,
        id: Uuid,
        orden: &OrdenCliente,
    ) -> Result<ResultadoEdicion, ErrorRepositorio>;
    async fn anonimizar(
        &self,
        m: &Miembro,
        id: Uuid,
        clave: Uuid,
    ) -> Result<Borrado, ErrorRepositorio>;
}

/// Deja constancia, fuera de la base, de a quién se borró (RS-05).
#[async_trait]
pub trait RegistroDeBorrados: Send + Sync {
    async fn anotar(&self, barberia: Uuid, cliente: Uuid) -> Result<(), ErrorRepositorio>;
}
