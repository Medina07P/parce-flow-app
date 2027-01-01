//! La agenda del equipo (spec 07d). Niega por defecto: el barbero solo alcanza lo suyo.

use std::sync::Arc;

use domain::{
    Cambio, EstadoCita, EstadoPermiso, Fecha, Medio, Momento, Periodo, PermisosBarbero, Rol,
    afectada, cambiar_cita, minutos_ocupados,
};
use uuid::Uuid;

use crate::puertos_agenda::*;
use crate::{
    AvisosDeCambios, CambioDeCita, ErrorAcceso, FirmaDeEnlaces, Identidades, Miembro,
    NovedadDeEquipo, SenalDeCambios, SinAvisos, SinSenal,
};

#[derive(Debug, Clone)]
pub struct ResumenDia {
    /// Sin contar las canceladas.
    pub citas: u32,
    pub por_confirmar: u32,
    pub atendidas: u32,
    /// Solo para el dueño.
    pub ingresos: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct DiaAgenda {
    pub fecha: Fecha,
    pub hoy: Fecha,
    /// Minuto actual en la zona de la barbería.
    pub minuto: u16,
    pub rol: Rol,
    pub permisos: PermisosBarbero,
    /// La barbería tiene la caja encendida.
    pub caja: bool,
    pub barberos: Vec<Columna>,
    pub citas: Vec<CitaAgenda>,
    pub resumen: ResumenDia,
}

/// El dueño todo lo puede; el barbero, lo que tenga activado y solo en su ficha.
pub(crate) struct Actor {
    ficha: Option<Uuid>,
    pub(crate) permisos: PermisosBarbero,
}

impl Actor {
    pub(crate) fn alcanza(&self, m: &Miembro, barbero: Uuid) -> bool {
        m.rol == Rol::Dueno || self.ficha == Some(barbero)
    }

    pub(crate) fn mostrar(&self, mut cita: CitaAgenda) -> CitaAgenda {
        if !self.permisos.ver_celular {
            cita.celular = None;
            cita.codigo = None;
        }
        cita
    }
}

fn queda_en(cita: &CitaAgenda, ahora: (Fecha, u16), permiso: &Periodo) -> bool {
    afectada(
        cita.estado,
        cita.fecha,
        cita.minuto,
        cita.duracion_min,
        ahora,
        permiso,
    )
}

pub struct Agenda {
    pub(crate) identidades: Arc<Identidades>,
    pub(crate) repositorio: Arc<dyn RepositorioAgenda>,
    senal: Arc<dyn SenalDeCambios>,
    enlaces: Option<Arc<dyn FirmaDeEnlaces>>,
    /// Para que el cliente y el equipo se enteren.
    pub(crate) avisos: Arc<dyn AvisosDeCambios>,
}

impl Agenda {
    pub fn new(identidades: Arc<Identidades>, repositorio: Arc<dyn RepositorioAgenda>) -> Self {
        Self {
            identidades,
            repositorio,
            senal: Arc::new(SinSenal),
            enlaces: None,
            avisos: Arc::new(SinAvisos),
        }
    }

    pub fn con_senal(mut self, senal: Arc<dyn SenalDeCambios>) -> Self {
        self.senal = senal;
        self
    }

    pub fn con_avisos(mut self, avisos: Arc<dyn AvisosDeCambios>) -> Self {
        self.avisos = avisos;
        self
    }

    pub fn con_enlaces(mut self, enlaces: Arc<dyn FirmaDeEnlaces>) -> Self {
        self.enlaces = Some(enlaces);
        self
    }

    /// La cita como la puede ver quien pide. El código sirve para escribirle: va con el celular, o
    /// sin él en una atendida sin calificar, para copiar el enlace. Nunca a quien no ve celulares.
    pub(crate) fn mostrar(&self, m: &Miembro, actor: &Actor, cita: CitaAgenda) -> CitaAgenda {
        let mut cita = actor.mostrar(cita);
        if let Some(firma) = &self.enlaces
            && actor.permisos.ver_celular
            && (cita.celular.is_some()
                || (cita.estado == EstadoCita::Completada && cita.estrellas.is_none()))
        {
            cita.codigo = Some(firma.codigo(m.barberia_id, cita.id));
        }
        cita
    }

