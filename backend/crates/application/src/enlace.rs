//! El enlace privado de una cita (spec 07f, §3). Sin sesión: el código es la llave.

use std::sync::Arc;

use async_trait::async_trait;
use domain::{
    Calificable, Cortesia, EstadoBarberia, EstadoCita, Fecha, QuienCancela, Respuesta, antes_de,
    calificable, cancelar_desde_enlace, confirmar_asistencia, estrellas_validas, leer_comentario,
};
use uuid::Uuid;

use crate::{
    Avance, AvisosDeCambios, ErrorAcceso, ErrorRepositorio, FidelidadPublica, NovedadDeEquipo,
    Reloj, SenalDeCambios, SinAvisos, SinSenal,
};

pub trait FirmaDeEnlaces: Send + Sync {
    fn codigo(&self, barberia: Uuid, cita: Uuid) -> String;
    /// `None` si no lo firmó este servidor.
    fn leer(&self, codigo: &str) -> Option<(Uuid, Uuid)>;
}

/// Lo que se puede mostrar a quien tiene el enlace: ni apellido, ni celular, ni nota.
#[derive(Debug, Clone)]
pub struct CitaEnlace {
    /// Para reservar otra.
    pub slug: String,
    pub barberia: String,
    /// Nombre del archivo.
    pub logo: Option<String>,
    pub paleta: String,
    pub fondo: Option<String>,
    pub direccion: String,
    pub mapa: Option<String>,
    pub whatsapp: Option<String>,
    pub zona_horaria: String,
    pub moneda: String,
    pub plazo_h: i32,
    pub senal: Uuid,
    pub nombre: String,
    pub servicio_id: Uuid,
    /// En orden; `servicio_id` es el primero.
    pub servicios: Vec<Uuid>,
    /// Los nombres juntos: «Corte + Barba».
    pub servicio: String,
    pub barbero_id: Uuid,
    pub barbero: String,
    pub precio: i64,
    pub duracion_min: i32,
    pub fecha: Fecha,
    pub inicio: u16,
    /// `AAAA-MM-DDTHH:MM:SSZ`.
    pub inicio_utc: String,
    pub estado: EstadoCita,
    pub cancelada_por: Option<QuienCancela>,
    pub asiste: bool,
    /// El equipo le cambió la hora alguna vez.
    pub movida: bool,
    pub paga_hasta: Fecha,
    pub suspendida: bool,
    pub en_prueba: bool,
    pub calificacion: Option<CalificacionHecha>,
}

#[derive(Debug, Clone)]
pub struct CalificacionHecha {
    pub estrellas: u8,
    pub comentario: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccionEnlace {
    Asistir,
    Cancelar,
}

#[async_trait]
pub trait RepositorioEnlace: Send + Sync {
    /// De una barbería. Las que no existen o están anonimizadas no llegan.
    async fn citas(
        &self,
        barberia: Uuid,
        citas: &[Uuid],
    ) -> Result<Vec<(Uuid, CitaEnlace)>, ErrorRepositorio>;

    async fn cita(
        &self,
        barberia: Uuid,
        cita: Uuid,
    ) -> Result<Option<CitaEnlace>, ErrorRepositorio> {
        Ok(self.citas(barberia, &[cita]).await?.pop().map(|(_, c)| c))
    }

    /// Aplica y audita solo si sigue en pie y empieza en `inicio_utc`; `false` si ya cambió.
    async fn aplicar(
        &self,
        barberia: Uuid,
        cita: Uuid,
        accion: AccionEnlace,
        inicio_utc: &str,
    ) -> Result<bool, ErrorRepositorio>;

