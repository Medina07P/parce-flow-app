//! La portada de un video, pedida solo a su red (spec 12a, §3, y spec 33).

use std::time::Duration;

use application::{DeLaWeb, ObtenedorDePortadas};
use async_trait::async_trait;
use domain::{MAX_PORTADA, RedVideo, enlace_de_tiktok, id_de_drive, portada_permitida};
use reqwest::{Url, header::LOCATION};
use serde::Deserialize;

use crate::enlaces::Seguidor;
use crate::web::ConsultaWeb;

pub struct PortadasPorOembed {
    cliente: reqwest::Client,
    /// Para los enlaces de cualquier otro sitio.
    web: ConsultaWeb,
    enlaces: Seguidor,
    youtube: String,
    tiktok: String,
    drive: String,
    /// De dónde se puede descargar la miniatura que anuncia cada sitio.
    permitida: fn(RedVideo, &str) -> bool,
}

#[derive(Deserialize)]
struct Oembed {
    /// TikTok a veces no la manda: entonces la sube el barbero.
    thumbnail_url: Option<String>,
    embed_product_id: Option<String>,
}

impl PortadasPorOembed {
    pub fn new() -> Result<Self, reqwest::Error> {
        Self::en(
            "https://www.youtube.com/oembed".into(),
            "https://www.tiktok.com/oembed".into(),
            "https://drive.google.com/thumbnail".into(),
            portada_permitida,
        )
    }

    pub fn en(
        youtube: String,
        tiktok: String,
        drive: String,
        permitida: fn(RedVideo, &str) -> bool,
    ) -> Result<Self, reqwest::Error> {
        // Sin redirecciones: llevarían fuera de los dominios permitidos.
        let cliente = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(5))
            .build()?;
        Ok(Self {
            cliente,
            web: ConsultaWeb::new()?,
            enlaces: Seguidor::new()?,
            youtube,
            tiktok,
            drive,
            permitida,
        })
    }

    async fn leer(&self, url: Url) -> Option<Vec<u8>> {
        cuerpo(self.cliente.get(url).send().await.ok()?).await
    }

    async fn oembed(&self, base: &str, enlace: &str) -> Option<Oembed> {
        let consulta = Url::parse_with_params(base, [("url", enlace), ("format", "json")]).ok()?;
        serde_json::from_slice(&self.leer(consulta).await?).ok()
    }

    /// Drive contesta con un salto a su servidor de imágenes: se sigue solo ese.
    async fn miniatura_de_drive(&self, enlace: &str) -> Option<Vec<u8>> {
        let id = id_de_drive(enlace)?;
        let url =
            Url::parse_with_params(&self.drive, [("id", id.as_str()), ("sz", "w800")]).ok()?;
        let respuesta = self.cliente.get(url).send().await.ok()?;
        if !respuesta.status().is_redirection() {
            return cuerpo(respuesta).await;
        }
        let destino = respuesta.headers().get(LOCATION)?.to_str().ok()?;
        if !(self.permitida)(RedVideo::Drive, destino) {
            return None;
        }
        self.leer(Url::parse(destino).ok()?).await
    }
}

/// Solo una respuesta correcta y dentro del tamaño.
async fn cuerpo(mut respuesta: reqwest::Response) -> Option<Vec<u8>> {
    if !respuesta.status().is_success() {
        return None;
    }
    let mut bytes = Vec::new();
    while let Some(trozo) = respuesta.chunk().await.ok()? {
        if bytes.len() + trozo.len() > MAX_PORTADA {
            return None;
        }
        bytes.extend_from_slice(&trozo);
    }
    Some(bytes)
}

#[async_trait]
impl ObtenedorDePortadas for PortadasPorOembed {
    async fn portada(&self, red: RedVideo, enlace: &str) -> Option<Vec<u8>> {
        let base = match red {
            RedVideo::YouTube => &self.youtube,
            RedVideo::TikTok => &self.tiktok,
            RedVideo::Drive => return self.miniatura_de_drive(enlace).await,
            RedVideo::Instagram | RedVideo::Facebook => return None,
        };
        let miniatura = self.oembed(base, enlace).await?.thumbnail_url?;
        if !(self.permitida)(red, &miniatura) {
            return None;
        }
        self.leer(Url::parse(&miniatura).ok()?).await
    }

    async fn de_la_web(&self, enlace: &str) -> DeLaWeb {
        self.web.consultar(enlace).await
    }

    async fn enlace_completo(&self, red: RedVideo, enlace: &str) -> Option<String> {
        if red == RedVideo::TikTok {
            let datos = self.oembed(&self.tiktok, enlace).await;
            let id = datos.and_then(|d| d.embed_product_id);
            if let Some(completo) = id.and_then(|id| enlace_de_tiktok(&id)) {
                return Some(completo);
            }
        }
        self.enlaces.seguir(red, enlace).await
    }
}
