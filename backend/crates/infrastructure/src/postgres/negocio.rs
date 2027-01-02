//! Los dispositivos del superadministrador (rol `parce_app`) y los del dueño que termina la
//! prueba (rol `parce_publico`).

use application::{
    DestinoAdmin, DestinoPrueba, ErrorRepositorio, RepositorioNegocio, RepositorioPrueba,
};
use async_trait::async_trait;
use domain::Fecha;
use uuid::Uuid;

use super::publico::RepositorioPublico;
use super::{RepositorioPostgres, fallo, fijar};

impl RepositorioPostgres {
    pub(super) async fn abrir_admin(
        &self,
        usuario: Uuid,
    ) -> Result<sqlx::Transaction<'static, sqlx::Postgres>, ErrorRepositorio> {
        let mut tx = self.0.begin().await.map_err(fallo)?;
        fijar(&mut tx, "app.superadmin", "si").await?;
        fijar(&mut tx, "app.usuario_id", &usuario.to_string()).await?;
        Ok(tx)
    }
}

#[async_trait]
impl RepositorioNegocio for RepositorioPostgres {
    async fn guardar_admin(&self, usuario: Uuid, token: &str) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir_admin(usuario).await?;
        sqlx::query!(
            "INSERT INTO aviso_admin (usuario_id, token) VALUES ($1, $2)
             ON CONFLICT (usuario_id, token) DO NOTHING",
            usuario,
            token
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        // Cinco dispositivos por usuario.
        sqlx::query!(
            "DELETE FROM aviso_admin
             WHERE usuario_id = $1 AND token NOT IN (
                 SELECT token FROM aviso_admin WHERE usuario_id = $1
                 ORDER BY creada_en DESC, token LIMIT 5)",
            usuario
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }

    async fn quitar_admin(&self, usuario: Uuid, token: &str) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir_admin(usuario).await?;
        sqlx::query!(
            "DELETE FROM aviso_admin WHERE usuario_id = $1 AND token = $2",
            usuario,
            token
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }

    async fn de_admin(&self, barberia: Uuid) -> Result<Vec<DestinoAdmin>, ErrorRepositorio> {
        let filas = sqlx::query!(
            r#"SELECT token AS "token!", nombre AS "nombre!" FROM avisos_de_admin($1)"#,
            barberia
        )
        .fetch_all(&self.0)
        .await
        .map_err(fallo)?;
        Ok(filas
            .into_iter()
            .map(|f| DestinoAdmin {
                token: f.token,
                nombre: f.nombre,
            })
            .collect())
    }

    async fn dispositivos_de_admin(&self) -> Result<Vec<String>, ErrorRepositorio> {
        let filas = sqlx::query!(r#"SELECT token AS "token!" FROM dispositivos_de_admin()"#)
            .fetch_all(&self.0)
            .await
            .map_err(fallo)?;
        Ok(filas.into_iter().map(|f| f.token).collect())
    }

    async fn olvidar_admin(&self, token: &str) -> Result<(), ErrorRepositorio> {
        sqlx::query!("SELECT olvidar_aviso_de_admin($1)", token)
            .fetch_one(&self.0)
            .await
            .map_err(fallo)?;
        Ok(())
    }
}

#[async_trait]
impl RepositorioPrueba for RepositorioPublico {
    async fn del_dueno(
        &self,
        barberia: Uuid,
        hasta: Fecha,
    ) -> Result<Vec<DestinoPrueba>, ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        let filas = sqlx::query!(
            r#"SELECT token AS "token!", slug AS "slug!", nombre AS "nombre!"
               FROM avisos_fin_de_prueba(DATE '1970-01-01' + $1::int)"#,
            hasta.dias()
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(filas
            .into_iter()
            .map(|f| DestinoPrueba {
                token: f.token,
                slug: f.slug,
                nombre: f.nombre,
            })
            .collect())
    }

    async fn olvidar(&self, barberia: Uuid, token: &str) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        sqlx::query!("SELECT olvidar_aviso_de_equipo($1)", token)
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }
}
