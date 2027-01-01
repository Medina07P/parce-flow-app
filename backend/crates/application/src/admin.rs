use std::collections::HashMap;
use std::sync::Arc;

use domain::{EstadoBarberia, Fecha, MedioPago, Paso, Slug, fin_de_prueba, siguiente_paga_hasta};
use uuid::Uuid;

use crate::puertos::*;
use crate::{ErrorAcceso, Identidades, Novedades, SinNovedades};

const MONEDAS: [&str; 3] = ["COP", "MXN", "PEN"];

pub struct SolicitudBarberia {
    pub slug: String,
    pub nombre: String,
    pub zona_horaria: String,
    pub moneda: String,
    pub correo_dueno: String,
    pub paga_hasta: Option<String>,
}

pub struct SolicitudPago {
    /// La elige quien envía; repetirla no registra otro pago.
    pub clave: Uuid,
    pub fecha: String,
    pub valor: i64,
    pub medio: String,
    pub paga_hasta: String,
}

pub struct Resumen {
    pub barberia: DatosBarberia,
    pub estado: EstadoBarberia,
    pub paso: Option<Paso>,
    pub pidio_premium: bool,
}

pub struct Detalle {
    pub barberia: DatosBarberia,
    pub estado: EstadoBarberia,
    pub duenos: Vec<Dueno>,
    pub pagos: Vec<Pago>,
    pub siguiente_paga_hasta: Fecha,
    pub paso: Option<Paso>,
    pub pidio_premium: bool,
    pub celular: Option<String>,
}

/// El paso solo interesa en prueba, o si se registró sola y ya pagó.
fn paso_de(b: &DatosBarberia, e: Option<&EnEmbudo>) -> Option<Paso> {
    let e = e?;
    (b.en_prueba || (e.celular.is_some() && e.hechos.con_pago)).then(|| e.hechos.paso())
}

fn leer_fecha(campo: &'static str, texto: &str) -> Result<Fecha, ErrorAcceso> {
    Fecha::desde_iso(texto).ok_or(ErrorAcceso::DatoNoValido(campo))
}

pub(crate) fn leer_correo(texto: &str) -> Result<String, ErrorAcceso> {
    let correo = texto.trim().to_lowercase();
    let valido = correo.len() <= 254
        && !correo.contains(char::is_whitespace)
        && correo.split_once('@').is_some_and(|(usuario, dominio)| {
            !usuario.is_empty() && dominio.contains('.') && !dominio.contains('@')
        });
    valido
        .then_some(correo)
        .ok_or(ErrorAcceso::DatoNoValido("correo"))
}

/// Casos de uso del superadministrador. Todos comprueban el permiso primero.
pub struct Administracion {
    identidades: Arc<Identidades>,
    repositorio: Arc<dyn RepositorioAdmin>,
    reloj: Arc<dyn Reloj>,
    novedades: Arc<dyn Novedades>,
}

impl Administracion {
    pub fn new(
        identidades: Arc<Identidades>,
        repositorio: Arc<dyn RepositorioAdmin>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self {
            identidades,
            repositorio,
            reloj,
            novedades: Arc::new(SinNovedades),
        }
    }

    pub fn con_novedades(mut self, novedades: Arc<dyn Novedades>) -> Self {
        self.novedades = novedades;
        self
    }

    fn estado(&self, b: &DatosBarberia) -> EstadoBarberia {
        let hoy = self.reloj.hoy(&b.zona_horaria);
        EstadoBarberia::calcular(hoy, b.paga_hasta, b.suspendida, b.en_prueba)
    }

    /// Primero las vencidas; dentro de cada grupo, la fecha más antigua.
    pub async fn listar(&self, token: &str) -> Result<Vec<Resumen>, ErrorAcceso> {
        self.identidades.superadmin(token).await?;
        let embudo: HashMap<Uuid, EnEmbudo> = self.embudo().await?;
        let mut lista: Vec<Resumen> = self
            .repositorio
            .listar()
            .await?
            .into_iter()
            .map(|barberia| {
                let e = embudo.get(&barberia.id);
                Resumen {
                    estado: self.estado(&barberia),
                    paso: paso_de(&barberia, e),
                    pidio_premium: e.is_some_and(|e| e.hechos.pidio),
                    barberia,
                }
            })
            .collect();
        lista.sort_by_key(|r| {
            let grupo = match r.estado {
                EstadoBarberia::Vencida => 0,
                EstadoBarberia::EnGracia => 1,
                EstadoBarberia::AlDia => 2,
                EstadoBarberia::Suspendida => 3,
            };
            (grupo, r.barberia.paga_hasta)
        });
        Ok(lista)
    }

    pub async fn ver(&self, token: &str, id: Uuid) -> Result<Detalle, ErrorAcceso> {
        self.identidades.superadmin(token).await?;
        self.detalle(id).await
    }

