//! «Mi corte» para el equipo: solo por las funciones de la base, que comprueban el permiso.

use application::{Corte, ErrorRepositorio, FotoCliente, Miembro, RepositorioCorte};
use async_trait::async_trait;
use uuid::Uuid;

use super::catalogo::abrir;
use super::cuentas::tipo_foto;
use super::{RepositorioPostgres, fallo};

#[async_trait]
impl RepositorioCorte for RepositorioPostgres {
    async fn corte_de_cita(
        &self,
        m: &Miembro,
        cita: Uuid,
    ) -> Result<Option<Corte>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let Some(fila) = sqlx::query!(r#"SELECT nota AS "nota!" FROM corte_de_cita($1)"#, cita)
            .fetch_optional(&mut *tx)
            .await
            .map_err(fallo)?
        else {
            return Ok(None);
        };
        let fotos = sqlx::query!(
            r#"SELECT id AS "id!", tipo AS "tipo!", archivo AS "archivo!" FROM fotos_de_cita($1)"#,
            cita
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(Some(Corte {
            nota: fila.nota,
            mostrar: true,
            fotos: fotos
                .into_iter()
                .map(|f| FotoCliente {
                    id: f.id,
                    tipo: tipo_foto(&f.tipo),
                    archivo: f.archivo,
                })
                .collect(),
        }))
    }
}
