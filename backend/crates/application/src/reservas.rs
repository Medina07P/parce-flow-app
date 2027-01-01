//! Reserva en línea, sin sesión.

use std::sync::Arc;

use domain::{
    Consulta, Cortesia, EstadoBarberia, Fecha, Libre, candidatos, cumple_valido, fecha_reservable,
    franjas_libres, leer_celular, leer_hora, nombre_valido, nota_valida,
    servicios_elegidos_validos, total_de_servicios, union_de_horas,
};
use uuid::Uuid;

use crate::Publicacion;
use crate::{
    AltaDeCita, Anuncio, BarberoPublico, Cita, ErrorAcceso, FidelidadPublica, LineaServicio, Local,
    NuevaCita, Ocupacion, Oferta, Opiniones, Reloj, RepositorioReservas, SenalDeCambios, SinSenal,
    VerificadorHumano,
};
use crate::{AvisosDeCambios, NovedadDeEquipo, RepositorioVolver, SinAvisos};
use crate::{DatosPagina, MiPagina};

mod cambio;
pub use cambio::{HorarioVisto, SolicitudCambio};

/// Versión del texto de autorización que acepta el cliente.
pub const AUTORIZACION_VERSION: &str = "2026-12-31.4";

/// Lo que ve el cliente al abrir el enlace.
pub struct Portada {
    pub local: Local,
    pub recibe_reservas: bool,
    pub hoy: Fecha,
    /// Vacía si la barbería no recibe reservas.
    pub oferta: Oferta,
    /// El programa, si está encendido y se puede reservar.
    pub fidelidad: Option<Anuncio>,
    /// La cortesía de cumpleaños, si la hay y se puede reservar.
    pub cumple: Option<Cortesia>,
    /// Si se ofrece la casilla «Avísame cuando me toque volver».
    pub volver: bool,
}

pub struct SolicitudCita {
    pub clave: Uuid,
    /// De 1 a 4, sin repetir.
    pub servicios: Vec<Uuid>,
    /// `None` es «Cualquiera».
    pub barbero: Option<Uuid>,
    pub fecha: String,
    pub hora: String,
    pub nombre: String,
    pub apellido: String,
    pub celular: String,
    pub nota: String,
    pub autoriza: bool,
    pub comprobante: String,
    /// (día, mes).
    pub cumple: Option<(u8, u8)>,
    /// Quiere que le recuerden volver.
    pub volver: bool,
}

pub struct Reservas {
    repositorio: Arc<dyn RepositorioReservas>,
    humano: Arc<dyn VerificadorHumano>,
    reloj: Arc<dyn Reloj>,
    senal: Arc<dyn SenalDeCambios>,
    avisos: Arc<dyn AvisosDeCambios>,
    fidelidad: Option<Arc<dyn FidelidadPublica>>,
    volver: Option<Arc<dyn RepositorioVolver>>,
}

/// Lo pedido y quienes pueden hacerlo.
struct Pedido {
    lineas: Vec<LineaServicio>,
    /// Sumadas.
    duracion_min: u16,
    precio: i64,
    barberos: Vec<BarberoPublico>,
}

impl Reservas {
    pub fn new(
        repositorio: Arc<dyn RepositorioReservas>,
        humano: Arc<dyn VerificadorHumano>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self {
            repositorio,
            humano,
            reloj,
            senal: Arc::new(SinSenal),
            avisos: Arc::new(SinAvisos),
            fidelidad: None,
            volver: None,
        }
    }

    /// Para que el equipo se entere.
    pub fn con_avisos(mut self, avisos: Arc<dyn AvisosDeCambios>) -> Self {
        self.avisos = avisos;
        self
    }

    pub fn con_senal(mut self, senal: Arc<dyn SenalDeCambios>) -> Self {
        self.senal = senal;
        self
    }

    pub fn con_fidelidad(mut self, fidelidad: Arc<dyn FidelidadPublica>) -> Self {
        self.fidelidad = Some(fidelidad);
        self
    }

