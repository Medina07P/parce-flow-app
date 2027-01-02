//! La portada de un video, pedida solo al oEmbed de su red (spec 12a, §3).

use std::time::Duration;

use application::ObtenedorDePortadas;
use async_trait::async_trait;
use domain::{MAX_PORTADA, RedVideo, portada_permitida};
use reqwest::Url;
use serde::Deserialize;

pub struct PortadasPorOembed {
    cliente: reqwest::Client,
    youtube: String,
    tiktok: String,
    /// De dónde se puede descargar la miniatura que anuncia el oEmbed.
    permitida: fn(RedVideo, &str) -> bool,
}

#[derive(Deserialize)]
struct Oembed {
    thumbnail_url: String,
}

impl PortadasPorOembed {
    pub fn new() -> Result<Self, reqwest::Error> {
        Self::en(
            "https://www.youtube.com/oembed".into(),
            "https://www.tiktok.com/oembed".into(),
            portada_permitida,
        )
    }

    pub fn en(
        youtube: String,
        tiktok: String,
        permitida: fn(RedVideo, &str) -> bool,
    ) -> Result<Self, reqwest::Error> {
        // Sin redirecciones: llevarían fuera de los dominios permitidos.
        let cliente = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(5))
            .build()?;
        Ok(Self {
            cliente,
            youtube,
            tiktok,
            permitida,
        })
    }

    async fn leer(&self, url: Url) -> Option<Vec<u8>> {
        let mut respuesta = self.cliente.get(url).send().await.ok()?;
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
}

#[async_trait]
impl ObtenedorDePortadas for PortadasPorOembed {
    async fn portada(&self, red: RedVideo, enlace: &str) -> Option<Vec<u8>> {
        let oembed = match red {
            RedVideo::YouTube => &self.youtube,
            RedVideo::TikTok => &self.tiktok,
            RedVideo::Instagram | RedVideo::Facebook | RedVideo::Drive => return None,
        };
        let consulta =
            Url::parse_with_params(oembed, [("url", enlace), ("format", "json")]).ok()?;
        let datos: Oembed = serde_json::from_slice(&self.leer(consulta).await?).ok()?;
        if !(self.permitida)(red, &datos.thumbnail_url) {
            return None;
        }
        self.leer(Url::parse(&datos.thumbnail_url).ok()?).await
    }
}
