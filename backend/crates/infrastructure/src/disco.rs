//! Fotos en una carpeta local, para desarrollo y pruebas. En producción van a R2.

use std::io::ErrorKind;
use std::path::PathBuf;

use application::{AlmacenDeImagenes, ErrorRepositorio, RegistroDeBorrados};
use async_trait::async_trait;
use domain::TipoImagen;
use uuid::Uuid;

pub struct AlmacenEnDisco(PathBuf);

impl AlmacenEnDisco {
    pub fn new(carpeta: PathBuf) -> Self {
        Self(carpeta)
    }

    /// Las fotos de los clientes: en una subcarpeta que el almacén público no alcanza.
    pub fn privado(carpeta: PathBuf) -> Self {
        Self(carpeta.join("privadas"))
    }

    fn ruta(&self, nombre: &str) -> Option<(PathBuf, TipoImagen)> {
        Some((self.0.join(nombre), tipo_de(nombre)?))
    }
}

/// Solo los nombres que generan los almacenes, `uuid.extensión`: así nada sale de su sitio.
pub(crate) fn tipo_de(nombre: &str) -> Option<TipoImagen> {
    let (base, extension) = nombre.split_once('.')?;
    let id: Uuid = base.parse().ok()?;
    if id.to_string() != base {
        return None;
    }
    TipoImagen::desde_extension(extension)
}

fn fallo(error: std::io::Error) -> ErrorRepositorio {
    ErrorRepositorio(error.to_string())
}

#[async_trait]
impl AlmacenDeImagenes for AlmacenEnDisco {
    async fn guardar(&self, tipo: TipoImagen, bytes: &[u8]) -> Result<String, ErrorRepositorio> {
        let nombre = format!("{}.{}", Uuid::new_v4(), tipo.extension());
        tokio::fs::create_dir_all(&self.0).await.map_err(fallo)?;
        tokio::fs::write(self.0.join(&nombre), bytes)
            .await
            .map_err(fallo)?;
        Ok(nombre)
    }

    async fn leer(&self, nombre: &str) -> Result<Option<(TipoImagen, Vec<u8>)>, ErrorRepositorio> {
        let Some((ruta, tipo)) = self.ruta(nombre) else {
            return Ok(None);
        };
        match tokio::fs::read(ruta).await {
            Ok(bytes) => Ok(Some((tipo, bytes))),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(fallo(e)),
        }
    }

    async fn borrar(&self, nombre: &str) -> Result<(), ErrorRepositorio> {
        let Some((ruta, _)) = self.ruta(nombre) else {
            return Ok(());
        };
        match tokio::fs::remove_file(ruta).await {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(fallo(e)),
            _ => Ok(()),
        }
    }
}

#[async_trait]
impl RegistroDeBorrados for AlmacenEnDisco {
    async fn anotar(&self, barberia: Uuid, cliente: Uuid) -> Result<(), ErrorRepositorio> {
        let carpeta = self.0.join("borrados").join(barberia.to_string());
        tokio::fs::create_dir_all(&carpeta).await.map_err(fallo)?;
        tokio::fs::write(carpeta.join(cliente.to_string()), b"borrado\n")
            .await
            .map_err(fallo)
    }
}
