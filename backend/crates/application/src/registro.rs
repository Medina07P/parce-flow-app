use std::sync::Arc;

use domain::{Rol, Slug, celular_colombiano, fin_de_prueba, nombre_valido};
use uuid::Uuid;

use crate::*;

/// Versión de los términos y la política que se aceptan al registrarse.
pub const TERMINOS_VERSION: &str = "2026-12-31.2";
const ZONA: &str = "America/Bogota";

pub struct SolicitudRegistro {
    pub nombre: String,
    pub slug: String,
    pub celular: String,
    pub barbero: Option<String>,
    pub acepta: bool,
    pub comprobante: String,
}

pub struct Registro {
    identidades: Arc<Identidades>,
    verificador: Arc<dyn VerificadorIdentidad>,
    humano: Arc<dyn VerificadorHumano>,
    repositorio: Arc<dyn RepositorioRegistro>,
    reloj: Arc<dyn Reloj>,
    novedades: Arc<dyn Novedades>,
}

impl Registro {
    pub fn new(
        identidades: Arc<Identidades>,
        verificador: Arc<dyn VerificadorIdentidad>,
        humano: Arc<dyn VerificadorHumano>,
        repositorio: Arc<dyn RepositorioRegistro>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self {
            identidades,
            verificador,
            humano,
            repositorio,
            reloj,
            novedades: Arc::new(SinNovedades),
        }
    }

    pub fn con_novedades(mut self, novedades: Arc<dyn Novedades>) -> Self {
        self.novedades = novedades;
        self
    }

    /// Quien se registra todavía no es usuario: basta el token con el correo verificado.
    async fn identidad(&self, token: &str) -> Result<IdentidadExterna, ErrorAcceso> {
        let mut identidad = self
            .verificador
            .verificar(token)
            .await
            .map_err(|_| ErrorAcceso::SinSesion)?;
        if !identidad.correo_verificado {
            return Err(ErrorAcceso::CorreoSinVerificar);
        }
        identidad.correo = identidad.correo.trim().to_lowercase();
        Ok(identidad)
    }

    pub async fn enlace_libre(&self, token: &str, slug: &str) -> Result<bool, ErrorAcceso> {
        self.identidad(token).await?;
        let slug = Slug::new(slug).map_err(|_| ErrorAcceso::DatoNoValido("enlace"))?;
        Ok(self.repositorio.enlace_libre(slug.as_str()).await?)
    }

    pub async fn crear(
        &self,
        token: &str,
        s: SolicitudRegistro,
        ip: &str,
    ) -> Result<String, ErrorAcceso> {
        let identidad = self.identidad(token).await?;
        let nombre = nombre_valido(&s.nombre).ok_or(ErrorAcceso::DatoNoValido("nombre"))?;
        let slug = Slug::new(&s.slug).map_err(|_| ErrorAcceso::DatoNoValido("enlace"))?;
        let celular =
            celular_colombiano(&s.celular).ok_or(ErrorAcceso::DatoNoValido("celular_dueno"))?;
        let barbero = s
            .barbero
            .as_deref()
            .map(|b| nombre_valido(b).ok_or(ErrorAcceso::DatoNoValido("nombre_barbero")))
            .transpose()?
            .map(str::to_owned);
        if !s.acepta {
            return Err(ErrorAcceso::DatoNoValido("terminos"));
        }
        if !self.humano.verificar(&s.comprobante, ip).await {
            return Err(ErrorAcceso::VerificacionFallida);
        }
        let nuevo = NuevoRegistro {
            uid: identidad.uid,
            correo: identidad.correo,
            persona: identidad.nombre,
            slug,
            nombre: nombre.to_owned(),
            celular,
            barbero,
            version: TERMINOS_VERSION,
            paga_hasta: fin_de_prueba(self.reloj.hoy(ZONA)),
        };
        match self.repositorio.registrar_barberia(&nuevo).await? {
            ResultadoRegistro::Creada(id) => {
                self.novedades.registrada(id, nuevo.paga_hasta).await;
                Ok(nuevo.slug.to_string())
            }
            ResultadoRegistro::EnlaceOcupado => Err(ErrorAcceso::EnlaceOcupado),
            ResultadoRegistro::PruebaUsada => Err(ErrorAcceso::PruebaUsada),
        }
    }

    pub async fn pedir_premium(&self, token: &str, barberia: Uuid) -> Result<(), ErrorAcceso> {
        let miembro = self.identidades.miembro(token, barberia).await?;
        if miembro.rol != Rol::Dueno {
            return Err(ErrorAcceso::SinPermiso);
        }
        let nueva = self
            .repositorio
            .pedir_premium(miembro.usuario_id, miembro.barberia_id)
            .await?;
        // Pedir de nuevo el mismo día no repite el aviso.
        if nueva {
            self.novedades.pidio_premium(miembro.barberia_id).await;
        }
        Ok(())
    }
}
