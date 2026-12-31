//! Crear y mover citas desde el panel (spec 07d, tanda 2).

use domain::{
    EstadoCita, Fecha, PermisosBarbero, en_horario, fecha_agendable, fecha_atrasada_agendable,
    hora_agendable, leer_celular, nombre_valido, nota_valida,
};
use uuid::Uuid;

use crate::agenda::Actor;
use crate::puertos_agenda::*;
use crate::{Agenda, CambioDeCita, ErrorAcceso, Miembro, NovedadDeEquipo};

/// Lo que se escoge en el formulario.
#[derive(Debug, Clone, Copy)]
pub struct Turno {
    pub barbero: Uuid,
    pub servicio: Uuid,
    pub fecha: Fecha,
    pub minuto: u16,
    /// La persona vio la advertencia de horario y siguió.
    pub fuera_de_horario: bool,
}

#[derive(Debug, Clone)]
pub struct PedidoCita {
    pub clave: Uuid,
    pub turno: Turno,
    pub nombre: String,
    pub apellido: String,
    pub celular: String,
    pub autoriza: bool,
    pub nota: String,
    /// Se anotó sin conexión: el día puede haber pasado ya.
    pub sin_conexion: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct PedidoMover {
    pub clave: Uuid,
    pub cita: Uuid,
    pub turno: Turno,
    pub visto: Visto,
}

impl Agenda {
    async fn quien_agenda(&self, m: &Miembro) -> Result<Actor, ErrorAcceso> {
        let actor = self.actor(m).await?;
        match actor.permisos {
            PermisosBarbero { agendar: true, .. } => Ok(actor),
            _ => Err(ErrorAcceso::SinPermiso),
        }
    }

    /// Para avisar a quien está anotando la cita.
    pub async fn faltas(
        &self,
        token: &str,
        barberia: Uuid,
        celular: &str,
    ) -> Result<u32, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        self.quien_agenda(&m).await?;
        let celular = leer_celular(celular.trim()).ok_or(ErrorAcceso::DatoNoValido("celular"))?;
        Ok(self.repositorio.faltas_de_celular(&m, &celular).await?)
    }

    /// Fuera del horario solo pasa con la advertencia aceptada.
    async fn revisar_hora(
        &self,
        m: &Miembro,
        turno: &Turno,
        duracion: u16,
    ) -> Result<(), ErrorAcceso> {
        if !hora_agendable(turno.minuto, duracion) {
            return Err(ErrorAcceso::DatoNoValido("hora"));
        }
        if turno.fuera_de_horario {
            return Ok(());
        }
        let columnas = self.repositorio.columnas(m, turno.fecha).await?;
        let cabe = columnas
            .iter()
            .any(|c| c.id == turno.barbero && en_horario(&c.turnos, turno.minuto, duracion));
        if cabe {
            Ok(())
        } else {
            Err(ErrorAcceso::FueraDeHorario)
        }
    }

