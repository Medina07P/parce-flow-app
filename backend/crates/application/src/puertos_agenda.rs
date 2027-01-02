//! Lo que necesitan los casos de uso de la agenda.

use async_trait::async_trait;
use domain::{EstadoCita, EstadoPermiso, Fecha, Medio, Periodo, PermisosBarbero, QuienCancela};
use uuid::Uuid;

use crate::Miembro;
use crate::puertos::ErrorRepositorio;

/// Un servicio con lo que se cobra y dura en una cita.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineaServicio {
    pub servicio: Uuid,
    pub duracion_min: u16,
    pub precio: i64,
}

/// Lo mismo, como quedó guardado en la cita.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServicioDeCita {
    pub id: Uuid,
    pub nombre: String,
    pub duracion_min: u16,
    pub precio: i64,
}

#[derive(Debug, Clone)]
pub struct CitaAgenda {
    pub id: Uuid,
    pub barbero_id: Uuid,
    pub servicio_id: Uuid,
    /// Fecha y minuto de inicio en la zona de la barbería.
    pub fecha: Fecha,
    pub minuto: u16,
    pub duracion_min: u16,
    /// Lo que ocupa de verdad: menos que la duración si se marcó la asistencia antes del fin.
    pub ocupa_min: u16,
    pub nombre: String,
    pub apellido: String,
    /// Los nombres juntos: «Corte + Barba».
    pub servicio: String,
    /// En orden; `servicio_id` es el primero.
    pub servicios: Vec<ServicioDeCita>,
    pub precio: i64,
    pub nota: String,
    pub estado: EstadoCita,
    pub celular: Option<String>,
    pub cancelada_por: Option<QuienCancela>,
    /// Sigue en pie dentro de un permiso aprobado. Lo calcula el caso de uso.
    pub en_permiso: bool,
    /// El cliente dijo desde su enlace que asiste.
    pub asiste: bool,
    /// Las que dio el cliente, si la calificó.
    pub estrellas: Option<u8>,
    /// Se atendió con la caja encendida.
    pub en_caja: bool,
    pub medio_pago: Option<Medio>,
    /// Veces que el cliente no asistió en esta barbería.
    pub inasistencias: u32,
    /// Del enlace de la cita, para escribirle. Lo pone el caso de uso.
    pub codigo: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Columna {
    pub id: Uuid,
    pub nombre: String,
    pub color: u8,
    /// Tramos en que trabaja ese día, en minutos.
    pub turnos: Vec<(u16, u16)>,
    /// El descanso de la jornada de ese día.
    pub descanso: Option<(u16, u16)>,
    /// Permisos aprobados de ese día; todo el día es `(0, 1440)`.
    pub permisos: Vec<(u16, u16)>,
}

/// Un cliente que se ofrece al anotar una cita.
#[derive(Debug, Clone)]
pub struct ClienteSugerido {
    pub id: Uuid,
    pub nombre: String,
    pub apellido: String,
    pub celular: String,
}

#[derive(Debug, Clone, Copy)]
pub struct OrdenCambio {
    pub cita: Uuid,
    /// El estado que la pantalla tenía.
    pub visto: EstadoCita,
    pub hacia: EstadoCita,
    /// Identificador del dispositivo: se aplica una sola vez.
    pub clave: Uuid,
    /// Cuántos minutos hace del toque; sin conexión llega tarde.
    pub hace_min: u32,
    /// Minutos que queda ocupando; `None`, la duración acordada. Lo pone el caso de uso.
    pub ocupa: Option<u16>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resultado {
    Hecho,
    Repetido,
    CambioAntes,
    FranjaOcupada,
    /// Ya se le pagó al barbero.
    Pagada,
}

/// Lo que la pantalla mostraba de la cita.
#[derive(Debug, Clone, Copy)]
pub struct Visto {
    pub estado: EstadoCita,
    pub barbero: Uuid,
    pub fecha: Fecha,
    pub minuto: u16,
}

/// Una cita anotada desde el panel, ya validada.
#[derive(Debug, Clone)]
pub struct NuevaCitaPanel {
    pub clave: Uuid,
    pub barbero: Uuid,
    /// En orden y con lo que cuesta cada uno.
    pub servicios: Vec<LineaServicio>,
    pub fecha: Fecha,
    pub minuto: u16,
    /// Totales.
    pub duracion_min: u16,
    pub precio: i64,
    pub nombre: String,
    pub apellido: String,
    /// Sin celular no hay ficha de cliente.
    pub celular: Option<String>,
    pub nota: String,
}

#[derive(Debug, Clone)]
pub struct Movida {
    pub clave: Uuid,
    pub cita: Uuid,
    pub barbero: Uuid,
    /// `None` si la cita conserva los suyos.
    pub servicios: Option<Vec<LineaServicio>>,
    pub fecha: Fecha,
    pub minuto: u16,
    pub duracion_min: u16,
    pub precio: i64,
    pub visto: Visto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AltaPanel {
    Creada(Uuid),
    FranjaOcupada,
}

/// El permiso ya lo comprobó el caso de uso. Cada escritura queda auditada.
#[derive(Debug, Clone)]
pub struct EnEspera {
    pub id: Uuid,
    pub nombre: String,
    /// `None` para quien no ve celulares.
    pub celular: Option<String>,
    /// Los nombres, unidos con « + ».
    pub servicio: String,
    /// `None` es «Cualquiera».
    pub barbero: Option<String>,
}

#[async_trait]
pub trait RepositorioAgenda: Send + Sync {
    /// De ese día, en orden de llegada; solo lo que ese miembro alcanza.
    async fn espera(&self, m: &Miembro, fecha: Fecha) -> Result<Vec<EnEspera>, ErrorRepositorio>;

