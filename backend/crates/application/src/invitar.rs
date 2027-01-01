//! «Por invitar» (spec 18, §6): solo el dueño.

use std::sync::Arc;

use async_trait::async_trait;
use domain::{Bloqueo, EstadoBarberia, Fecha, Historial, Invitacion, Rol, bloqueo, invitacion};
use uuid::Uuid;

use crate::{ErrorAcceso, ErrorRepositorio, FirmaDeEnlaces, Identidades, Miembro, Reloj, Volver};

#[derive(Debug, Clone)]
pub struct Invitable {
    pub cliente: Uuid,
    pub nombre: String,
    pub celular: String,
    pub paga_hasta: Fecha,
    pub suspendida: bool,
    pub en_prueba: bool,
    pub historial: Historial,
    /// Los avisos ya escritos por WhatsApp en este ciclo.
    pub whatsapp: Vec<u8>,
    /// La cita más reciente: de ahí sale el enlace para darse de baja.
    pub cita: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub struct DatosDeInvitar {
    pub activo: bool,
    pub avisos_mes: i64,
    pub reservaron_mes: i64,
    pub clientes: Vec<Invitable>,
}

#[async_trait]
pub trait RepositorioInvitar: Send + Sync {
    async fn datos(&self, m: &Miembro) -> Result<DatosDeInvitar, ErrorRepositorio>;
    async fn encender(&self, m: &Miembro, si: bool) -> Result<(), ErrorRepositorio>;
    async fn anotar_whatsapp(
        &self,
        m: &Miembro,
        cliente: Uuid,
        ultima: Fecha,
        numero: u8,
    ) -> Result<(), ErrorRepositorio>;
    /// `false`: no existe.
    async fn apagar(&self, m: &Miembro, cliente: Uuid) -> Result<bool, ErrorRepositorio>;
}

pub struct PorInvitar {
    pub cliente: Uuid,
    pub nombre: String,
    pub celular: String,
    pub ultima_visita: Fecha,
    pub cada_dias: i32,
    pub bloqueo: Option<Bloqueo>,
    /// El del enlace de su última cita.
    pub codigo: Option<String>,
}

pub struct Lista {
    pub activo: bool,
    pub avisos_mes: i64,
    pub reservaron_mes: i64,
    pub clientes: Vec<PorInvitar>,
}

pub struct Invitar {
    identidades: Arc<Identidades>,
    repositorio: Arc<dyn RepositorioInvitar>,
    volver: Arc<Volver>,
    firma: Arc<dyn FirmaDeEnlaces>,
    reloj: Arc<dyn Reloj>,
}

impl Invitar {
    pub fn new(
        identidades: Arc<Identidades>,
        repositorio: Arc<dyn RepositorioInvitar>,
        volver: Arc<Volver>,
        firma: Arc<dyn FirmaDeEnlaces>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self {
            identidades,
            repositorio,
            volver,
            firma,
            reloj,
        }
    }

    async fn del_dueno(&self, token: &str, barberia: Uuid) -> Result<Miembro, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        match m.rol {
            Rol::Dueno => Ok(m),
            Rol::Barbero => Err(ErrorAcceso::SinPermiso),
        }
    }

    /// La lista con lo que cada uno necesita para anotarse un WhatsApp.
    async fn armar(&self, m: &Miembro) -> Result<(Lista, Vec<(Uuid, Invitacion)>), ErrorAcceso> {
        let d = self.repositorio.datos(m).await?;
        let ahora = self.reloj.segundos();
        let mut clientes = Vec::new();
        let mut toca = Vec::new();
        for c in d.clientes {
            // Si no recibe reservas, no se invita a una página que no las toma.
            if !EstadoBarberia::calcular(m.hoy, c.paga_hasta, c.suspendida, c.en_prueba)
                .recibe_reservas()
            {
                continue;
            }
            let Some(i) = invitacion(&c.historial, m.hoy) else {
                continue;
            };
            toca.push((c.cliente, i));
            clientes.push(PorInvitar {
                cliente: c.cliente,
                nombre: c.nombre,
                celular: c.celular,
                ultima_visita: i.ultima,
                cada_dias: i.intervalo,
                bloqueo: bloqueo(ahora, c.historial.ultimo_envio, &c.whatsapp, i.numero),
                codigo: c.cita.map(|cita| self.firma.codigo(m.barberia_id, cita)),
            });
        }
        let lista = Lista {
            activo: d.activo,
            avisos_mes: d.avisos_mes,
            reservaron_mes: d.reservaron_mes,
            clientes,
        };
        Ok((lista, toca))
    }

    pub async fn lista(&self, token: &str, barberia: Uuid) -> Result<Lista, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        Ok(self.armar(&m).await?.0)
    }

    pub async fn encender(
        &self,
        token: &str,
        barberia: Uuid,
        si: bool,
    ) -> Result<Lista, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        self.repositorio.encender(&m, si).await?;
        if si {
            // Mientras estuvo apagado, las tareas vencieron sin reprogramarse.
            for c in self.repositorio.datos(&m).await?.clientes {
                if let Err(e) = self.volver.planear(barberia, c.cliente).await {
                    eprintln!("No se pudo programar el recordatorio para volver: {e}");
                }
            }
        }
        Ok(self.armar(&m).await?.0)
    }

    pub async fn escribir(
        &self,
        token: &str,
        barberia: Uuid,
        cliente: Uuid,
    ) -> Result<Lista, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        let (lista, toca) = self.armar(&m).await?;
        let (Some(c), Some((_, i))) = (
            lista.clientes.iter().find(|c| c.cliente == cliente),
            toca.iter().find(|(id, _)| *id == cliente),
        ) else {
            return Err(ErrorAcceso::NoEncontrada);
        };
        if c.bloqueo.is_some() {
            return Err(ErrorAcceso::DatoNoValido("envio"));
        }
        self.repositorio
            .anotar_whatsapp(&m, cliente, i.ultima, i.numero)
            .await?;
        Ok(self.armar(&m).await?.0)
    }

    pub async fn quitar(
        &self,
        token: &str,
        barberia: Uuid,
        cliente: Uuid,
    ) -> Result<Lista, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        if !self.repositorio.apagar(&m, cliente).await? {
            return Err(ErrorAcceso::NoEncontrada);
        }
        Ok(self.armar(&m).await?.0)
    }
}
