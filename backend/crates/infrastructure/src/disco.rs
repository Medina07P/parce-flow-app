//! Fotos en una carpeta local, para desarrollo y pruebas. En producción van a R2.

use std::io::ErrorKind;
use std::path::PathBuf;

use application::{AlmacenDeImagenes, ErrorRepositorio};
use async_trait::async_trait;
use domain::TipoImagen;
use uuid::Uuid;

pub struct AlmacenEnDisco(PathBuf);

impl AlmacenEnDisco {
    pub fn new(carpeta: PathBuf) -> Self {
        Self(carpeta)
    }

    /// Solo los nombres que este almacén genera: así nada sale de la carpeta.
    fn ruta(&self, nombre: &str) -> Option<(PathBuf, TipoImagen)> {
        let (base, extension) = nombre.split_once('.')?;
        let id: Uuid = base.parse().ok()?;
        if id.to_string() != base {
            return None;
        }
        Some((self.0.join(nombre), TipoImagen::desde_extension(extension)?))
    }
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