    pub(crate) async fn actor(&self, m: &Miembro) -> Result<Actor, ErrorAcceso> {
        if m.rol == Rol::Dueno {
            return Ok(Actor {
                ficha: None,
                permisos: PermisosBarbero {
                    confirmar: true,
                    ver_celular: true,
                    agendar: true,
                },
            });
        }
        let yo = self.repositorio.yo(m).await?;
        Ok(Actor {
            ficha: yo.map(|(ficha, _)| ficha),
            permisos: yo.map(|(_, permisos)| permisos).unwrap_or_default(),
        })
    }

    /// Sin `fecha`, el día de hoy.
    pub async fn dia(
        &self,
        token: &str,
        barberia: Uuid,
        fecha: Option<Fecha>,
    ) -> Result<DiaAgenda, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let actor = self.actor(&m).await?;
        let fecha = fecha.unwrap_or(m.hoy);
        let mut barberos = self.repositorio.columnas(&m, fecha).await?;
        barberos.retain(|c| actor.alcanza(&m, c.id));
        let mut citas = self.repositorio.citas(&m, fecha).await?;
        citas.retain(|c| actor.alcanza(&m, c.barbero_id));
        for cita in &mut citas {
            // Los permisos de la columna ya son de su barbero y de este día.
            cita.en_permiso = barberos
                .iter()
                .filter(|b| b.id == cita.barbero_id)
                .flat_map(|b| &b.permisos)
                .any(|&horas| {
                    let permiso = Periodo {
                        desde: fecha,
                        hasta: fecha,
                        horas: Some(horas),
                    };
                    queda_en(cita, (m.hoy, m.minuto), &permiso)
                });
        }
        let cuantas = |estado| citas.iter().filter(|c| c.estado == estado).count() as u32;
        let atendidas = cuantas(EstadoCita::Completada);
        let resumen = ResumenDia {
            citas: citas.len() as u32 - cuantas(EstadoCita::Cancelada),
            por_confirmar: cuantas(EstadoCita::Reservada),
            atendidas,
            ingresos: (m.rol == Rol::Dueno).then(|| {
                citas
                    .iter()
                    .filter(|c| c.estado == EstadoCita::Completada)
                    .map(|c| c.precio)
                    .sum()
            }),
        };
        let caja = self.repositorio.caja_activa(&m).await?;
        Ok(DiaAgenda {
            caja,
            fecha,
            hoy: m.hoy,
            minuto: m.minuto,
            rol: m.rol,
            permisos: actor.permisos,
            barberos,
            citas: citas
                .into_iter()
                .map(|c| self.mostrar(&m, &actor, c))
                .collect(),
            resumen,
        })
    }

