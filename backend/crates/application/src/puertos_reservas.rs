//! Puertos de la reserva en línea.

use crate::Redes;
use async_trait::async_trait;
use domain::{Fecha, Jornada, Periodo};
use uuid::Uuid;

use crate::{ErrorRepositorio, LineaServicio, MiPagina, Publicacion};

#[derive(Debug, Clone)]
pub struct Local {
    pub id: Uuid,
    pub nombre: String,
    pub whatsapp: Option<String>,
    pub zona_horaria: String,
    pub moneda: String,
    pub paga_hasta: Fecha,
    pub suspendida: bool,
    pub en_prueba: bool,
    pub intervalo_min: i32,
    pub confirma_sola: bool,
    pub anticipacion_min: i32,
    /// Documento de la señal de cambios.
    pub senal: Uuid,
    /// Lo que el dueño publica de su barbería (spec 13).
    pub pagina: MiPagina,
}

#[derive(Debug, Clone)]
pub struct ServicioPublico {
    pub id: Uuid,
    pub nombre: String,
    pub duracion_min: i32,
    pub precio: i64,
}

#[derive(Debug, Clone)]
pub struct BarberoPublico {
    pub id: Uuid,
    pub nombre: String,
    pub color: i32,
    pub identificador: String,
    pub descripcion: String,
    pub especialidades: Vec<String>,
    pub redes: Redes,
    pub foto: Option<String>,
    pub servicios: Vec<Uuid>,
    pub jornadas: Vec<Jornada>,
    /// Con un decimal; `None` sin calificaciones.
    pub promedio: Option<f64>,
    pub calificaciones: u32,
}

#[derive(Debug, Clone)]
pub struct Opinion {
    pub estrellas: u8,
    /// Primer nombre; vacío si se anonimizó.
    pub nombre: String,
    /// Vacío si no dejó o si está oculto.
    pub comentario: String,
    /// `AAAA-MM` en la zona de la barbería.
    pub mes: String,
}

#[derive(Debug, Clone, Default)]
pub struct Opiniones {
    pub promedio: Option<f64>,
    pub total: u32,
    pub lista: Vec<Opinion>,
    pub hay_mas: bool,
}

/// Solo lo visible y activo.
#[derive(Debug, Clone, Default)]
pub struct Oferta {
    pub servicios: Vec<ServicioPublico>,
    pub barberos: Vec<BarberoPublico>,
}

/// Lo que ocupa a un barbero en una fecha, en minutos de la zona de la barbería.
#[derive(Debug, Clone, Default)]
pub struct Ocupacion {
    /// Aprobados: los suyos y los de toda la barbería.
    pub permisos: Vec<Periodo>,
    pub ocupados: Vec<(u16, u16)>,
    /// Citas no canceladas ese día.
    pub citas: u32,
}

#[derive(Debug, Clone)]
pub struct NuevaCita {
    pub clave: Uuid,
    pub barbero: Uuid,
    /// En orden y con lo que cuesta cada uno.
    pub servicios: Vec<LineaServicio>,
    pub fecha: Fecha,
    pub inicio: u16,
    /// Totales.
    pub duracion_min: i32,
    pub precio: i64,
    pub confirmada: bool,
    pub nombre: String,
    pub apellido: String,
    pub celular: String,
    pub nota: String,
    pub autorizacion: &'static str,
    /// (día, mes).
    pub cumple: Option<(u8, u8)>,
    pub volver: bool,
}

#[derive(Debug, Clone)]
pub struct NuevaEspera {
    pub fecha: Fecha,
    pub nombre: String,
    pub celular: String,
    /// `None` es «Cualquiera».
    pub barbero: Option<Uuid>,
    pub servicios: Vec<Uuid>,
    pub autorizacion: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AltaDeEspera {
    /// También si ese celular ya estaba ese día.
    Anotada,
    /// El celular ya espera en el máximo de días.
    Limite,
}

/// Lo que se le muestra a quien reservó. Sin nombre: el rol público no puede leerlo.
#[derive(Debug, Clone)]
pub struct Cita {
    pub id: Uuid,
    pub barberia_id: Uuid,
    pub barbero: String,
    pub servicio: String,
    pub fecha: Fecha,
    pub inicio: u16,
    /// `AAAA-MM-DDTHH:MM:SSZ`.
    pub inicio_utc: String,
    pub duracion_min: i32,
    pub precio: i64,
    pub confirmada: bool,
}

#[derive(Debug, Clone)]
pub enum AltaDeCita {
    /// También cuando la clave ya estaba: se devuelve la misma cita.
    Creada(Cita),
    FranjaOcupada,
    /// El celular ya tiene el máximo de citas futuras.
    Limite,
}

/// El cambio de hora, con lo que tenía la cita para no pisar otro cambio.
#[derive(Debug, Clone)]
pub struct NuevoHorario {
    pub cita: Uuid,
    pub barbero: Uuid,
    pub fecha: Fecha,
    pub inicio: u16,
    pub duracion_min: i32,
    pub confirmada: bool,
    /// `AAAA-MM-DDTHH:MM:SSZ`.
    pub inicio_antes: String,
    pub barbero_antes: Uuid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CambioDeHorario {
    Hecho,
    /// La tomó otra persona: la cita queda como estaba.
    FranjaOcupada,
    /// La cita ya no está como se vio.
    CitaCambio,
}

#[async_trait]
pub trait RepositorioReservas: Send + Sync {
    async fn local(&self, slug: &str) -> Result<Option<Local>, ErrorRepositorio>;

    async fn oferta(&self, local: Uuid) -> Result<Oferta, ErrorRepositorio>;

    /// El portafolio de un barbero, de lo más reciente a lo más antiguo.
    async fn publicaciones(
        &self,
        local: Uuid,
        barbero: Uuid,
    ) -> Result<Vec<Publicacion>, ErrorRepositorio>;

    /// De la más reciente a la más antigua; `pagina` empieza en 0.
    async fn opiniones(
        &self,
        local: Uuid,
        barbero: Uuid,
        pagina: u32,
    ) -> Result<Opiniones, ErrorRepositorio>;

    /// `salvo` es una cita que no cuenta como ocupada: la que se está cambiando.
    async fn ocupacion(
        &self,
        local: Uuid,
        barbero: Uuid,
        fecha: Fecha,
        zona_horaria: &str,
        salvo: Option<Uuid>,
    ) -> Result<Ocupacion, ErrorRepositorio>;

    async fn anotar_espera(
        &self,
        local: Uuid,
        nueva: &NuevaEspera,
    ) -> Result<AltaDeEspera, ErrorRepositorio>;

    async fn por_clave(&self, local: Uuid, clave: Uuid) -> Result<Option<Cita>, ErrorRepositorio>;

    /// Crea la ficha del cliente si no existe, la cita y su auditoría, en una transacción
    /// que además aplica el límite de citas y la clave de idempotencia.
    async fn crear(&self, local: &Local, nueva: &NuevaCita)
    -> Result<AltaDeCita, ErrorRepositorio>;

    /// Cambia y audita en una transacción.
    async fn cambiar_hora(
        &self,
        local: &Local,
        nuevo: &NuevoHorario,
    ) -> Result<CambioDeHorario, ErrorRepositorio>;
}

#[async_trait]
pub trait VerificadorHumano: Send + Sync {
    /// `false` si el comprobante no sirve o el servicio no responde.
    async fn verificar(&self, comprobante: &str, ip: &str) -> bool;
}