    /// Repetir la misma clave devuelve la cita que ya quedó.
    pub async fn crear(
        &self,
        token: &str,
        barberia: Uuid,
        p: PedidoCita,
    ) -> Result<CitaAgenda, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let actor = self.quien_agenda(&m).await?;
        if !actor.alcanza(&m, p.turno.barbero) {
            return Err(ErrorAcceso::SinPermiso);
        }
        if let Some(cita) = self.repositorio.por_clave(&m, p.clave).await? {
            return Ok(self.mostrar(&m, &actor, cita));
        }
        let vale = if p.sin_conexion {
            fecha_atrasada_agendable(m.hoy, p.turno.fecha)
        } else {
            fecha_agendable(m.hoy, p.turno.fecha)
        };
        if !vale {
            return Err(ErrorAcceso::DatoNoValido("fecha"));
        }
        let nombre = nombre_valido(&p.nombre).ok_or(ErrorAcceso::DatoNoValido("nombre"))?;
        let apellido = match p.apellido.trim() {
            "" => "",
            escrito => nombre_valido(escrito).ok_or(ErrorAcceso::DatoNoValido("apellido"))?,
        };
        let nota = nota_valida(&p.nota).ok_or(ErrorAcceso::DatoNoValido("nota"))?;
        let celular = match p.celular.trim() {
            "" => None,
            escrito => Some(leer_celular(escrito).ok_or(ErrorAcceso::DatoNoValido("celular"))?),
        };
        if celular.is_some() && !p.autoriza {
            return Err(ErrorAcceso::DatoNoValido("autorizacion"));
        }
        let (duracion_min, precio) = self
            .repositorio
            .oferta(&m, p.turno.barbero, p.turno.servicio)
            .await?
            .ok_or(ErrorAcceso::DatoNoValido("servicio"))?;
        self.revisar_hora(&m, &p.turno, duracion_min).await?;
        let nueva = NuevaCitaPanel {
            clave: p.clave,
            barbero: p.turno.barbero,
            servicio: p.turno.servicio,
            fecha: p.turno.fecha,
            minuto: p.turno.minuto,
            duracion_min,
            precio,
            nombre: nombre.to_owned(),
            apellido: apellido.to_owned(),
            celular,
            nota: nota.to_owned(),
        };
        let id = match self.repositorio.agendar(&m, &nueva).await? {
            AltaPanel::Creada(id) => id,
            AltaPanel::FranjaOcupada => return Err(ErrorAcceso::FranjaOcupada),
        };
        self.avisar(&m).await;
        let autor = Some(m.usuario_id);
        self.avisos
            .equipo(m.barberia_id, id, NovedadDeEquipo::Reservada, autor)
            .await;
        Ok(self.mostrar(&m, &actor, self.suya(&m, &actor, id).await?))
    }

    /// Reprograma o reasigna; la cita conserva su estado.
    pub async fn mover(
        &self,
        token: &str,
        barberia: Uuid,
        p: PedidoMover,
    ) -> Result<CitaAgenda, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let actor = self.quien_agenda(&m).await?;
        let cita = self.suya(&m, &actor, p.cita).await?;
        if !actor.alcanza(&m, p.turno.barbero) {
            return Err(ErrorAcceso::SinPermiso);
        }
        if !matches!(
            p.visto.estado,
            EstadoCita::Reservada | EstadoCita::Confirmada
        ) {
            return Err(ErrorAcceso::CitaCambio);
        }
        if !fecha_agendable(m.hoy, p.turno.fecha) {
            return Err(ErrorAcceso::DatoNoValido("fecha"));
        }
        let otro_servicio = p.turno.servicio != cita.servicio_id;
        let mut duracion_min = cita.duracion_min;
        let mut precio = cita.precio;
        if otro_servicio || p.turno.barbero != cita.barbero_id {
            let oferta = self
                .repositorio
                .oferta(&m, p.turno.barbero, p.turno.servicio)
                .await?
                .ok_or(ErrorAcceso::DatoNoValido("servicio"))?;
            if otro_servicio {
                (duracion_min, precio) = oferta;
            }
        }
        self.revisar_hora(&m, &p.turno, duracion_min).await?;
        let movida = Movida {
            clave: p.clave,
            cita: p.cita,
            barbero: p.turno.barbero,
            servicio: p.turno.servicio,
            fecha: p.turno.fecha,
            minuto: p.turno.minuto,
            duracion_min,
            precio,
            visto: p.visto,
        };
        // La comparación con lo visto la hace solo el repositorio: un reintento no falla.
        let resultado = self.repositorio.mover(&m, &movida).await?;
        match resultado {
            Resultado::Hecho | Resultado::Repetido => {}
            Resultado::CambioAntes => return Err(ErrorAcceso::CitaCambio),
            Resultado::FranjaOcupada => return Err(ErrorAcceso::FranjaOcupada),
        }
        self.avisar(&m).await;
        // Solo si cambió cuándo es: otro barbero o servicio no mueve la hora.
        let otra_hora = (p.turno.fecha, p.turno.minuto) != (cita.fecha, cita.minuto);
        if matches!(resultado, Resultado::Hecho) && otra_hora {
            self.avisos
                .cambio(m.barberia_id, p.cita, CambioDeCita::Movida)
                .await;
        }
        Ok(self.mostrar(&m, &actor, self.suya(&m, &actor, p.cita).await?))
    }
}
