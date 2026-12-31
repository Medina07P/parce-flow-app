//! Los avisos de premios: rol `parce_publico`.

use application::{DestinoDePremio, ErrorRepositorio, RepositorioPremios};
use async_trait::async_trait;
use uuid::Uuid;

use super::publico::RepositorioPublico;
use super::{fallo, fijar};

#[async_trait]
impl RepositorioPremios for RepositorioPublico {
    async fn aceptar(
        &self,
        barberia: Uuid,
        cita: Uuid,
        token: &str,
        si: bool,
    ) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        fijar(&mut tx, "app.cita", &cita.to_string()).await?;
        sqlx::query!(
            "UPDATE suscripcion_aviso SET premios = $3 WHERE cita_id = $1 AND token = $2",
            cita,
            token,
            si
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }

    async fn por_avisar(
        &self,
        barberia: Uuid,
        cita: Uuid,
    ) -> Result<Option<Uuid>, ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        sqlx::query_scalar!("SELECT premio_de_cita_por_avisar($1)", cita)
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)
    }

    async fn destinos(
        &self,
        barberia: Uuid,
        premio: Uuid,
    ) -> Result<Vec<DestinoDePremio>, ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        let filas = sqlx::query!(
            r#"SELECT barberia AS "barberia!", token AS "token!", cita_id AS "cita!"
               FROM avisos_de_premio($1)"#,
            premio
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(filas
            .into_iter()
            .map(|f| DestinoDePremio {
                barberia: f.barberia,
                token: f.token,
                cita: f.cita,
            })
            .collect())
    }

    async fn avisado(&self, barberia: Uuid, premio: Uuid) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        sqlx::query!("SELECT premio_avisado($1)::text AS _hecho", premio)
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }
}
