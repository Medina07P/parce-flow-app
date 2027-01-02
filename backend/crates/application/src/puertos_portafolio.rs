//! Lo que necesita el portafolio del barbero.

use async_trait::async_trait;
use domain::RedVideo;
use uuid::Uuid;

use crate::Miembro;
use crate::puertos::ErrorRepositorio;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Medio {
    Foto,
    Video {
        red: RedVideo,
        enlace: String,
    },
    /// De cualquier otro sitio (spec 34).
    Web {
        enlace: String,
        reproductor: Option<Reproductor>,
    },
}

/// Lo que otro sitio ofrece para ver su video dentro de la página.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reproductor {
    Archivo(String),
    Marco(String),
}

/// Lo que se pudo averiguar de un enlace de cualquier sitio.
#[derive(Debug, Default, Clone)]
pub struct DeLaWeb {
    pub portada: Option<Vec<u8>>,
    pub reproductor: Option<Reproductor>,
}

#[derive(Debug, Clone)]
pub struct Publicacion {
    pub id: Uuid,
    pub medio: Medio,
    /// Nombre del archivo en el almacén.
    pub portada: String,
    pub texto: String,
}

#[derive(Debug, Clone)]
pub struct Album {
    /// De la más reciente a la más antigua.
    pub publicaciones: Vec<Publicacion>,
    /// Quien pregunta ya confirmó tener permiso de las personas que aparecen.
    pub permiso_confirmado: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AltaPublicacion {
    Hecha,
    Lleno,
}

/// El permiso ya lo comprobó el caso de uso.
#[async_trait]
pub trait RepositorioPortafolio: Send + Sync {
    async fn album(&self, m: &Miembro, barbero: Uuid) -> Result<Album, ErrorRepositorio>;

    /// Bajo un candado por barbero: cuenta, registra el permiso si `confirma`,
    /// inserta y audita.
    async fn publicar(
        &self,
        m: &Miembro,
        barbero: Uuid,
        medio: &Medio,
        portada: &str,
        texto: &str,
        confirma: bool,
    ) -> Result<AltaPublicacion, ErrorRepositorio>;

    /// Devuelve la portada para borrarla; `None` si no existe.
    async fn quitar(
        &self,
        m: &Miembro,
        barbero: Uuid,
        publicacion: Uuid,
    ) -> Result<Option<String>, ErrorRepositorio>;
}

#[async_trait]
pub trait ObtenedorDePortadas: Send + Sync {
    /// `None` si la red no la entrega o no responde.
    async fn portada(&self, red: RedVideo, enlace: &str) -> Option<Vec<u8>>;

    /// La dirección completa de un enlace corto, si su red la entrega.
    async fn enlace_completo(&self, _red: RedVideo, _enlace: &str) -> Option<String> {
        None
    }

    /// Portada y reproductor de un sitio que no es de las redes conocidas.
    async fn de_la_web(&self, _enlace: &str) -> DeLaWeb {
        DeLaWeb::default()
    }
}