    pub fn con_volver(mut self, volver: Arc<dyn RepositorioVolver>) -> Self {
        self.volver = Some(volver);
        self
    }

    pub async fn portada(&self, slug: &str) -> Result<Portada, ErrorAcceso> {
        let mut local = self.local(slug).await?;
        let recibe_reservas = self.recibe(&local);
        let oferta = if recibe_reservas {
            self.oferta(&local).await?
        } else {
            // Quedan el logo y los colores, para que se reconozca de quién es la página.
            local.pagina = MiPagina {
                datos: DatosPagina {
                    paleta: local.pagina.datos.paleta,
                    fondo: local.pagina.datos.fondo,
                    ..DatosPagina::default()
                },
                logo: local.pagina.logo,
                portada: None,
            };
            Oferta::default()
        };
        let fidelidad = match &self.fidelidad {
            Some(f) if recibe_reservas => f.anuncio(local.id).await?,
            _ => None,
        };
        let cumple = match &self.fidelidad {
            Some(f) if recibe_reservas => f.cortesia(local.id).await?,
            _ => None,
        };
        let volver = match &self.volver {
            Some(v) if recibe_reservas => v.ofrece(local.id).await?,
            _ => false,
        };
        Ok(Portada {
            volver,
            cumple,
            fidelidad,
            hoy: self.reloj.hoy(&local.zona_horaria),
            recibe_reservas,
            oferta,
            local,
        })
    }

    /// Minutos de inicio libres. Con «Cualquiera», los de cualquiera de ellos.
    /// Lo que un barbero muestra en su página. Sin acceso, como si no existiera.
    pub async fn trabajos(
        &self,
        slug: &str,
        identificador: &str,
    ) -> Result<Vec<Publicacion>, ErrorAcceso> {
        let (local, barbero) = self.barbero_visible(slug, identificador).await?;
        Ok(self.repositorio.publicaciones(local, barbero).await?)
    }

    pub async fn opiniones(
        &self,
        slug: &str,
        identificador: &str,
        pagina: u32,
    ) -> Result<Opiniones, ErrorAcceso> {
        let (local, barbero) = self.barbero_visible(slug, identificador).await?;
        Ok(self.repositorio.opiniones(local, barbero, pagina).await?)
    }

    /// La barbería y el barbero de una página pública que se puede ver.
    async fn barbero_visible(
        &self,
        slug: &str,
        identificador: &str,
    ) -> Result<(Uuid, Uuid), ErrorAcceso> {
        let local = self.local(slug).await?;
        if !self.recibe(&local) {
            return Err(ErrorAcceso::NoEncontrada);
        }
        let barbero = self
            .oferta(&local)
            .await?
            .barberos
            .into_iter()
            .find(|b| b.identificador == identificador)
            .ok_or(ErrorAcceso::NoEncontrada)?;
        Ok((local.id, barbero.id))
    }

    pub async fn horas(
        &self,
        slug: &str,
        servicios: &[Uuid],
        barbero: Option<Uuid>,
        fecha: &str,
    ) -> Result<Vec<u16>, ErrorAcceso> {
        let local = self.local(slug).await?;
        if !self.recibe(&local) {
            return Err(ErrorAcceso::NoRecibeReservas);
        }
        let fecha = leer_fecha(fecha)?;
        let pedido = self.pedido(&local, servicios, barbero).await?;
        if !fecha_reservable(self.reloj.hoy(&local.zona_horaria), fecha) {
            return Ok(Vec::new());
        }
        let ocupaciones = self.ocupaciones(&local, &pedido, fecha, None).await?;
        Ok(union_de_horas(&self.libres(
            &local,
            &pedido,
            fecha,
            &ocupaciones,
        )))
    }