    /// Guarda y audita; `false` si ya estaba calificada o dejó de estar atendida.
    async fn calificar(
        &self,
        barberia: Uuid,
        cita: Uuid,
        estrellas: u8,
        comentario: &str,
    ) -> Result<bool, ErrorRepositorio>;
}

pub struct VistaEnlace {
    pub cita: CitaEnlace,
    pub hoy: Fecha,
    pub pasada: bool,
    /// Todavía se puede cancelar.
    pub en_plazo: bool,
    pub cancelar_hasta: (Fecha, u16),
    pub calificable: Calificable,
    pub recibe_reservas: bool,
    /// Solo en una cita atendida.
    pub fidelidad: Option<Avance>,
    /// Con el programa encendido se ofrece avisar de los premios.
    pub anuncia_premios: bool,
}

pub struct Enlaces {
    repositorio: Arc<dyn RepositorioEnlace>,
    firma: Arc<dyn FirmaDeEnlaces>,
    reloj: Arc<dyn Reloj>,
    senal: Arc<dyn SenalDeCambios>,
    avisos: Arc<dyn AvisosDeCambios>,
    fidelidad: Option<Arc<dyn FidelidadPublica>>,
}

impl Enlaces {
    pub fn new(
        repositorio: Arc<dyn RepositorioEnlace>,
        firma: Arc<dyn FirmaDeEnlaces>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self {
            repositorio,
            firma,
            reloj,
            senal: Arc::new(SinSenal),
            avisos: Arc::new(SinAvisos),
            fidelidad: None,
        }
    }

    /// Para que el equipo se entere.
    pub fn con_avisos(mut self, avisos: Arc<dyn AvisosDeCambios>) -> Self {
        self.avisos = avisos;
        self
    }

    pub fn con_fidelidad(mut self, fidelidad: Arc<dyn FidelidadPublica>) -> Self {
        self.fidelidad = Some(fidelidad);
        self
    }

    /// La cortesía de cumpleaños de la barbería, si la da.
    pub async fn cortesia(&self, barberia: Uuid) -> Result<Option<Cortesia>, ErrorAcceso> {
        match &self.fidelidad {
            Some(f) => Ok(f.cortesia(barberia).await?),
            None => Ok(None),
        }
    }

    pub async fn avance(&self, barberia: Uuid, cita: Uuid) -> Result<Option<Avance>, ErrorAcceso> {
        match &self.fidelidad {
            Some(f) => Ok(f.avance(barberia, cita).await?),
            None => Ok(None),
        }
    }

    pub fn con_senal(mut self, senal: Arc<dyn SenalDeCambios>) -> Self {
        self.senal = senal;
        self
    }

    pub fn codigo(&self, barberia: Uuid, cita: Uuid) -> String {
        self.firma.codigo(barberia, cita)
    }

    pub async fn ver(&self, codigo: &str) -> Result<VistaEnlace, ErrorAcceso> {
        let (barberia, id) = self.leer(codigo)?;
        self.vista(barberia, id).await
    }

    pub async fn confirmar(&self, codigo: &str, visto: &str) -> Result<VistaEnlace, ErrorAcceso> {
        self.actuar(codigo, visto, AccionEnlace::Asistir).await
    }

    pub async fn cancelar(&self, codigo: &str, visto: &str) -> Result<VistaEnlace, ErrorAcceso> {
        self.actuar(codigo, visto, AccionEnlace::Cancelar).await
    }

    pub async fn calificar(
        &self,
        codigo: &str,
        estrellas: i64,
        comentario: &str,
    ) -> Result<VistaEnlace, ErrorAcceso> {
        let (barberia, id) = self.leer(codigo)?;
        let vista = self.vista(barberia, id).await?;
        match vista.calificable {
            Calificable::Hecha => return Ok(vista),
            Calificable::Vencida => return Err(ErrorAcceso::PlazoVencido),
            Calificable::No => return Err(ErrorAcceso::CitaNoCalificable),
            Calificable::Disponible => {}
        }
        let estrellas = u8::try_from(estrellas)
            .ok()
            .filter(|n| estrellas_validas((*n).into()))
            .ok_or(ErrorAcceso::DatoNoValido("estrellas"))?;
        let comentario =
            leer_comentario(comentario).ok_or(ErrorAcceso::DatoNoValido("comentario"))?;
        if !self
            .repositorio
            .calificar(barberia, id, estrellas, &comentario)
            .await?
        {
            // Dos envíos a la vez: el segundo encuentra que ya está.
            let ahora = self.vista(barberia, id).await?;
            return match ahora.calificable {
                Calificable::Hecha => Ok(ahora),
                _ => Err(ErrorAcceso::CitaNoCalificable),
            };
        }
        self.senal.avisar(vista.cita.senal).await;
        self.vista(barberia, id).await
    }

