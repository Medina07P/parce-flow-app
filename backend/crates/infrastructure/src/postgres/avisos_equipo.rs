//! Los dispositivos de un miembro: rol `parce_app`, que solo alcanza los suyos.

use application::{ErrorRepositorio, Miembro, RepositorioAvisosEquipo};
use async_trait::async_trait;

use super::catalogo::abrir;
use super::{RepositorioPostgres, fallo};

#[async_trait]
impl RepositorioAvisosEquipo for RepositorioPostgres {
    async fn guardar_dispositivo(&self, m: &Miembro, token: &str) -> Result<(), ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        sqlx::query!(
            "INSERT INTO suscripcion_aviso (barberia_id, usuario_id, token) VALUES ($1, $2, $3)
             ON CONFLICT (barberia_id, usuario_id, token) DO NOTHING",
            m.barberia_id,
            m.usuario_id,
            token
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        // Cinco dispositivos por usuario.
        sqlx::query!(
            "DELETE FROM suscripcion_aviso
             WHERE barberia_id = $1 AND usuario_id = $2 AND token NOT IN (
                 SELECT token FROM suscripcion_aviso WHERE barberia_id = $1 AND usuario_id = $2
                 ORDER BY creada_en DESC, token LIMIT 5)",
            m.barberia_id,
            m.usuario_id
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }

    async fn quitar_dispositivo(&self, m: &Miembro, token: &str) -> Result<(), ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        sqlx::query!(
            "DELETE FROM suscripcion_aviso
             WHERE barberia_id = $1 AND usuario_id = $2 AND token = $3",
            m.barberia_id,
            m.usuario_id,
            token
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }
}
