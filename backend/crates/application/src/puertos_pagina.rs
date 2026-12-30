//! Puertos de la página de la barbería (spec 13).

use async_trait::async_trait;

use crate::{ErrorRepositorio, Miembro, Redes};

#[derive(Debug, Clone, Default)]
pub struct DatosPagina {
    pub descripcion: String,
    pub direccion: String,
    pub mapa: Option<String>,
    pub redes: Redes,
    pub paleta: String,
    /// `#rrggbb`. Sin él, la página va en claro u oscuro.
    pub fondo: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct MiPagina {
    pub datos: DatosPagina,
    /// Nombre del archivo.
    pub logo: Option<String>,
    /// Nombre del archivo.
    pub portada: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImagenLocal {
    Logo,
    Portada,
}

#[async_trait]
pub trait RepositorioPagina: Send + Sync {
    async fn pagina(&self, m: &Miembro) -> Result<MiPagina, ErrorRepositorio>;
    async fn guardar_pagina(
        &self,
        m: &Miembro,
        datos: &DatosPagina,
    ) -> Result<(), ErrorRepositorio>;
    /// Devuelve el archivo que tenía antes.
    async fn cambiar_imagen(
        &self,
        m: &Miembro,
        cual: ImagenLocal,
        nombre: Option<&str>,
    ) -> Result<Option<String>, ErrorRepositorio>;
}