    /// `false` si no la alcanza o no existe.
    async fn quitar_espera(&self, m: &Miembro, id: Uuid) -> Result<bool, ErrorRepositorio>;

    /// Ficha y permisos de quien pide, si es barbero y tiene ficha.
    async fn yo(&self, m: &Miembro) -> Result<Option<(Uuid, PermisosBarbero)>, ErrorRepositorio>;
    async fn columnas(&self, m: &Miembro, fecha: Fecha) -> Result<Vec<Columna>, ErrorRepositorio>;
    /// Las del día, por hora.
    async fn citas(&self, m: &Miembro, fecha: Fecha) -> Result<Vec<CitaAgenda>, ErrorRepositorio>;
    /// (barbero, período, estado); sin barbero es de toda la barbería.
    async fn permiso(
        &self,
        m: &Miembro,
        id: Uuid,
    ) -> Result<Option<(Option<Uuid>, Periodo, EstadoPermiso)>, ErrorRepositorio>;
    /// Las de esos días, por hora.
    async fn citas_entre(
        &self,
        m: &Miembro,
        desde: Fecha,
        hasta: Fecha,
    ) -> Result<Vec<CitaAgenda>, ErrorRepositorio>;
    /// Las reservadas de hoy en adelante, por fecha.
    async fn solicitudes(&self, m: &Miembro) -> Result<Vec<CitaAgenda>, ErrorRepositorio>;
    async fn cita(&self, m: &Miembro, id: Uuid) -> Result<Option<CitaAgenda>, ErrorRepositorio>;
    /// Hasta 5. Uno de los dos textos llega vacío. El barbero solo alcanza los suyos.
    async fn buscar_clientes(
        &self,
        m: &Miembro,
        texto: &str,
        digitos: &str,
    ) -> Result<Vec<ClienteSugerido>, ErrorRepositorio>;
    async fn cambiar_estado(
        &self,
        m: &Miembro,
        orden: &OrdenCambio,
    ) -> Result<Resultado, ErrorRepositorio>;
    /// `None` si el barbero no tiene acceso de barbero.
    async fn permisos_de(
        &self,
        m: &Miembro,
        barbero: Uuid,
    ) -> Result<Option<PermisosBarbero>, ErrorRepositorio>;
    async fn guardar_permisos(
        &self,
        m: &Miembro,
        barbero: Uuid,
        permisos: PermisosBarbero,
    ) -> Result<bool, ErrorRepositorio>;
    async fn senal(&self, m: &Miembro) -> Result<Uuid, ErrorRepositorio>;
    async fn caja_activa(&self, m: &Miembro) -> Result<bool, ErrorRepositorio>;
    /// `CambioAntes` si la cita ya no está atendida en caja o no tiene valor.
    async fn anotar_pago(
        &self,
        m: &Miembro,
        cita: Uuid,
        medio: Medio,
    ) -> Result<Resultado, ErrorRepositorio>;
    /// En el orden pedido, si el barbero está activo y hace todos esos servicios activos.
    async fn oferta(
        &self,
        m: &Miembro,
        barbero: Uuid,
        servicios: &[Uuid],
    ) -> Result<Option<Vec<LineaServicio>>, ErrorRepositorio>;
    /// La cita que se creó con esa clave.
    async fn por_clave(
        &self,
        m: &Miembro,
        clave: Uuid,
    ) -> Result<Option<CitaAgenda>, ErrorRepositorio>;
    async fn agendar(
        &self,
        m: &Miembro,
        nueva: &NuevaCitaPanel,
    ) -> Result<AltaPanel, ErrorRepositorio>;
    /// Cero si el celular no es de un cliente o nunca ha faltado.
    async fn faltas_de_celular(&self, m: &Miembro, celular: &str) -> Result<u32, ErrorRepositorio>;
    /// Solo mueve si la cita sigue como se veía.
    async fn mover(&self, m: &Miembro, movida: &Movida) -> Result<Resultado, ErrorRepositorio>;
}
