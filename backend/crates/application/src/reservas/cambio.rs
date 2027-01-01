//! Cambiar la hora desde el enlace de la cita (spec 21, §3).

use domain::{
    Respuesta, cambiar_desde_enlace, candidatos, fecha_reservable, leer_hora, texto_hora,
    union_de_horas,
};
use uuid::Uuid;

use super::{Pedido, Reservas, capaces, leer_fecha};
use crate::{CambioDeHorario, NovedadDeEquipo, NuevoHorario};
use crate::{CitaEnlace, Enlaces, ErrorAcceso, Local, VistaEnlace};

/// Lo que la pantalla mostraba de la cita.
pub struct HorarioVisto {
    pub barbero: Uuid,
    pub fecha: String,
    pub hora: String,
}

pub struct SolicitudCambio {
    /// `None` es «Cualquiera».
    pub barbero: Option<Uuid>,
    pub fecha: String,
    pub hora: String,
    pub visto: HorarioVisto,
}

impl Reservas {
    /// Las horas a las que se puede pasar la cita. Con `barbero` nulo, «Cualquiera».
    pub async fn horas_de_cambio(
        &self,
        enlaces: &Enlaces,
        codigo: &str,
        barbero: Option<Uuid>,
        fecha: &str,
    ) -> Result<Vec<u16>, ErrorAcceso> {
        let (_, id) = enlaces.leer(codigo)?;
        let vista = enlaces.ver(codigo).await?;
        permitido(&vista, false)?;
        if !vista.recibe_reservas {
            return Err(ErrorAcceso::NoRecibeReservas);
        }
        let local = self.local(&vista.cita.slug).await?;
        let fecha = leer_fecha(fecha)?;
        let pedido = self.pedido_de(&local, &vista.cita, barbero).await?;
        if !fecha_reservable(self.reloj.hoy(&local.zona_horaria), fecha) {
            return Ok(Vec::new());
        }
        let ocupaciones = self.ocupaciones(&local, &pedido, fecha, Some(id)).await?;
        Ok(union_de_horas(&self.libres(
            &local,
            &pedido,
            fecha,
            &ocupaciones,
        )))
    }

    pub async fn cambiar_hora(
        &self,
        enlaces: &Enlaces,
        codigo: &str,
        s: SolicitudCambio,
    ) -> Result<VistaEnlace, ErrorAcceso> {
        let (barberia, id) = enlaces.leer(codigo)?;
        let vista = enlaces.ver(codigo).await?;
        let fecha = leer_fecha(&s.fecha)?;
        let inicio = leer_hora(&s.hora).ok_or(ErrorAcceso::DatoNoValido("hora"))?;
        let pedida = |c: &CitaEnlace| {
            c.fecha == fecha && c.inicio == inicio && s.barbero.is_none_or(|b| b == c.barbero_id)
        };
        if permitido(&vista, pedida(&vista.cita))? {
            return Ok(vista);
        }
        let cita = &vista.cita;
        if cita.barbero_id != s.visto.barbero
            || cita.fecha.to_string() != s.visto.fecha
            || texto_hora(cita.inicio) != s.visto.hora
        {
            return Err(ErrorAcceso::CitaCambio);
        }
        if !vista.recibe_reservas {
            return Err(ErrorAcceso::NoRecibeReservas);
        }
        let local = self.local(&cita.slug).await?;
        if !fecha_reservable(self.reloj.hoy(&local.zona_horaria), fecha) {
            return Err(ErrorAcceso::FueraDeHorario);
        }
        let pedido = self.pedido_de(&local, cita, s.barbero).await?;
        let ocupaciones = self.ocupaciones(&local, &pedido, fecha, Some(id)).await?;
        let libres = self.libres(&local, &pedido, fecha, &ocupaciones);
        for i in candidatos(inicio, &libres) {
            let nuevo = NuevoHorario {
                cita: id,
                barbero: pedido.barberos[i].id,
                fecha,
                inicio,
                duracion_min: cita.duracion_min,
                confirmada: local.confirma_sola,
                inicio_antes: cita.inicio_utc.clone(),
                barbero_antes: cita.barbero_id,
            };
            match self.repositorio.cambiar_hora(&local, &nuevo).await? {
                CambioDeHorario::Hecho => {
                    self.senal.avisar(local.senal).await;
                    if (cita.fecha, cita.inicio) != (fecha, inicio) {
                        self.avisos.reprogramar(barberia, id).await;
                    }
                    let antes = NovedadDeEquipo::HoraCambiada {
                        fecha: cita.fecha,
                        minuto: cita.inicio,
                        barbero: cita.barbero_id,
                    };
                    self.avisos.equipo(barberia, id, antes, None).await;
                    return enlaces.ver(codigo).await;
                }
                CambioDeHorario::CitaCambio => {
                    // Dos toques a la vez: el segundo encuentra que ya está.
                    let ahora = enlaces.ver(codigo).await?;
                    return if permitido(&ahora, pedida(&ahora.cita))? {
                        Ok(ahora)
                    } else {
                        Err(ErrorAcceso::CitaCambio)
                    };
                }
                CambioDeHorario::FranjaOcupada => {}
            }
        }
        Err(self.por_que_no(&local, &pedido, fecha, inicio, ocupaciones))
    }

    /// Los servicios tal como quedaron en la cita, con quienes hoy los hacen todos.
    async fn pedido_de(
        &self,
        local: &Local,
        cita: &CitaEnlace,
        barbero: Option<Uuid>,
    ) -> Result<Pedido, ErrorAcceso> {
        let oferta = self.oferta(local).await?;
        Ok(Pedido {
            // La cita ya guarda sus filas: al cambiar la hora no se escriben.
            lineas: Vec::new(),
            duracion_min: u16::try_from(cita.duracion_min).unwrap_or(0),
            precio: cita.precio,
            barberos: capaces(oferta.barberos, &cita.servicios, barbero)?,
        })
    }
}

/// `true` si ya está como se pide y no hay nada que hacer.
fn permitido(v: &VistaEnlace, misma: bool) -> Result<bool, ErrorAcceso> {
    match cambiar_desde_enlace(v.cita.estado, v.pasada, v.en_plazo, misma) {
        Respuesta::Aplicar => Ok(false),
        Respuesta::Repetida => Ok(true),
        Respuesta::PlazoVencido => Err(ErrorAcceso::PlazoVencido),
        Respuesta::NoValida => Err(ErrorAcceso::CitaCambio),
    }
}
