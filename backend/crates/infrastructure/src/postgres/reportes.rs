use application::{ErrorRepositorio, IngresoBarbero, Miembro, RepositorioReportes};
use async_trait::async_trait;
use domain::Rango;

use super::catalogo::abrir;
use super::{RepositorioPostgres, fallo};

#[async_trait]
impl RepositorioReportes for RepositorioPostgres {
    async fn ingresos(
        &self,
        m: &Miembro,
        actual: Rango,
        anterior: Rango,
    ) -> Result<Vec<IngresoBarbero>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let filas = sqlx::query!(
            r#"SELECT b.id, b.nombre,
                      coalesce(sum(c.precio) FILTER (WHERE d.dia >= $2::text::date), 0)::int8
                        AS "total!",
                      count(*) FILTER (WHERE d.dia >= $2::text::date) AS "citas!",
                      coalesce(sum(c.precio) FILTER (WHERE d.dia < $2::text::date), 0)::int8
                        AS "anterior!"
               FROM cita c
               JOIN barberia n ON n.id = c.barberia_id
               JOIN barbero b ON b.id = c.barbero_id
               CROSS JOIN LATERAL
                 (SELECT (lower(c.periodo) AT TIME ZONE n.zona_horaria)::date AS dia) d
               WHERE c.barberia_id = $1 AND c.estado = 'completada'
                 AND (d.dia BETWEEN $2::text::date AND $3::text::date
                      OR d.dia BETWEEN $4::text::date AND $5::text::date)
               GROUP BY b.id, b.nombre
               ORDER BY lower(b.nombre), b.id"#,
            m.barberia_id,
            actual.desde.to_string(),
            actual.hasta.to_string(),
            anterior.desde.to_string(),
            anterior.hasta.to_string()
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(filas
            .into_iter()
            .map(|f| IngresoBarbero {
                id: f.id,
                nombre: f.nombre,
                total: f.total,
                citas: f.citas,
                anterior: f.anterior,
            })
            .collect())
    }
}
