//! Lo que los avisos push necesitan de fuera (spec 12c).

use async_trait::async_trait;
use domain::Fecha;
use uuid::Uuid;

use crate::{ErrorRepositorio, Miembro};

/// Lo que viaja en la tarea programada: ni el código ni datos de nadie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tarea {
    pub barberia: Uuid,
    pub cita: Uuid,
    /// Segundos UTC en que empezaba la cita al programarla.
    pub inicio: i64,
    pub revisar: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aviso {
    pub titulo: String,
    pub cuerpo: String,
    pub cita: Uuid,
    /// Pantalla que abre al tocarlo. El del cliente no la trae: la guarda su celular.
    pub ruta: Option<String>,
}

/// Lo que el equipo quiere saber de una cita.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NovedadDeEquipo {
    Reservada,
    Cancelada,
    /// Lo que tenía antes la cita.
    HoraCambiada {
        fecha: Fecha,
        minuto: u16,
        barbero: Uuid,
    },
}

/// Un dispositivo del equipo y lo que se le cuenta.
#[derive(Debug, Clone)]
pub struct AlEquipo {
    pub token: String,
    /// El primero del cliente, sin apellido.
    pub nombre: String,
    pub servicio: String,
    pub fecha: Fecha,
    pub minuto: u16,
    pub slug: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entrega {
    Entregada,
    /// El dispositivo ya no existe.
    Desaparecida,
}

/// Sin tokens ni datos personales: va al registro.
#[derive(Debug, Clone, thiserror::Error)]
#[error("{0}")]
pub struct ErrorAviso(pub String);

#[derive(Debug, Clone)]
pub struct CitaAviso {
    pub barberia: String,
    pub fecha: Fecha,
    pub minuto: u16,
    /// Segundos UTC.
    pub inicio: i64,
    pub plazo_h: i32,
    pub en_pie: bool,
    pub asiste: bool,
}

#[derive(Debug, Clone)]
pub struct Suscrito {
    pub token: String,
    /// Inicio de la cita ya recordada a este dispositivo.
    pub recordado_de: Option<i64>,
}

#[async_trait]
pub trait EnviadorDeAvisos: Send + Sync {
    async fn enviar(&self, token: &str, aviso: &Aviso) -> Result<Entrega, ErrorAviso>;
}

#[async_trait]
pub trait ProgramadorDeRecordatorios: Send + Sync {
    async fn programar(&self, tarea: &Tarea, cuando: i64) -> Result<(), ErrorAviso>;
}

#[async_trait]
pub trait RepositorioAvisos: Send + Sync {
    async fn cita(&self, barberia: Uuid, cita: Uuid)
    -> Result<Option<CitaAviso>, ErrorRepositorio>;

    /// Limpia las pasadas y deja como máximo 3 por cita.
    async fn guardar(
        &self,
        barberia: Uuid,
        cita: Uuid,
        token: &str,
    ) -> Result<(), ErrorRepositorio>;

    async fn quitar(&self, barberia: Uuid, cita: Uuid, token: &str)
    -> Result<(), ErrorRepositorio>;

    async fn suscritos(
        &self,
        barberia: Uuid,
        cita: Uuid,
    ) -> Result<Vec<Suscrito>, ErrorRepositorio>;

    async fn recordado(
        &self,
        barberia: Uuid,
        cita: Uuid,
        token: &str,
        inicio: i64,
    ) -> Result<(), ErrorRepositorio>;

    /// Los dispositivos del dueño, del barbero de la cita y del de `tambien`,
    /// menos los de `excepto`.
    async fn equipo(
        &self,
        barberia: Uuid,
        cita: Uuid,
        excepto: Option<Uuid>,
        tambien: Option<Uuid>,
    ) -> Result<Vec<AlEquipo>, ErrorRepositorio>;

    /// Cuántos esperan el cupo de esa cita.
    async fn en_espera(&self, barberia: Uuid, cita: Uuid) -> Result<u32, ErrorRepositorio>;

    async fn olvidar_equipo(
        &self,
        barberia: Uuid,
        cita: Uuid,
        token: &str,
    ) -> Result<(), ErrorRepositorio>;
}

/// Los dispositivos de quien tiene sesión: solo los suyos.
#[async_trait]
pub trait RepositorioAvisosEquipo: Send + Sync {
    /// Deja como máximo 5 por usuario.
    async fn guardar_dispositivo(&self, m: &Miembro, token: &str) -> Result<(), ErrorRepositorio>;

    async fn quitar_dispositivo(&self, m: &Miembro, token: &str) -> Result<(), ErrorRepositorio>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CambioDeCita {
    Movida,
    Cancelada,
}

/// Lo que la agenda y las reservas cuentan de una cita. Nunca falla.
#[async_trait]
pub trait AvisosDeCambios: Send + Sync {
    async fn cambio(&self, barberia: Uuid, cita: Uuid, cambio: CambioDeCita);

    /// Mueve el recordatorio del cliente sin avisarle: el cambio lo hizo él.
    async fn reprogramar(&self, _barberia: Uuid, _cita: Uuid) {}

    /// La ficha de esa cita cambió: replanear su recordatorio para volver.
    async fn volver(&self, _barberia: Uuid, _cita: Uuid) {}

    /// Esa cita quedó atendida: si completó una tarjeta, se avisa.
    async fn premio(&self, _barberia: Uuid, _cita: Uuid) {}

    /// Al equipo; `autor` es quien lo hizo y no necesita enterarse.
    async fn equipo(
        &self,
        _barberia: Uuid,
        _cita: Uuid,
        _que: NovedadDeEquipo,
        _autor: Option<Uuid>,
    ) {
    }
}

pub struct SinAvisos;

#[async_trait]
impl AvisosDeCambios for SinAvisos {
    async fn cambio(&self, _: Uuid, _: Uuid, _: CambioDeCita) {}
}
