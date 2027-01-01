//! Crear y mover citas desde el panel (spec 07d, tanda 2).

use domain::{
    EstadoCita, Fecha, PermisosBarbero, en_horario, fecha_agendable, fecha_atrasada_agendable,
    hora_agendable, leer_celular, nombre_valido, nota_valida, servicios_elegidos_validos,
    total_de_servicios,
};
use uuid::Uuid;

use crate::agenda::Actor;
use crate::puertos_agenda::*;
use crate::{Agenda, CambioDeCita, ErrorAcceso, Miembro, NovedadDeEquipo};

/// Lo que se escoge en el formulario.
#[derive(Debug, Clone)]
pub struct Turno {
    pub barbero: Uuid,
    /// De 1 a 4, sin repetir.
    pub servicios: Vec<Uuid>,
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

#[derive(Debug, Clone)]
pub struct PedidoMover {
    pub clave: Uuid,
    pub cita: Uuid,
    pub turno: Turno,
    /// Llegó un servicio suelto, como envía una pantalla anterior a la lista.
    pub solo_uno: bool,
    pub visto: Visto,
}

fn total(lineas: &[LineaServicio]) -> Result<(u16, i64), ErrorAcceso> {
    let partes: Vec<_> = lineas.iter().map(|l| (l.duracion_min, l.precio)).collect();
    total_de_servicios(&partes).ok_or(ErrorAcceso::DatoNoValido("servicio"))
}

impl Agenda {
    async fn quien_agenda(&self, m: &Miembro) -> Result<Actor, ErrorAcceso> {
        let actor = self.actor(m).await?;
        match actor.permisos {
            PermisosBarbero { agendar: true, .. } => Ok(actor),
            _ => Err(ErrorAcceso::SinPermiso),
        }
    }

    async fn ofrecidos(
        &self,
        m: &Miembro,
        barbero: Uuid,
        servicios: &[Uuid],
    ) -> Result<Vec<LineaServicio>, ErrorAcceso> {
        self.repositorio
            .oferta(m, barbero, servicios)
            .await?
            .ok_or(ErrorAcceso::DatoNoValido("servicio"))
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

    /// Desde 3 letras o 3 números. El barbero necesita además ver celulares.
    pub async fn buscar_clientes(
        &self,
        token: &str,
        barberia: Uuid,
        escrito: &str,
    ) -> Result<Vec<ClienteSugerido>, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        if !self.quien_agenda(&m).await?.permisos.ver_celular {
            return Err(ErrorAcceso::SinPermiso);
        }
        let escrito = escrito.trim();
        if escrito.chars().count() > 80 {
            return Err(ErrorAcceso::DatoNoValido("buscar"));
        }
        // Con letras se busca un nombre; si no, un pedazo de celular.
        let (texto, digitos) = if escrito.chars().any(char::is_alphabetic) {
            (escrito, String::new())
        } else {
            ("", escrito.chars().filter(char::is_ascii_digit).collect())
        };
        if texto.chars().count().max(digitos.len()) < 3 {
            return Ok(Vec::new());
        }
        Ok(self
            .repositorio
            .buscar_clientes(&m, texto, &digitos)
            .await?)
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
        if !servicios_elegidos_validos(&p.turno.servicios) {
            return Err(ErrorAcceso::DatoNoValido("servicio"));
        }
        let servicios = self
            .ofrecidos(&m, p.turno.barbero, &p.turno.servicios)
            .await?;
        let (duracion_min, precio) = total(&servicios)?;
        self.revisar_hora(&m, &p.turno, duracion_min).await?;
        let nueva = NuevaCitaPanel {
            clave: p.clave,
            barbero: p.turno.barbero,
            servicios,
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
        self.avisos.volver(m.barberia_id, id).await;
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
        // Quien manda solo el primero no conoce los demás: no se le quitan a la cita.
        let elegidos = if p.solo_uno && p.turno.servicios == [cita.servicio_id] {
            cita.servicios.iter().map(|s| s.id).collect()
        } else {
            p.turno.servicios.clone()
        };
        if !servicios_elegidos_validos(&elegidos) {
            return Err(ErrorAcceso::DatoNoValido("servicio"));
        }
        let tenia = |id: &Uuid| cita.servicios.iter().any(|s| s.id == *id);
        let cambian = elegidos.len() != cita.servicios.len() || !elegidos.iter().all(tenia);
        // Con el mismo barbero, lo que ya tenía no se vuelve a comprobar.
        let otro_barbero = p.turno.barbero != cita.barbero_id;
        let por_comprobar: Vec<Uuid> = elegidos
            .iter()
            .filter(|id| otro_barbero || !tenia(id))
            .copied()
            .collect();
        let ofrecidos = if por_comprobar.is_empty() {
            Vec::new()
        } else {
            self.ofrecidos(&m, p.turno.barbero, &por_comprobar).await?
        };
        let mut duracion_min = cita.duracion_min;
        let mut precio = cita.precio;
        let mut servicios = None;
        if cambian {
            // Los que siguen conservan lo acordado; los nuevos entran con el catálogo.
            let lineas = elegidos
                .iter()
                .map(|id| {
                    cita.servicios
                        .iter()
                        .find(|s| s.id == *id)
                        .map(|s| LineaServicio {
                            servicio: s.id,
                            duracion_min: s.duracion_min,
                            precio: s.precio,
                        })
                        .or_else(|| ofrecidos.iter().find(|l| l.servicio == *id).copied())
                        .ok_or(ErrorAcceso::DatoNoValido("servicio"))
                })
                .collect::<Result<Vec<_>, _>>()?;
            (duracion_min, precio) = total(&lineas)?;
            servicios = Some(lineas);
        }
        self.revisar_hora(&m, &p.turno, duracion_min).await?;
        let movida = Movida {
            clave: p.clave,
            cita: p.cita,
            barbero: p.turno.barbero,
            servicios,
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
            Resultado::Pagada => return Err(ErrorAcceso::CitaPagada),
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