    pub async fn vistas(
        &self,
        barberia: Uuid,
        citas: &[Uuid],
    ) -> Result<Vec<(Uuid, VistaEnlace)>, ErrorAcceso> {
        let citas = self.repositorio.citas(barberia, citas).await?;
        Ok(citas
            .into_iter()
            .map(|(id, cita)| (id, self.armar(cita)))
            .collect())
    }

    /// Qué barbería y qué cita dice el código.
    pub fn leer(&self, codigo: &str) -> Result<(Uuid, Uuid), ErrorAcceso> {
        self.firma.leer(codigo).ok_or(ErrorAcceso::CitaNoEncontrada)
    }

    async fn vista(&self, barberia: Uuid, id: Uuid) -> Result<VistaEnlace, ErrorAcceso> {
        let cita = self
            .repositorio
            .cita(barberia, id)
            .await?
            .ok_or(ErrorAcceso::CitaNoEncontrada)?;
        let mut vista = self.armar(cita);
        if let Some(f) = &self.fidelidad {
            vista.anuncia_premios = f.anuncio(barberia).await?.is_some();
            if vista.cita.estado == EstadoCita::Completada {
                vista.fidelidad = f.avance(barberia, id).await?;
            }
        }
        Ok(vista)
    }

    fn armar(&self, cita: CitaEnlace) -> VistaEnlace {
        let empieza = (cita.fecha, cita.inicio);
        let zona = &cita.zona_horaria;
        // Validado al guardarse: de 0 a 48 horas.
        let plazo_min = cita.plazo_h * 60;
        let hoy = self.reloj.hoy(zona);
        let recibe =
            EstadoBarberia::calcular(hoy, cita.paga_hasta, cita.suspendida, cita.en_prueba)
                .recibe_reservas();
        VistaEnlace {
            calificable: calificable(
                cita.estado,
                hoy.dias() - cita.fecha.dias(),
                cita.calificacion.is_some(),
                recibe,
            ),
            recibe_reservas: recibe,
            fidelidad: None,
            anuncia_premios: false,
            hoy,
            pasada: self.reloj.ahora(zona, 0) >= empieza,
            en_plazo: self.reloj.ahora(zona, plazo_min) <= empieza,
            cancelar_hasta: antes_de(
                cita.fecha,
                cita.inicio,
                u32::try_from(plazo_min).unwrap_or(0),
            ),
            cita,
        }
    }

    async fn actuar(
        &self,
        codigo: &str,
        visto: &str,
        accion: AccionEnlace,
    ) -> Result<VistaEnlace, ErrorAcceso> {
        let (barberia, id) = self.leer(codigo)?;
        let vista = self.vista(barberia, id).await?;
        match decidir(&vista, accion) {
            Respuesta::Repetida => return Ok(vista),
            Respuesta::PlazoVencido => return Err(ErrorAcceso::PlazoVencido),
            Respuesta::NoValida => return Err(ErrorAcceso::CitaCambio),
            Respuesta::Aplicar => {}
        }
        if vista.cita.inicio_utc != visto {
            return Err(ErrorAcceso::CitaCambio);
        }
        if !self
            .repositorio
            .aplicar(barberia, id, accion, visto)
            .await?
        {
            // Dos toques a la vez: el segundo encuentra que ya está.
            let ahora = self.vista(barberia, id).await?;
            return match decidir(&ahora, accion) {
                Respuesta::Repetida => Ok(ahora),
                _ => Err(ErrorAcceso::CitaCambio),
            };
        }
        self.senal.avisar(vista.cita.senal).await;
        if matches!(accion, AccionEnlace::Cancelar) {
            self.avisos
                .equipo(barberia, id, NovedadDeEquipo::Cancelada, None)
                .await;
        }
        self.vista(barberia, id).await
    }
}

fn decidir(v: &VistaEnlace, accion: AccionEnlace) -> Respuesta {
    match accion {
        AccionEnlace::Asistir => confirmar_asistencia(v.cita.estado, v.cita.asiste, v.pasada),
        AccionEnlace::Cancelar => cancelar_desde_enlace(v.cita.estado, v.pasada, v.en_plazo),
    }
}
