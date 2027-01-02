//! Lista de espera (spec 31): solo para un día que se atiende y no tiene cupo.

use domain::{fecha_reservable, leer_celular, nombre_valido, union_de_horas};
use uuid::Uuid;

use super::{AUTORIZACION_VERSION, Pedido, Reservas, leer_fecha};
use crate::{AltaDeEspera, ErrorAcceso, Local, NuevaEspera, Ocupacion};

pub struct Disponibles {
    pub horas: Vec<u16>,
    /// Sin horas pero con atención: se puede pedir que avisen.
    pub espera: bool,
}

pub struct SolicitudEspera {
    pub servicios: Vec<Uuid>,
    pub barbero: Option<Uuid>,
    pub fecha: String,
    pub nombre: String,
    pub celular: String,
    pub autoriza: bool,
    pub comprobante: String,
}

impl Reservas {
    pub async fn disponibles(
        &self,
        slug: &str,
        servicios: &[Uuid],
        barbero: Option<Uuid>,
        fecha: &str,
    ) -> Result<Disponibles, ErrorAcceso> {
        let local = self.local(slug).await?;
        if !self.recibe(&local) {
            return Err(ErrorAcceso::NoRecibeReservas);
        }
        let fecha = leer_fecha(fecha)?;
        let pedido = self.pedido(&local, servicios, barbero).await?;
        if !fecha_reservable(self.reloj.hoy(&local.zona_horaria), fecha) {
            return Ok(Disponibles {
                horas: Vec::new(),
                espera: false,
            });
        }
        let ocupaciones = self.ocupaciones(&local, &pedido, fecha, None).await?;
        let horas = union_de_horas(&self.libres(&local, &pedido, fecha, &ocupaciones));
        let espera = horas.is_empty() && self.atiende(&local, &pedido, fecha, ocupaciones);
        Ok(Disponibles { horas, espera })
    }

    /// ¿Habría alguna hora si no hubiera citas?
    fn atiende(
        &self,
        local: &Local,
        pedido: &Pedido,
        fecha: domain::Fecha,
        mut ocupaciones: Vec<Ocupacion>,
    ) -> bool {
        for ocupacion in &mut ocupaciones {
            ocupacion.ocupados.clear();
        }
        !union_de_horas(&self.libres(local, pedido, fecha, &ocupaciones)).is_empty()
    }

    pub async fn anotar_en_espera(
        &self,
        slug: &str,
        ip: &str,
        s: SolicitudEspera,
    ) -> Result<(), ErrorAcceso> {
        let local = self.local(slug).await?;
        if !self.recibe(&local) {
            return Err(ErrorAcceso::NoRecibeReservas);
        }
        if !s.autoriza {
            return Err(ErrorAcceso::DatoNoValido("autorizacion"));
        }
        let nombre = nombre_valido(&s.nombre).ok_or(ErrorAcceso::DatoNoValido("nombre"))?;
        let celular = leer_celular(&s.celular).ok_or(ErrorAcceso::DatoNoValido("celular"))?;
        let fecha = leer_fecha(&s.fecha)?;
        let pedido = self.pedido(&local, &s.servicios, s.barbero).await?;
        if !self.humano.verificar(&s.comprobante, ip).await {
            return Err(ErrorAcceso::VerificacionFallida);
        }
        if !fecha_reservable(self.reloj.hoy(&local.zona_horaria), fecha) {
            return Err(ErrorAcceso::FueraDeHorario);
        }
        let ocupaciones = self.ocupaciones(&local, &pedido, fecha, None).await?;
        if !union_de_horas(&self.libres(&local, &pedido, fecha, &ocupaciones)).is_empty() {
            return Err(ErrorAcceso::HayCupo);
        }
        if !self.atiende(&local, &pedido, fecha, ocupaciones) {
            return Err(ErrorAcceso::FueraDeHorario);
        }
        let nueva = NuevaEspera {
            fecha,
            nombre: nombre.to_owned(),
            celular,
            barbero: s.barbero,
            servicios: s.servicios,
            autorizacion: AUTORIZACION_VERSION,
        };
        match self.repositorio.anotar_espera(local.id, &nueva).await? {
            AltaDeEspera::Anotada => {
                self.senal.avisar(local.senal).await;
                Ok(())
            }
            AltaDeEspera::Limite => Err(ErrorAcceso::LimiteDeEspera),
        }
    }
}
