//! Los fallos del navegador (spec 28). Anotar no pide sesión; ver y resolver, superadministrador.

use std::sync::Arc;

use async_trait::async_trait;
use domain::tachar;
use uuid::Uuid;

use crate::{ErrorAcceso, ErrorRepositorio, Identidades};

/// Lo que manda el navegador.
#[derive(Debug, Clone)]
pub struct ErrorNuevo {
    pub mensaje: String,
    pub traza: String,
    pub pantalla: String,
    pub version: String,
    pub equipo: String,
}

/// Un error agrupado, como lo ve el superadministrador.
#[derive(Debug, Clone)]
pub struct ErrorAnotado {
    pub id: Uuid,
    pub mensaje: String,
    pub traza: String,
    pub pantalla: String,
    pub version: String,
    pub equipo: String,
    pub veces: i32,
    /// `AAAA-MM-DD HH:MM`, hora de Colombia.
    pub primera: String,
    pub ultima: String,
}

/// Lo cumple el repositorio público: quien falla puede no tener sesión.
#[async_trait]
pub trait RepositorioDeAnotacion: Send + Sync {
    /// `true` si hay que avisar.
    async fn anotar(&self, error: &ErrorNuevo) -> Result<bool, ErrorRepositorio>;
}

#[async_trait]
pub trait RepositorioDeErrores: Send + Sync {
    /// Sin resolver, el más reciente primero.
    async fn errores(&self, usuario: Uuid) -> Result<Vec<ErrorAnotado>, ErrorRepositorio>;
    async fn resolver(&self, usuario: Uuid, id: Uuid) -> Result<(), ErrorRepositorio>;
}

/// Nunca falla.
#[async_trait]
pub trait AvisaErrores: Send + Sync {
    async fn error_nuevo(&self, pantalla: &str);
}

/// Tachado y recortado, en ese orden: un corte no debe dejar medio dato a la vista.
fn limpio(texto: &str, tope: usize) -> String {
    tachar(texto.trim()).chars().take(tope).collect()
}

pub struct ErroresDelNavegador {
    identidades: Arc<Identidades>,
    anotacion: Arc<dyn RepositorioDeAnotacion>,
    lista: Arc<dyn RepositorioDeErrores>,
    avisos: Arc<dyn AvisaErrores>,
}

impl ErroresDelNavegador {
    pub fn new(
        identidades: Arc<Identidades>,
        anotacion: Arc<dyn RepositorioDeAnotacion>,
        lista: Arc<dyn RepositorioDeErrores>,
        avisos: Arc<dyn AvisaErrores>,
    ) -> Self {
        Self {
            identidades,
            anotacion,
            lista,
            avisos,
        }
    }

    pub async fn anotar(&self, e: ErrorNuevo) -> Result<(), ErrorAcceso> {
        let error = ErrorNuevo {
            mensaje: limpio(&e.mensaje, 300),
            traza: limpio(&e.traza, 2000),
            pantalla: limpio(&e.pantalla, 100),
            version: limpio(&e.version, 40),
            equipo: limpio(&e.equipo, 40),
        };
        if error.mensaje.is_empty() {
            return Err(ErrorAcceso::DatoNoValido("mensaje"));
        }
        if self.anotacion.anotar(&error).await? {
            self.avisos.error_nuevo(&error.pantalla).await;
        }
        Ok(())
    }

    pub async fn listar(&self, token: &str) -> Result<Vec<ErrorAnotado>, ErrorAcceso> {
        let yo = self.identidades.superadmin(token).await?;
        Ok(self.lista.errores(yo.id).await?)
    }

    pub async fn resolver(&self, token: &str, id: Uuid) -> Result<(), ErrorAcceso> {
        let yo = self.identidades.superadmin(token).await?;
        self.lista.resolver(yo.id, id).await?;
        Ok(())
    }
}
