//! Casos de uso del portafolio. El permiso es el mismo del perfil.

use std::sync::Arc;

use domain::{
    MAX_FOTO, MAX_PORTADA, MAX_PUBLICACIONES, RedVideo, TipoImagen, leer_texto, leer_video,
    leer_web, reproductor,
};
use uuid::Uuid;

use crate::puertos_portafolio::*;
use crate::{Catalogo, ErrorAcceso, Miembro};

/// Lo que llega al publicar. Sin enlace es una foto; con él, un video.
pub struct Envio {
    pub enlace: Option<String>,
    pub imagen: Option<Vec<u8>>,
    pub texto: String,
    pub acepta: bool,
}

/// Lo que resulta de leer el enlace pegado.
enum Enlace {
    Red(RedVideo, String),
    Web(String),
}

pub struct Portafolio {
    catalogo: Arc<Catalogo>,
    repositorio: Arc<dyn RepositorioPortafolio>,
    portadas: Arc<dyn ObtenedorDePortadas>,
}

fn imagen(bytes: Vec<u8>, maximo: usize) -> Option<(TipoImagen, Vec<u8>)> {
    let tipo = TipoImagen::detectar(&bytes).filter(|_| bytes.len() <= maximo)?;
    Some((tipo, bytes))
}

impl Portafolio {
    pub fn new(
        catalogo: Arc<Catalogo>,
        repositorio: Arc<dyn RepositorioPortafolio>,
        portadas: Arc<dyn ObtenedorDePortadas>,
    ) -> Self {
        Self {
            catalogo,
            repositorio,
            portadas,
        }
    }

    pub async fn album(
        &self,
        token: &str,
        barberia: Uuid,
        barbero: Uuid,
    ) -> Result<Album, ErrorAcceso> {
        let m = self.catalogo.del_perfil(token, barberia, barbero).await?;
        self.leer(&m, barbero).await
    }

    async fn leer(&self, m: &Miembro, barbero: Uuid) -> Result<Album, ErrorAcceso> {
        Ok(self.repositorio.album(m, barbero).await?)
    }

    pub async fn publicar(
        &self,
        token: &str,
        barberia: Uuid,
        barbero: Uuid,
        envio: Envio,
    ) -> Result<Album, ErrorAcceso> {
        let m = self.catalogo.del_perfil(token, barberia, barbero).await?;
        let texto = leer_texto(&envio.texto).ok_or(ErrorAcceso::DatoNoValido("texto"))?;
        let enlace = envio.enlace.as_deref().map(str::trim);
        let video = match enlace.filter(|e| !e.is_empty()) {
            Some(enlace) => Some(match leer_video(enlace) {
                Some((red, enlace)) => Enlace::Red(red, enlace),
                None => Enlace::Web(leer_web(enlace).ok_or(ErrorAcceso::EnlaceNoValido)?),
            }),
            None => None,
        };
        let propia = match envio.imagen {
            Some(bytes) => Some(imagen(bytes, MAX_FOTO).ok_or(ErrorAcceso::ImagenNoValida)?),
            None => None,
        };
        // Antes de salir a buscar la portada o de guardar nada.
        let album = self.leer(&m, barbero).await?;
        if !album.permiso_confirmado && !envio.acepta {
            return Err(ErrorAcceso::PermisoDeImagenRequerido);
        }
        if album.publicaciones.len() >= MAX_PUBLICACIONES {
            return Err(ErrorAcceso::PortafolioLleno);
        }
        let ((tipo, bytes), medio) = match (video, propia) {
            (None, Some(foto)) => (foto, Medio::Foto),
            (None, None) => return Err(ErrorAcceso::ImagenNoValida),
            (Some(Enlace::Web(enlace)), propia) => {
                let hallado = self.portadas.de_la_web(&enlace).await;
                let portada = match propia {
                    Some(propia) => propia,
                    None => hallado
                        .portada
                        .and_then(|bytes| imagen(bytes, MAX_PORTADA))
                        .ok_or(ErrorAcceso::PortadaRequerida)?,
                };
                let medio = Medio::Web {
                    enlace,
                    reproductor: hallado.reproductor,
                };
                (portada, medio)
            }
            (Some(Enlace::Red(red, enlace)), propia) => {
                // De un enlace corto de TikTok no sale reproductor.
                let enlace = match red {
                    RedVideo::TikTok if reproductor(red, &enlace).is_none() => self
                        .portadas
                        .enlace_completo(red, &enlace)
                        .await
                        .filter(|e| leer_video(e).is_some_and(|(r, _)| r == red))
                        .unwrap_or(enlace),
                    _ => enlace,
                };
                let portada = match propia {
                    Some(propia) => propia,
                    None => self
                        .portadas
                        .portada(red, &enlace)
                        .await
                        .and_then(|bytes| imagen(bytes, MAX_PORTADA))
                        .ok_or(ErrorAcceso::PortadaRequerida)?,
                };
                (portada, Medio::Video { red, enlace })
            }
        };
        let nombre = self.catalogo.almacen.guardar(tipo, &bytes).await?;
        let confirma = !album.permiso_confirmado;
        let alta = self
            .repositorio
            .publicar(&m, barbero, &medio, &nombre, &texto, confirma)
            .await;
        match alta {
            Ok(AltaPublicacion::Hecha) => self.leer(&m, barbero).await,
            Ok(AltaPublicacion::Lleno) => {
                self.catalogo.olvidar(Some(nombre)).await;
                Err(ErrorAcceso::PortafolioLleno)
            }
            Err(error) => {
                self.catalogo.olvidar(Some(nombre)).await;
                Err(error.into())
            }
        }
    }

    pub async fn quitar(
        &self,
        token: &str,
        barberia: Uuid,
        barbero: Uuid,
        publicacion: Uuid,
    ) -> Result<Album, ErrorAcceso> {
        let m = self.catalogo.del_perfil(token, barberia, barbero).await?;
        let portada = self
            .repositorio
            .quitar(&m, barbero, publicacion)
            .await?
            .ok_or(ErrorAcceso::NoEncontrada)?;
        self.catalogo.olvidar(Some(portada)).await;
        self.leer(&m, barbero).await
    }
}
