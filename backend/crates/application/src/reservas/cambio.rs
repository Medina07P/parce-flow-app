//! Cambiar la hora desde el enlace de la cita (spec 21, §3).

use domain::{Respuesta, cambiar_desde_enlace, fecha_reservable, union_de_horas};
use uuid::Uuid;

use super::{Pedido, Reservas, leer_fecha};
use crate::{
    BarberoPublico, CitaEnlace, Enlaces, ErrorAcceso, Local, ServicioPublico, VistaEnlace,
};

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

    /// El servicio tal como quedó en la cita, con quienes hoy lo hacen.
    async fn pedido_de(
        &self,
        local: &Local,
        cita: &CitaEnlace,
        barbero: Option<Uuid>,
    ) -> Result<Pedido, ErrorAcceso> {
        let barberos: Vec<BarberoPublico> = self
            .oferta(local)
            .await?
            .barberos
            .into_iter()
            .filter(|b| barbero.is_none_or(|id| b.id == id))
            .filter(|b| b.servicios.contains(&cita.servicio_id))
            .collect();
        if barberos.is_empty() && barbero.is_some() {
            return Err(ErrorAcceso::DatoNoValido("barbero"));
        }
        let servicio = ServicioPublico {
            id: cita.servicio_id,
            nombre: cita.servicio.clone(),
            duracion_min: cita.duracion_min,
            precio: cita.precio,
        };
        Ok(Pedido { servicio, barberos })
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