    pub async fn crear(&self, token: &str, s: SolicitudBarberia) -> Result<Detalle, ErrorAcceso> {
        let actor = self.identidades.superadmin(token).await?;
        let slug = Slug::new(&s.slug).map_err(|_| ErrorAcceso::DatoNoValido("enlace"))?;
        let nombre = s.nombre.trim();
        if !(1..=80).contains(&nombre.chars().count()) {
            return Err(ErrorAcceso::DatoNoValido("nombre"));
        }
        let correo_dueno = leer_correo(&s.correo_dueno)?;
        if !self.reloj.zona_valida(&s.zona_horaria) {
            return Err(ErrorAcceso::DatoNoValido("zona_horaria"));
        }
        if !MONEDAS.contains(&s.moneda.as_str()) {
            return Err(ErrorAcceso::DatoNoValido("moneda"));
        }
        let paga_hasta = match &s.paga_hasta {
            Some(texto) => leer_fecha("paga_hasta", texto)?,
            None => fin_de_prueba(self.reloj.hoy(&s.zona_horaria)),
        };
        let nueva = NuevaBarberia {
            slug,
            nombre: nombre.to_owned(),
            zona_horaria: s.zona_horaria,
            moneda: s.moneda,
            correo_dueno,
            paga_hasta,
        };
        match self.repositorio.crear(actor.id, &nueva).await? {
            Alta::Creada(id) => {
                self.novedades.creada(id, nueva.paga_hasta).await;
                self.detalle(id).await
            }
            Alta::EnlaceOcupado => Err(ErrorAcceso::EnlaceOcupado),
        }
    }

    pub async fn cambiar(
        &self,
        token: &str,
        id: Uuid,
        suspendida: Option<bool>,
        paga_hasta: Option<String>,
    ) -> Result<Detalle, ErrorAcceso> {
        let actor = self.identidades.superadmin(token).await?;
        let cambios = Cambios {
            suspendida,
            paga_hasta: paga_hasta
                .map(|t| leer_fecha("paga_hasta", &t))
                .transpose()?,
        };
        let existe = self.repositorio.cambiar(actor.id, id, &cambios).await?;
        self.si_existe(existe, id).await
    }

    pub async fn agregar_dueno(
        &self,
        token: &str,
        id: Uuid,
        correo: &str,
    ) -> Result<Detalle, ErrorAcceso> {
        let actor = self.identidades.superadmin(token).await?;
        let correo = leer_correo(correo)?;
        let existe = self
            .repositorio
            .agregar_dueno(actor.id, id, &correo)
            .await?;
        self.si_existe(existe, id).await
    }

    pub async fn quitar_dueno(
        &self,
        token: &str,
        id: Uuid,
        membresia: Uuid,
    ) -> Result<Detalle, ErrorAcceso> {
        let actor = self.identidades.superadmin(token).await?;
        match self
            .repositorio
            .quitar_dueno(actor.id, id, membresia)
            .await?
        {
            Retiro::Quitado => self.detalle(id).await,
            Retiro::NoExiste => Err(ErrorAcceso::NoEncontrada),
            Retiro::UltimoDueno => Err(ErrorAcceso::UltimoDueno),
        }
    }

    pub async fn registrar_pago(
        &self,
        token: &str,
        id: Uuid,
        s: SolicitudPago,
    ) -> Result<Detalle, ErrorAcceso> {
        let actor = self.identidades.superadmin(token).await?;
        let fecha = leer_fecha("fecha", &s.fecha)?;
        if s.valor <= 0 {
            return Err(ErrorAcceso::DatoNoValido("valor"));
        }
        let medio = MedioPago::desde_codigo(&s.medio).ok_or(ErrorAcceso::DatoNoValido("medio"))?;
        let pago = PagoNuevo {
            clave: s.clave,
            fecha,
            valor: s.valor,
            medio,
            paga_hasta: leer_fecha("paga_hasta", &s.paga_hasta)?,
        };
        let existe = self.repositorio.registrar_pago(actor.id, id, &pago).await?;
        self.si_existe(existe, id).await
    }

    async fn embudo(&self) -> Result<HashMap<Uuid, EnEmbudo>, ErrorAcceso> {
        let filas = self.repositorio.embudo().await?;
        Ok(filas.into_iter().map(|e| (e.barberia, e)).collect())
    }

    async fn si_existe(&self, existe: bool, id: Uuid) -> Result<Detalle, ErrorAcceso> {
        if !existe {
            return Err(ErrorAcceso::NoEncontrada);
        }
        self.detalle(id).await
    }

    async fn detalle(&self, id: Uuid) -> Result<Detalle, ErrorAcceso> {
        let e = self
            .repositorio
            .ver(id)
            .await?
            .ok_or(ErrorAcceso::NoEncontrada)?;
        let hoy = self.reloj.hoy(&e.barberia.zona_horaria);
        let mut embudo = self.embudo().await?;
        let extra = embudo.remove(&id);
        Ok(Detalle {
            paso: paso_de(&e.barberia, extra.as_ref()),
            pidio_premium: extra.as_ref().is_some_and(|x| x.hechos.pidio),
            celular: extra.and_then(|x| x.celular),
            estado: self.estado(&e.barberia),
            siguiente_paga_hasta: siguiente_paga_hasta(e.barberia.paga_hasta, hoy),
            barberia: e.barberia,
            duenos: e.duenos,
            pagos: e.pagos,
        })
    }
}
