use application::{
    DatosPagina, ErrorRepositorio, ImagenLocal, MiPagina, Miembro, Redes, RepositorioPagina,
};
use async_trait::async_trait;

use super::catalogo::{abrir, cerrar};
use super::{RepositorioPostgres, fallo};

#[async_trait]
impl RepositorioPagina for RepositorioPostgres {
    async fn pagina(&self, m: &Miembro) -> Result<MiPagina, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let f = sqlx::query!(
            "SELECT logo, portada, descripcion, direccion, mapa, instagram, tiktok, youtube,
                    facebook, paleta, fondo
             FROM barberia WHERE id = $1",
            m.barberia_id
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(MiPagina {
            datos: DatosPagina {
                descripcion: f.descripcion,
                direccion: f.direccion,
                mapa: f.mapa,
                redes: Redes {
                    instagram: f.instagram,
                    tiktok: f.tiktok,
                    youtube: f.youtube,
                    facebook: f.facebook,
                },
                paleta: f.paleta,
                fondo: f.fondo,
            },
            logo: f.logo,
            portada: f.portada,
        })
    }

    async fn guardar_pagina(&self, m: &Miembro, d: &DatosPagina) -> Result<(), ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        sqlx::query!(
            "UPDATE barberia SET descripcion = $2, direccion = $3, mapa = $4, instagram = $5,
                    tiktok = $6, youtube = $7, facebook = $8, paleta = $9,
                    fondo = $10
             WHERE id = $1",
            m.barberia_id,
            d.descripcion,
            d.direccion,
            d.mapa,
            d.redes.instagram,
            d.redes.tiktok,
            d.redes.youtube,
            d.redes.facebook,
            d.paleta,
            d.fondo
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        cerrar(tx, m, "pagina_cambiada", m.barberia_id).await
    }

    async fn cambiar_imagen(
        &self,
        m: &Miembro,
        cual: ImagenLocal,
        nombre: Option<&str>,
    ) -> Result<Option<String>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let actual = sqlx::query!(
            "SELECT logo, portada FROM barberia WHERE id = $1 FOR UPDATE",
            m.barberia_id
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        let (anterior, cambio, accion) = match cual {
            ImagenLocal::Logo => (
                actual.logo,
                sqlx::query!(
                    "UPDATE barberia SET logo = $2 WHERE id = $1",
                    m.barberia_id,
                    nombre
                ),
                "logo_cambiado",
            ),
            ImagenLocal::Portada => (
                actual.portada,
                sqlx::query!(
                    "UPDATE barberia SET portada = $2 WHERE id = $1",
                    m.barberia_id,
                    nombre
                ),
                "portada_cambiada",
            ),
        };
        cambio.execute(&mut *tx).await.map_err(fallo)?;
        cerrar(tx, m, accion, m.barberia_id).await?;
        Ok(anterior)
    }
}
