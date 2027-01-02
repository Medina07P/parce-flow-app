use std::sync::Arc;

use domain::{EstadoBarberia, Fecha, Rol};
use uuid::Uuid;

use crate::puertos::*;

#[derive(Debug, thiserror::Error)]
pub enum ErrorAcceso {
    #[error("falta iniciar sesión")]
    SinSesion,
    #[error("el correo no está verificado")]
    CorreoSinVerificar,
    #[error("no existe")]
    NoEncontrada,
    #[error("la barbería está suspendida")]
    BarberiaSuspendida,
    #[error("no tienes permiso")]
    SinPermiso,
    #[error("el enlace ya está ocupado")]
    EnlaceOcupado,
    #[error("ese correo o ese celular ya usaron la prueba")]
    PruebaUsada,
    #[error("la barbería debe tener al menos un dueño")]
    UltimoDueno,
    #[error("el archivo no es una imagen válida")]
    ImagenNoValida,
    #[error("el portafolio está lleno")]
    PortafolioLleno,
    #[error("ese enlace no es de un video que aceptemos")]
    EnlaceNoValido,
    #[error("falta confirmar el permiso de las personas que aparecen")]
    PermisoDeImagenRequerido,
    #[error("falta la imagen de portada")]
    PortadaRequerida,
    #[error("el permiso ya fue respondido")]
    PermisoYaRespondido,
    #[error("esa cita ya cambió")]
    CitaCambio,
    #[error("esa cita ya se le pagó al barbero")]
    CitaPagada,
    #[error("el saldo cambió")]
    SaldoCambio,
    #[error("la nota cambió mientras escribías")]
    NotaCambio,
    #[error("ese cliente tiene citas por venir")]
    ClienteConCitas,
    /// Lleva el nombre de quien ya tiene ese celular.
    #[error("ese celular ya es de otro cliente")]
    CelularRepetido(String),
    #[error("alguien tomó esa hora")]
    FranjaOcupada,
    #[error("la barbería no está recibiendo reservas")]
    NoRecibeReservas,
    #[error("esa hora no está disponible")]
    FueraDeHorario,
    #[error("ya tienes el máximo de citas")]
    LimiteDeCitas,
    #[error("demasiadas peticiones, espera un momento")]
    DemasiadasPeticiones,
    #[error("ese día todavía tiene horas libres")]
    HayCupo,
    #[error("ya estás en espera en varios días")]
    LimiteDeEspera,
    #[error("no pudimos comprobar que eres una persona")]
    VerificacionFallida,
    #[error("no encontramos esa cita")]
    CitaNoEncontrada,
    #[error("ya pasó el plazo para cancelar")]
    PlazoVencido,
    #[error("esa cita ya está en otra cuenta")]
    CitaDeOtraCuenta,
    /// Ya hay tres fotos de «Mi corte».
    #[error("ya hay tres fotos")]
    FotosLlenas,
    #[error("esa cita no se puede calificar")]
    CitaNoCalificable,
    #[error("no pudimos programar el aviso, intenta de nuevo")]
    AvisoNoProgramado,
    #[error("dato no válido: {0}")]
    DatoNoValido(&'static str),
    #[error(transparent)]
    Repositorio(#[from] ErrorRepositorio),
}

pub struct Yo {
    pub correo: String,
    pub es_superadmin: bool,
    pub barberias: Vec<Membresia>,
}

pub struct Panel {
    pub id: Uuid,
    pub slug: String,
    pub nombre: String,
    pub rol: Rol,
    pub estado: EstadoBarberia,
    pub moneda: String,
    pub en_prueba: bool,
    /// Días de prueba que quedan, contando hoy.
    pub dias_prueba: Option<i32>,
    pub pidio_premium: bool,
}

/// Alguien con acceso a una barbería que no está suspendida.
#[derive(Debug, Clone, Copy)]
pub struct Miembro {
    pub usuario_id: Uuid,
    pub barberia_id: Uuid,
    pub rol: Rol,
    /// Hoy en la zona de la barbería.
    pub hoy: Fecha,
    /// Minuto del día en esa zona.
    pub minuto: u16,
}

/// Casos de uso de identidad y acceso.
pub struct Identidades {
    verificador: Arc<dyn VerificadorIdentidad>,
    repositorio: Arc<dyn RepositorioIdentidad>,
    reloj: Arc<dyn Reloj>,
}

impl Identidades {
    pub fn new(
        verificador: Arc<dyn VerificadorIdentidad>,
        repositorio: Arc<dyn RepositorioIdentidad>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self {
            verificador,
            repositorio,
            reloj,
        }
    }

    pub async fn yo(&self, token: &str) -> Result<Yo, ErrorAcceso> {
        let (identidad, usuario) = self.ingresar(token).await?;
        let Some(usuario) = usuario else {
            return Ok(Yo {
                correo: identidad.correo,
                es_superadmin: false,
                barberias: vec![],
            });
        };
        Ok(Yo {
            barberias: self.repositorio.membresias(usuario.id).await?,
            correo: usuario.correo,
            es_superadmin: usuario.es_superadmin,
        })
    }

    pub async fn panel(&self, token: &str, barberia: Uuid) -> Result<Panel, ErrorAcceso> {
        let (_, b, estado) = self.entrar(token, barberia).await?;
        let dias = b.paga_hasta.dias() - self.reloj.hoy(&b.zona_horaria).dias() + 1;
        Ok(Panel {
            id: b.id,
            slug: b.slug,
            nombre: b.nombre,
            rol: b.rol,
            estado,
            moneda: b.moneda,
            en_prueba: b.en_prueba,
            dias_prueba: (b.en_prueba && dias > 0).then_some(dias),
            pidio_premium: b.pidio_premium,
        })
    }

    /// Quién actúa en una barbería. Base de todo permiso dentro de ella.
    pub async fn miembro(&self, token: &str, barberia: Uuid) -> Result<Miembro, ErrorAcceso> {
        let (usuario, b, _) = self.entrar(token, barberia).await?;
        let (hoy, minuto) = self.reloj.ahora(&b.zona_horaria, 0);
        Ok(Miembro {
            usuario_id: usuario.id,
            barberia_id: b.id,
            rol: b.rol,
            hoy,
            minuto,
        })
    }

    async fn entrar(
        &self,
        token: &str,
        barberia: Uuid,
    ) -> Result<(Usuario, BarberiaDeUsuario, EstadoBarberia), ErrorAcceso> {
        let (_, usuario) = self.ingresar(token).await?;
        let usuario = usuario.ok_or(ErrorAcceso::NoEncontrada)?;
        let b = self
            .repositorio
            .barberia_de(usuario.id, barberia)
            .await?
            .ok_or(ErrorAcceso::NoEncontrada)?;
        let hoy = self.reloj.hoy(&b.zona_horaria);
        let estado = EstadoBarberia::calcular(hoy, b.paga_hasta, b.suspendida, b.en_prueba);
        if !estado.permite_entrar() {
            return Err(ErrorAcceso::BarberiaSuspendida);
        }
        Ok((usuario, b, estado))
    }

    /// Quién es, solo si es superadministrador.
    pub async fn superadmin(&self, token: &str) -> Result<Usuario, ErrorAcceso> {
        let (_, usuario) = self.ingresar(token).await?;
        usuario
            .filter(|u| u.es_superadmin)
            .ok_or(ErrorAcceso::SinPermiso)
    }

    /// Valida el token. Solo registra a quien ya existe o fue invitado.
    async fn ingresar(
        &self,
        token: &str,
    ) -> Result<(IdentidadExterna, Option<Usuario>), ErrorAcceso> {
        let mut identidad = self
            .verificador
            .verificar(token)
            .await
            .map_err(|_| ErrorAcceso::SinSesion)?;
        if !identidad.correo_verificado {
            return Err(ErrorAcceso::CorreoSinVerificar);
        }
        identidad.correo = identidad.correo.trim().to_lowercase();
        let usuario = if self.repositorio.conocido(&identidad.correo).await? {
            Some(self.repositorio.registrar(&identidad).await?)
        } else {
            None
        };
        Ok((identidad, usuario))
    }
}