    /// Las que esperan confirmación y cuya hora no ha pasado.
    pub async fn solicitudes(
        &self,
        token: &str,
        barberia: Uuid,
    ) -> Result<Vec<CitaAgenda>, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let actor = self.actor(&m).await?;
        if !actor.permisos.confirmar {
            return Err(ErrorAcceso::SinPermiso);
        }
        Ok(self
            .repositorio
            .solicitudes(&m)
            .await?
            .into_iter()
            .filter(|c| actor.alcanza(&m, c.barbero_id))
            .filter(|c| (c.fecha, c.minuto) > (m.hoy, m.minuto))
            .map(|c| self.mostrar(&m, &actor, c))
            .collect())
    }

    /// Las citas que un permiso aprobado deja por resolver. Solo para el dueño.
    pub async fn afectadas(
        &self,
        token: &str,
        barberia: Uuid,
        permiso: Uuid,
    ) -> Result<Vec<CitaAgenda>, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        let actor = self.actor(&m).await?;
        let (barbero, periodo, estado) = self
            .repositorio
            .permiso(&m, permiso)
            .await?
            .ok_or(ErrorAcceso::NoEncontrada)?;
        if estado != EstadoPermiso::Aprobado {
            return Ok(Vec::new());
        }
        let citas = self
            .repositorio
            .citas_entre(&m, periodo.desde, periodo.hasta)
            .await?;
        Ok(citas
            .into_iter()
            .filter(|c| barbero.is_none_or(|b| b == c.barbero_id))
            .filter(|c| queda_en(c, (m.hoy, m.minuto), &periodo))
            .map(|c| {
                let cita = CitaAgenda {
                    en_permiso: true,
                    ..c
                };
                self.mostrar(&m, &actor, cita)
            })
            .collect())
    }

    /// Ya quedó guardado: si no se sabe a quién avisar, se sigue.
    pub(crate) async fn avisar(&self, m: &Miembro) {
        if let Ok(senal) = self.repositorio.senal(m).await {
            self.senal.avisar(senal).await;
        }
    }

    pub(crate) async fn suya(
        &self,
        m: &Miembro,
        actor: &Actor,
        id: Uuid,
    ) -> Result<CitaAgenda, ErrorAcceso> {
        self.repositorio
            .cita(m, id)
            .await?
            .filter(|c| actor.alcanza(m, c.barbero_id))
            .ok_or(ErrorAcceso::NoEncontrada)
    }

    /// Devuelve la cita como quedó. Repetir una operación no es un error.
    pub async fn cambiar(
        &self,
        token: &str,
        barberia: Uuid,
        orden: OrdenCambio,
    ) -> Result<CitaAgenda, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let actor = self.actor(&m).await?;
        let cita = self.suya(&m, &actor, orden.cita).await?;
        let momento = Momento {
            cita: (cita.fecha, cita.minuto),
            ahora: (m.hoy, m.minuto),
        };
        // Se valida lo que la pantalla veía: el repositorio solo cambia si sigue así.
        match cambiar_cita(orden.visto, orden.hacia, &momento, m.rol, actor.permisos) {
            Cambio::Permitido => {}
            Cambio::SinPermiso => return Err(ErrorAcceso::SinPermiso),
            Cambio::NoValido => return Err(ErrorAcceso::CitaCambio),
        }
        let marca = matches!(orden.hacia, EstadoCita::Completada | EstadoCita::NoAsistio);
        let ocupa = marca.then(|| {
            minutos_ocupados(
                (cita.fecha, cita.minuto),
                cita.duracion_min,
                (m.hoy, m.minuto),
                orden.hace_min,
            )
        });
        let orden = OrdenCambio { ocupa, ..orden };
        let resultado = self.repositorio.cambiar_estado(&m, &orden).await?;
        match resultado {
            Resultado::Hecho | Resultado::Repetido => {}
            Resultado::CambioAntes => return Err(ErrorAcceso::CitaCambio),
            Resultado::FranjaOcupada => return Err(ErrorAcceso::FranjaOcupada),
            Resultado::Pagada => return Err(ErrorAcceso::CitaPagada),
        }
        self.avisar(&m).await;
        if matches!(resultado, Resultado::Hecho) && orden.hacia == EstadoCita::Cancelada {
            self.avisos
                .cambio(m.barberia_id, orden.cita, CambioDeCita::Cancelada)
                .await;
            let autor = Some(m.usuario_id);
            self.avisos
                .equipo(m.barberia_id, orden.cita, NovedadDeEquipo::Cancelada, autor)
                .await;
        }
        if matches!(resultado, Resultado::Hecho) && orden.hacia == EstadoCita::Completada {
            self.avisos.premio(m.barberia_id, orden.cita).await;
        }
        let cita = self.suya(&m, &actor, orden.cita).await?;
        Ok(self.mostrar(&m, &actor, cita))
    }

    /// Anotar o corregir con qué se pagó. Repetirlo da lo mismo.
    pub async fn anotar_pago(
        &self,
        token: &str,
        barberia: Uuid,
        cita: Uuid,
        medio: Medio,
    ) -> Result<CitaAgenda, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let actor = self.actor(&m).await?;
        self.suya(&m, &actor, cita).await?;
        match self.repositorio.anotar_pago(&m, cita, medio).await? {
            Resultado::Hecho => {}
            _ => return Err(ErrorAcceso::CitaCambio),
        }
        self.avisar(&m).await;
        let cita = self.suya(&m, &actor, cita).await?;
        Ok(self.mostrar(&m, &actor, cita))
    }

    async fn del_dueno(&self, token: &str, barberia: Uuid) -> Result<Miembro, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        match m.rol {
            Rol::Dueno => Ok(m),
            Rol::Barbero => Err(ErrorAcceso::SinPermiso),
        }
    }

    pub async fn permisos(
        &self,
        token: &str,
        barberia: Uuid,
        barbero: Uuid,
    ) -> Result<PermisosBarbero, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        self.repositorio
            .permisos_de(&m, barbero)
            .await?
            .ok_or(ErrorAcceso::NoEncontrada)
    }

    pub async fn guardar_permisos(
        &self,
        token: &str,
        barberia: Uuid,
        barbero: Uuid,
        permisos: PermisosBarbero,
    ) -> Result<PermisosBarbero, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        if !self
            .repositorio
            .guardar_permisos(&m, barbero, permisos)
            .await?
        {
            return Err(ErrorAcceso::NoEncontrada);
        }
        Ok(permisos)
    }

    pub async fn senal(&self, token: &str, barberia: Uuid) -> Result<Uuid, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        Ok(self.repositorio.senal(&m).await?)
    }
}
