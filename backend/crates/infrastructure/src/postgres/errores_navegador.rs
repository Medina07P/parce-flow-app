//! Los fallos del navegador: se anotan con `parce_publico` y los ve el superadministrador.

use application::{
    ErrorAnotado, ErrorNuevo, ErrorRepositorio, RepositorioDeAnotacion, RepositorioDeErrores,
};
use async_trait::async_trait;
use uuid::Uuid;

use super::publico::RepositorioPublico;
use super::{RepositorioPostgres, fallo};

#[async_trait]
impl RepositorioDeAnotacion for RepositorioPublico {
    async fn anotar(&self, e: &ErrorNuevo) -> Result<bool, ErrorRepositorio> {
        let mut tx = self.abrir_sin_barberia().await?;
        let fila = sqlx::query!(
            r#"SELECT anotar_error($1, $2, $3, $4, $5) AS "avisar!""#,
            e.mensaje,
            e.traza,
            e.pantalla,
            e.version,
            e.equipo
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)?;
        Ok(fila.avisar)
    }
}

#[async_trait]
impl RepositorioDeErrores for RepositorioPostgres {
    async fn errores(&self, usuario: Uuid) -> Result<Vec<ErrorAnotado>, ErrorRepositorio> {
        let mut tx = self.abrir_admin(usuario).await?;
        let filas = sqlx::query!(
            r#"SELECT id, mensaje, traza, pantalla, version, equipo, veces,
                      to_char(primera AT TIME ZONE 'America/Bogota', 'YYYY-MM-DD HH24:MI')
                        AS "primera!",
                      to_char(ultima AT TIME ZONE 'America/Bogota', 'YYYY-MM-DD HH24:MI')
                        AS "ultima!"
               FROM error_navegador
               WHERE resuelto_en IS NULL AND ultima >= now() - interval '30 days'
               ORDER BY error_navegador.ultima DESC, id"#
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(filas
            .into_iter()
            .map(|f| ErrorAnotado {
                id: f.id,
                mensaje: f.mensaje,
                traza: f.traza,
                pantalla: f.pantalla,
                version: f.version,
                equipo: f.equipo,
                veces: f.veces,
                primera: f.primera,
                ultima: f.ultima,
            })
            .collect())
    }

    async fn resolver(&self, usuario: Uuid, id: Uuid) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir_admin(usuario).await?;
        sqlx::query!(
            "UPDATE error_navegador SET resuelto_en = now() WHERE id = $1",
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }
}
