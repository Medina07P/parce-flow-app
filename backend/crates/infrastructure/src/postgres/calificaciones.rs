//! Calificaciones del equipo. Las políticas deciden quién ve y quién oculta.

use application::{
    CalificacionEquipo, ErrorRepositorio, Miembro, PaginaCalificaciones, RepositorioCalificaciones,
};
use async_trait::async_trait;
use domain::POR_PAGINA_PANEL;
use uuid::Uuid;

use super::catalogo::{abrir, cerrar};
use super::publico::fecha;
use super::{RepositorioPostgres, fallo};

#[async_trait]
impl RepositorioCalificaciones for RepositorioPostgres {
    async fn calificaciones(
        &self,
        m: &Miembro,
        barbero: Option<Uuid>,
        pagina: u32,
    ) -> Result<PaginaCalificaciones, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let resumen = sqlx::query!(
            r#"SELECT round(avg(k.estrellas), 1)::float8 AS promedio, count(*) AS "total!"
               FROM calificacion k
               JOIN cita c ON c.id = k.cita_id AND c.estado = 'completada'
               WHERE k.barberia_id = $1 AND ($2::uuid IS NULL OR k.barbero_id = $2)"#,
            m.barberia_id,
            barbero
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        let desde = i64::from(pagina) * POR_PAGINA_PANEL;
        let filas = sqlx::query!(
            r#"SELECT k.cita_id, k.barbero_id, b.nombre AS barbero, k.estrellas, k.nombre,
                      k.comentario,
                      to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'YYYY-MM-DD') AS "fecha!",
                      (k.oculta_en IS NOT NULL) AS "oculta!"
               FROM calificacion k
               JOIN cita c ON c.id = k.cita_id AND c.estado = 'completada'
               JOIN barbero b ON b.id = k.barbero_id
               JOIN barberia n ON n.id = k.barberia_id
               WHERE k.barberia_id = $1 AND ($2::uuid IS NULL OR k.barbero_id = $2)
               ORDER BY k.creada_en DESC, k.cita_id LIMIT $3 OFFSET $4"#,
            m.barberia_id,
            barbero,
            POR_PAGINA_PANEL,
            desde
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(PaginaCalificaciones {
            promedio: resumen.promedio,
            total: u32::try_from(resumen.total).unwrap_or(u32::MAX),
            hay_mas: desde + POR_PAGINA_PANEL < resumen.total,
            lista: filas
                .into_iter()
                .map(|f| {
                    Ok(CalificacionEquipo {
                        cita_id: f.cita_id,
                        barbero_id: f.barbero_id,
                        barbero: f.barbero,
                        estrellas: f.estrellas.try_into().unwrap_or_default(),
                        nombre: f.nombre,
                        comentario: f.comentario,
                        fecha: fecha(&f.fecha)?,
                        oculta: f.oculta,
                    })
                })
                .collect::<Result<_, ErrorRepositorio>>()?,
        })
    }

    async fn ocultar_calificacion(
        &self,
        m: &Miembro,
        cita: Uuid,
        oculta: bool,
    ) -> Result<bool, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let cambiadas = sqlx::query!(
            "UPDATE calificacion
             SET oculta_en = CASE WHEN $3 THEN now() END,
                 oculta_por = CASE WHEN $3 THEN $4::uuid END
             WHERE barberia_id = $1 AND cita_id = $2",
            m.barberia_id,
            cita,
            oculta,
            m.usuario_id
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        if cambiadas.rows_affected() == 0 {
            return Ok(false);
        }
        let accion = if oculta {
            "calificacion_oculta"
        } else {
            "calificacion_mostrada"
        };
        cerrar(tx, m, accion, cita).await?;
        Ok(true)
    }
}
