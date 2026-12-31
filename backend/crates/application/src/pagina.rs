//! «Mi página»: lo que el dueño publica de su barbería (spec 13). Niega por defecto.

use std::sync::Arc;

use domain::{
    MAX_DESCRIPCION_LOCAL, MAX_DIRECCION, MAX_FOTO, Red, Rol, TipoImagen, leer_enlace_de_red,
    leer_fondo, leer_mapa, leer_texto_local, paleta_valida,
};
use uuid::Uuid;

use crate::{
    AlmacenDeImagenes, DatosPagina, ErrorAcceso, Identidades, ImagenLocal, MiPagina, Miembro,
    Redes, RepositorioPagina,
};

pub struct PaginaLocal {
    identidades: Arc<Identidades>,
    repositorio: Arc<dyn RepositorioPagina>,
    almacen: Arc<dyn AlmacenDeImagenes>,
}

impl PaginaLocal {
    pub fn new(
        identidades: Arc<Identidades>,
        repositorio: Arc<dyn RepositorioPagina>,
        almacen: Arc<dyn AlmacenDeImagenes>,
    ) -> Self {
        Self {
            identidades,
            repositorio,
            almacen,
        }
    }

    async fn dueno(&self, token: &str, barberia: Uuid) -> Result<Miembro, ErrorAcceso> {
        let miembro = self.identidades.miembro(token, barberia).await?;
        match miembro.rol {
            Rol::Dueno => Ok(miembro),
            Rol::Barbero => Err(ErrorAcceso::SinPermiso),
        }
    }

    pub async fn ver(&self, token: &str, barberia: Uuid) -> Result<MiPagina, ErrorAcceso> {
        let m = self.dueno(token, barberia).await?;
        Ok(self.repositorio.pagina(&m).await?)
    }

    pub async fn guardar(
        &self,
        token: &str,
        barberia: Uuid,
        datos: DatosPagina,
    ) -> Result<MiPagina, ErrorAcceso> {
        let m = self.dueno(token, barberia).await?;
        self.repositorio
            .guardar_pagina(&m, &limpiar(datos)?)
            .await?;
        Ok(self.repositorio.pagina(&m).await?)
    }

    pub async fn poner(
        &self,
        token: &str,
        barberia: Uuid,
        cual: ImagenLocal,
        bytes: &[u8],
    ) -> Result<MiPagina, ErrorAcceso> {
        let m = self.dueno(token, barberia).await?;
        let tipo = TipoImagen::detectar(bytes)
            .filter(|_| bytes.len() <= MAX_FOTO)
            .ok_or(ErrorAcceso::ImagenNoValida)?;
        let nueva = self.almacen.guardar(tipo, bytes).await?;
        match self
            .repositorio
            .cambiar_imagen(&m, cual, Some(&nueva))
            .await
        {
            Ok(anterior) => self.olvidar(anterior).await,
            Err(error) => {
                self.olvidar(Some(nueva)).await;
                return Err(error.into());
            }
        }
        Ok(self.repositorio.pagina(&m).await?)
    }

    pub async fn quitar(
        &self,
        token: &str,
        barberia: Uuid,
        cual: ImagenLocal,
    ) -> Result<MiPagina, ErrorAcceso> {
        let m = self.dueno(token, barberia).await?;
        let anterior = self.repositorio.cambiar_imagen(&m, cual, None).await?;
        self.olvidar(anterior).await;
        Ok(self.repositorio.pagina(&m).await?)
    }

    /// El cambio ya está guardado: si el borrado falla, queda un archivo suelto y se anota.
    async fn olvidar(&self, nombre: Option<String>) {
        if let Some(nombre) = nombre
            && let Err(error) = self.almacen.borrar(&nombre).await
        {
            eprintln!("no se borró una imagen: {error}");
        }
    }
}

fn limpiar(d: DatosPagina) -> Result<DatosPagina, ErrorAcceso> {
    let red = |red, valor: Option<String>, campo| {
        leer_enlace_de_red(red, valor.as_deref().unwrap_or_default())
            .ok_or(ErrorAcceso::DatoNoValido(campo))
    };
    Ok(DatosPagina {
        descripcion: leer_texto_local(&d.descripcion, MAX_DESCRIPCION_LOCAL)
            .ok_or(ErrorAcceso::DatoNoValido("descripcion_local"))?,
        direccion: leer_texto_local(&d.direccion, MAX_DIRECCION)
            .ok_or(ErrorAcceso::DatoNoValido("direccion"))?,
        mapa: leer_mapa(d.mapa.as_deref().unwrap_or_default())
            .ok_or(ErrorAcceso::DatoNoValido("mapa"))?,
        redes: Redes {
            instagram: red(Red::Instagram, d.redes.instagram, "instagram")?,
            tiktok: red(Red::TikTok, d.redes.tiktok, "tiktok")?,
            youtube: red(Red::YouTube, d.redes.youtube, "youtube")?,
            facebook: red(Red::Facebook, d.redes.facebook, "facebook")?,
        },
        fondo: leer_fondo(d.fondo.as_deref().unwrap_or_default())
            .ok_or(ErrorAcceso::DatoNoValido("fondo"))?,
        paleta: if paleta_valida(&d.paleta) {
            d.paleta
        } else {
            return Err(ErrorAcceso::DatoNoValido("paleta"));
        },
    })
}