    pub async fn reservar(
        &self,
        slug: &str,
        ip: &str,
        s: SolicitudCita,
    ) -> Result<Cita, ErrorAcceso> {
        let local = self.local(slug).await?;
        // Antes de todo: un reintento no puede gastar otra verificación.
        if let Some(cita) = self.repositorio.por_clave(local.id, s.clave).await? {
            return Ok(cita);
        }
        if !self.recibe(&local) {
            return Err(ErrorAcceso::NoRecibeReservas);
        }
        if !s.autoriza {
            return Err(ErrorAcceso::DatoNoValido("autorizacion"));
        }
        let nombre = nombre_valido(&s.nombre).ok_or(ErrorAcceso::DatoNoValido("nombre"))?;
        let apellido = nombre_valido(&s.apellido).ok_or(ErrorAcceso::DatoNoValido("apellido"))?;
        let celular = leer_celular(&s.celular).ok_or(ErrorAcceso::DatoNoValido("celular"))?;
        let nota = nota_valida(&s.nota).ok_or(ErrorAcceso::DatoNoValido("nota"))?;
        if s.cumple.is_some_and(|(dia, mes)| !cumple_valido(dia, mes)) {
            return Err(ErrorAcceso::DatoNoValido("cumple"));
        }
        let fecha = leer_fecha(&s.fecha)?;
        let inicio = leer_hora(&s.hora).ok_or(ErrorAcceso::DatoNoValido("hora"))?;
        let pedido = self.pedido(&local, &s.servicios, s.barbero).await?;
        if !self.humano.verificar(&s.comprobante, ip).await {
            return Err(ErrorAcceso::VerificacionFallida);
        }
        if !fecha_reservable(self.reloj.hoy(&local.zona_horaria), fecha) {
            return Err(ErrorAcceso::FueraDeHorario);
        }

        let ocupaciones = self.ocupaciones(&local, &pedido, fecha, None).await?;
        let libres = self.libres(&local, &pedido, fecha, &ocupaciones);
        for i in candidatos(inicio, &libres) {
            let nueva = NuevaCita {
                clave: s.clave,
                barbero: pedido.barberos[i].id,
                servicios: pedido.lineas.clone(),
                fecha,
                inicio,
                duracion_min: pedido.duracion_min.into(),
                precio: pedido.precio,
                confirmada: local.confirma_sola,
                nombre: nombre.to_owned(),
                apellido: apellido.to_owned(),
                celular: celular.clone(),
                nota: nota.to_owned(),
                autorizacion: AUTORIZACION_VERSION,
                cumple: s.cumple,
                volver: s.volver,
            };
            match self.repositorio.crear(&local, &nueva).await? {
                AltaDeCita::Creada(cita) => {
                    self.senal.avisar(local.senal).await;
                    self.avisos
                        .equipo(cita.barberia_id, cita.id, NovedadDeEquipo::Reservada, None)
                        .await;
                    self.avisos.volver(cita.barberia_id, cita.id).await;
                    return Ok(cita);
                }
                AltaDeCita::Limite => return Err(ErrorAcceso::LimiteDeCitas),
                AltaDeCita::FranjaOcupada => {}
            }
        }
        Err(self.por_que_no(&local, &pedido, fecha, inicio, ocupaciones))
    }

    /// ¿La hora estuvo libre alguna vez, o no es del horario?
    fn por_que_no(
        &self,
        local: &Local,
        pedido: &Pedido,
        fecha: Fecha,
        inicio: u16,
        mut ocupaciones: Vec<Ocupacion>,
    ) -> ErrorAcceso {
        for ocupacion in &mut ocupaciones {
            ocupacion.ocupados.clear();
        }
        let sin_citas = self.libres(local, pedido, fecha, &ocupaciones);
        if candidatos(inicio, &sin_citas).is_empty() {
            ErrorAcceso::FueraDeHorario
        } else {
            ErrorAcceso::FranjaOcupada
        }
    }

    async fn local(&self, slug: &str) -> Result<Local, ErrorAcceso> {
        self.repositorio
            .local(slug)
            .await?
            .ok_or(ErrorAcceso::NoEncontrada)
    }

    fn recibe(&self, local: &Local) -> bool {
        let hoy = self.reloj.hoy(&local.zona_horaria);
        EstadoBarberia::calcular(hoy, local.paga_hasta, local.suspendida, local.en_prueba)
            .recibe_reservas()
    }

