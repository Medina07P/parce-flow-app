use application::{ErrorRepositorio, NuevoRegistro, RepositorioRegistro, ResultadoRegistro};
use async_trait::async_trait;
use uuid::Uuid;

use super::{RepositorioPostgres, fallo, fijar};

#[async_trait]
impl RepositorioRegistro for RepositorioPostgres {
    async fn enlace_libre(&self, slug: &str) -> Result<bool, ErrorRepositorio> {
        let fila = sqlx::query!(r#"SELECT enlace_libre($1) AS "libre!""#, slug)
            .fetch_one(&self.0)
            .await
            .map_err(fallo)?;
        Ok(fila.libre)
    }

    async fn registrar_barberia(
        &self,
        n: &NuevoRegistro,
    ) -> Result<ResultadoRegistro, ErrorRepositorio> {
        let mut tx = self.0.begin().await.map_err(fallo)?;
        fijar(&mut tx, "app.correo", &n.correo).await?;
        let fila = sqlx::query!(
            r#"SELECT resultado AS "resultado!", barberia FROM registrar_barberia(
                 $1, $2, $3, $4, $5, $6, $7, DATE '1970-01-01' + $8::int)"#,
            n.uid,
            n.persona,
            n.slug.as_str(),
            n.nombre,
            n.celular,
            n.barbero.as_deref() as Option<&str>,
            n.version,
            n.paga_hasta.dias()
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        match fila.resultado.as_str() {
            "creada" => {
                let id = fila
                    .barberia
                    .ok_or_else(|| ErrorRepositorio("registro sin barbería".into()))?;
                tx.commit().await.map_err(fallo)?;
                Ok(ResultadoRegistro::Creada(id))
            }
            "enlace_ocupado" => Ok(ResultadoRegistro::EnlaceOcupado),
            "prueba_usada" => Ok(ResultadoRegistro::PruebaUsada),
            otro => Err(ErrorRepositorio(format!("resultado desconocido: {otro}"))),
        }
    }

    async fn pedir_premium(&self, usuario: Uuid, barberia: Uuid) -> Result<bool, ErrorRepositorio> {
        let mut tx = self.0.begin().await.map_err(fallo)?;
        fijar(&mut tx, "app.usuario_id", &usuario.to_string()).await?;
        let fila = sqlx::query!(r#"SELECT pedir_premium($1) AS "nueva!""#, barberia)
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
        tx.commit().await.map_err(fallo)?;
        Ok(fila.nueva)
    }
}
