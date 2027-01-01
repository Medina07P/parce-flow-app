//! Cloudflare R2 por su interfaz de S3, con la firma V4 de AWS.

use std::time::Duration;

use application::{AlmacenDeImagenes, ErrorRepositorio, RegistroDeBorrados};
use async_trait::async_trait;
use aws_lc_rs::{digest, hmac};
use domain::TipoImagen;
use reqwest::{Method, StatusCode, Url};
use uuid::Uuid;

use crate::disco::tipo_de;

pub struct R2 {
    cliente: reqwest::Client,
    /// `extremo/bucket`.
    base: String,
    id: String,
    secreto: String,
    /// Delante del nombre de cada foto.
    prefijo: &'static str,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn huella(bytes: &[u8]) -> String {
    hex(digest::digest(&digest::SHA256, bytes).as_ref())
}

fn hmac_de(clave: &[u8], dato: &str) -> hmac::Tag {
    hmac::sign(&hmac::Key::new(hmac::HMAC_SHA256, clave), dato.as_bytes())
}

/// La cabecera `Authorization`. `cabeceras` van en minúsculas y en orden alfabético.
#[allow(clippy::too_many_arguments)]
pub fn autorizacion(
    id: &str,
    secreto: &str,
    region: &str,
    metodo: &str,
    ruta: &str,
    cabeceras: &[(&str, &str)],
    cuerpo: &str,
    fecha: &str,
) -> String {
    let dia = &fecha[..8];
    let canonicas: String = cabeceras
        .iter()
        .map(|(n, v)| format!("{n}:{v}\n"))
        .collect();
    let firmadas = cabeceras
        .iter()
        .map(|(n, _)| *n)
        .collect::<Vec<_>>()
        .join(";");
    // La segunda línea vacía es la consulta: aquí nunca hay.
    let peticion = format!("{metodo}\n{ruta}\n\n{canonicas}\n{firmadas}\n{cuerpo}");
    let alcance = format!("{dia}/{region}/s3/aws4_request");
    let texto = format!(
        "AWS4-HMAC-SHA256\n{fecha}\n{alcance}\n{}",
        huella(peticion.as_bytes())
    );
    let mut clave = hmac_de(format!("AWS4{secreto}").as_bytes(), dia);
    for parte in [region, "s3", "aws4_request"] {
        clave = hmac_de(clave.as_ref(), parte);
    }
    let firma = hex(hmac_de(clave.as_ref(), &texto).as_ref());
    format!("AWS4-HMAC-SHA256 Credential={id}/{alcance},SignedHeaders={firmadas},Signature={firma}")
}

fn sin_direccion(error: reqwest::Error) -> ErrorRepositorio {
    ErrorRepositorio(format!("R2: {}", error.without_url()))
}

impl R2 {
    pub fn new(cuenta: &str, bucket: &str, id: String, secreto: String) -> Result<Self, String> {
        Self::en(
            &format!("https://{cuenta}.r2.cloudflarestorage.com"),
            bucket,
            id,
            secreto,
        )
    }

    pub fn en(extremo: &str, bucket: &str, id: String, secreto: String) -> Result<Self, String> {
        let base = format!("{extremo}/{bucket}");
        Url::parse(&base).map_err(|_| "la dirección de R2 no es válida".to_owned())?;
        Ok(Self {
            cliente: reqwest::Client::new(),
            base,
            id,
            secreto,
            prefijo: "",
        })
    }

    /// El mismo bucket, bajo `privadas/`: la ruta pública solo conoce nombres sin carpeta.
    pub fn privado(mut self) -> Self {
        self.prefijo = "privadas/";
        self
    }

    fn clave(&self, nombre: &str) -> String {
        format!("{}{nombre}", self.prefijo)
    }

    async fn pedir(
        &self,
        metodo: Method,
        clave: &str,
        cuerpo: Vec<u8>,
    ) -> Result<reqwest::Response, ErrorRepositorio> {
        let url = Url::parse(&format!("{}/{clave}", self.base))
            .map_err(|_| ErrorRepositorio("R2: clave no válida".into()))?;
        let mut anfitrion = url.host_str().unwrap_or_default().to_owned();
        if let Some(puerto) = url.port() {
            anfitrion = format!("{anfitrion}:{puerto}");
        }
        let fecha = jiff::Timestamp::now()
            .strftime("%Y%m%dT%H%M%SZ")
            .to_string();
        let contenido = huella(&cuerpo);
        let firma = autorizacion(
            &self.id,
            &self.secreto,
            "auto",
            metodo.as_str(),
            url.path(),
            &[
                ("host", &anfitrion),
                ("x-amz-content-sha256", &contenido),
                ("x-amz-date", &fecha),
            ],
            &contenido,
            &fecha,
        );
        self.cliente
            .request(metodo, url)
            .timeout(Duration::from_secs(10))
            .header("authorization", firma)
            .header("x-amz-content-sha256", contenido)
            .header("x-amz-date", fecha)
            .body(cuerpo)
            .send()
            .await
            .map_err(sin_direccion)
    }

    pub async fn poner(&self, clave: &str, cuerpo: Vec<u8>) -> Result<(), ErrorRepositorio> {
        self.pedir(Method::PUT, clave, cuerpo)
            .await?
            .error_for_status()
            .map_err(sin_direccion)?;
        Ok(())
    }
}

#[async_trait]
impl AlmacenDeImagenes for R2 {
    async fn guardar(&self, tipo: TipoImagen, bytes: &[u8]) -> Result<String, ErrorRepositorio> {
        let nombre = format!("{}.{}", Uuid::new_v4(), tipo.extension());
        self.poner(&self.clave(&nombre), bytes.to_vec()).await?;
        Ok(nombre)
    }

    async fn leer(&self, nombre: &str) -> Result<Option<(TipoImagen, Vec<u8>)>, ErrorRepositorio> {
        let Some(tipo) = tipo_de(nombre) else {
            return Ok(None);
        };
        let respuesta = self
            .pedir(Method::GET, &self.clave(nombre), Vec::new())
            .await?;
        if respuesta.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let bytes = respuesta
            .error_for_status()
            .map_err(sin_direccion)?
            .bytes()
            .await
            .map_err(sin_direccion)?;
        Ok(Some((tipo, bytes.to_vec())))
    }

    async fn borrar(&self, nombre: &str) -> Result<(), ErrorRepositorio> {
        if tipo_de(nombre).is_none() {
            return Ok(());
        }
        self.pedir(Method::DELETE, &self.clave(nombre), Vec::new())
            .await?
            .error_for_status()
            .map_err(sin_direccion)?;
        Ok(())
    }
}

#[async_trait]
impl RegistroDeBorrados for R2 {
    async fn anotar(&self, barberia: Uuid, cliente: Uuid) -> Result<(), ErrorRepositorio> {
        self.poner(
            &format!("borrados/{barberia}/{cliente}"),
            b"borrado\n".to_vec(),
        )
        .await
    }
}