    /// La oferta. Quien no tiene horario queda sin servicios: tiene página, pero no se reserva.
    async fn oferta(&self, local: &Local) -> Result<Oferta, ErrorAcceso> {
        let mut oferta = self.repositorio.oferta(local.id).await?;
        for barbero in oferta.barberos.iter_mut().filter(|b| b.jornadas.is_empty()) {
            barbero.servicios.clear();
        }
        Ok(oferta)
    }

    async fn pedido(
        &self,
        local: &Local,
        servicios: &[Uuid],
        barbero: Option<Uuid>,
    ) -> Result<Pedido, ErrorAcceso> {
        let malo = || ErrorAcceso::DatoNoValido("servicio");
        if !servicios_elegidos_validos(servicios) {
            return Err(malo());
        }
        let oferta = self.oferta(local).await?;
        let lineas = servicios
            .iter()
            .map(|id| {
                let s = oferta.servicios.iter().find(|s| s.id == *id)?;
                Some(LineaServicio {
                    servicio: s.id,
                    duracion_min: u16::try_from(s.duracion_min).ok()?,
                    precio: s.precio,
                })
            })
            .collect::<Option<Vec<_>>>()
            .ok_or_else(malo)?;
        let partes: Vec<_> = lineas.iter().map(|l| (l.duracion_min, l.precio)).collect();
        let (duracion_min, precio) = total_de_servicios(&partes).ok_or_else(malo)?;
        let barberos = capaces(oferta.barberos, servicios, barbero)?;
        Ok(Pedido {
            lineas,
            duracion_min,
            precio,
            barberos,
        })
    }

    async fn ocupaciones(
        &self,
        local: &Local,
        pedido: &Pedido,
        fecha: Fecha,
        salvo: Option<Uuid>,
    ) -> Result<Vec<Ocupacion>, ErrorAcceso> {
        let mut ocupaciones = Vec::with_capacity(pedido.barberos.len());
        for barbero in &pedido.barberos {
            ocupaciones.push(
                self.repositorio
                    .ocupacion(local.id, barbero.id, fecha, &local.zona_horaria, salvo)
                    .await?,
            );
        }
        Ok(ocupaciones)
    }

    /// En el mismo orden que `pedido.barberos`.
    fn libres(
        &self,
        local: &Local,
        pedido: &Pedido,
        fecha: Fecha,
        ocupaciones: &[Ocupacion],
    ) -> Vec<Libre> {
        let ahora = self
            .reloj
            .ahora(&local.zona_horaria, local.anticipacion_min);
        pedido
            .barberos
            .iter()
            .zip(ocupaciones)
            .map(|(barbero, ocupacion)| Libre {
                horas: franjas_libres(&Consulta {
                    fecha,
                    jornadas: &barbero.jornadas,
                    permisos: &ocupacion.permisos,
                    ocupados: &ocupacion.ocupados,
                    // Ambos ya validados al guardarse.
                    duracion: pedido.duracion_min,
                    intervalo: u16::try_from(local.intervalo_min).unwrap_or(0),
                    ahora,
                }),
                citas: ocupacion.citas,
            })
            .collect()
    }
}

/// Quienes hacen todos los servicios; con `barbero`, solo ese.
fn capaces(
    barberos: Vec<BarberoPublico>,
    servicios: &[Uuid],
    barbero: Option<Uuid>,
) -> Result<Vec<BarberoPublico>, ErrorAcceso> {
    let barberos: Vec<BarberoPublico> = barberos
        .into_iter()
        .filter(|b| barbero.is_none_or(|id| b.id == id))
        .filter(|b| servicios.iter().all(|s| b.servicios.contains(s)))
        .collect();
    if barberos.is_empty() && barbero.is_some() {
        return Err(ErrorAcceso::DatoNoValido("barbero"));
    }
    Ok(barberos)
}

fn leer_fecha(texto: &str) -> Result<Fecha, ErrorAcceso> {
    Fecha::desde_iso(texto).ok_or(ErrorAcceso::DatoNoValido("fecha"))
}
