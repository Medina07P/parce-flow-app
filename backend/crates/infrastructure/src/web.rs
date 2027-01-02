//! Consulta la página de un enlace de cualquier sitio, solo en internet (spec 34, §3).

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use application::{DeLaWeb, Reproductor};
use domain::{MAX_PORTADA, direccion_publica, es_archivo_de_video, leer_anuncio, leer_web};
use reqwest::{Url, dns, header};

const MAX_HTML: usize = 512 * 1024;
const SALTOS: usize = 3;

/// Entrega solo las direcciones permitidas: es a las que se conecta el cliente.
struct SoloPublicas(fn(IpAddr) -> bool);

impl dns::Resolve for SoloPublicas {
    fn resolve(&self, nombre: dns::Name) -> dns::Resolving {
        let permitida = self.0;
        Box::pin(async move {
            let todas = tokio::net::lookup_host((nombre.as_str(), 0)).await?;
            let buenas: Vec<SocketAddr> = todas.filter(|d| permitida(d.ip())).collect();
            if buenas.is_empty() {
                return Err("sin dirección pública".into());
            }
            Ok(Box::new(buenas.into_iter()) as dns::Addrs)
        })
    }
}

pub struct ConsultaWeb {
    cliente: reqwest::Client,
    permitida: fn(&Url) -> bool,
}

impl ConsultaWeb {
    pub fn new() -> Result<Self, reqwest::Error> {
        // Cada salto se vuelve a validar; una IP escrita no pasa por el resolvedor y aquí se rechaza.
        Self::en(|url| leer_web(url.as_str()).is_some(), direccion_publica)
    }

    pub fn en(permitida: fn(&Url) -> bool, ip: fn(IpAddr) -> bool) -> Result<Self, reqwest::Error> {
        let cliente = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(5))
            .no_proxy()
            .dns_resolver(Arc::new(SoloPublicas(ip)))
            .user_agent("parce-flow (+https://parceflow.com)")
            .build()?;
        Ok(Self { cliente, permitida })
    }

    /// Sigue hasta tres saltos comprobando cada destino.
    async fn pedir(&self, mut url: Url) -> Option<(Url, reqwest::Response)> {
        for _ in 0..=SALTOS {
            if !(self.permitida)(&url) {
                return None;
            }
            let respuesta = self.cliente.get(url.clone()).send().await.ok()?;
            if !respuesta.status().is_redirection() {
                return respuesta.status().is_success().then_some((url, respuesta));
            }
            let destino = respuesta.headers().get(header::LOCATION)?.to_str().ok()?;
            url = url.join(destino).ok()?;
        }
        None
    }

    async fn imagen(&self, url: Url) -> Option<Vec<u8>> {
        let (_, respuesta) = self.pedir(url).await?;
        leer(respuesta, MAX_PORTADA, false).await
    }

    /// Lo que la página anuncia sirve si es `https` y de un sitio que podríamos aceptar.
    fn aceptable(&self, base: &Url, direccion: Option<String>) -> Option<String> {
        let url = base.join(&direccion?).ok()?;
        ((self.permitida)(&url) && url.as_str().len() <= 1000).then(|| url.into())
    }

    pub async fn consultar(&self, enlace: &str) -> DeLaWeb {
        if es_archivo_de_video(enlace) {
            return DeLaWeb {
                portada: None,
                reproductor: Some(Reproductor::Archivo(enlace.into())),
            };
        }
        self.de_la_pagina(enlace).await.unwrap_or_default()
    }

    async fn de_la_pagina(&self, enlace: &str) -> Option<DeLaWeb> {
        let (url, respuesta) = self.pedir(Url::parse(enlace).ok()?).await?;
        let tipo = respuesta.headers().get(header::CONTENT_TYPE);
        let tipo = tipo
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_owned();
        if tipo.starts_with("image/") {
            return Some(DeLaWeb {
                portada: leer(respuesta, MAX_PORTADA, false).await,
                reproductor: None,
            });
        }
        if !tipo.starts_with("text/html") {
            return None;
        }
        let html = leer(respuesta, MAX_HTML, true).await?;
        let anuncio = leer_anuncio(&String::from_utf8_lossy(&html));
        let portada = match anuncio.imagen.and_then(|i| url.join(&i).ok()) {
            Some(imagen) => self.imagen(imagen).await,
            None => None,
        };
        let reproductor = self
            .aceptable(&url, anuncio.archivo)
            .map(Reproductor::Archivo)
            .or_else(|| self.aceptable(&url, anuncio.marco).map(Reproductor::Marco));
        Some(DeLaWeb {
            portada,
            reproductor,
        })
    }
}

/// Hasta `maximo` bytes. Si `recorta`, se queda con el comienzo; si no, rechaza.
async fn leer(mut respuesta: reqwest::Response, maximo: usize, recorta: bool) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    while let Some(trozo) = respuesta.chunk().await.ok()? {
        if bytes.len() + trozo.len() > maximo {
            if !recorta {
                return None;
            }
            bytes.extend_from_slice(&trozo[..maximo - bytes.len()]);
            break;
        }
        bytes.extend_from_slice(&trozo);
    }
    Some(bytes)
}
