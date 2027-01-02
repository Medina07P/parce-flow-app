//! Las suscripciones a avisos: rol `parce_publico`, fijado a una sola cita.

use application::{AlEquipo, CitaAviso, ErrorRepositorio, RepositorioAvisos, Suscrito};
use async_trait::async_trait;
use domain::leer_hora;
use uuid::Uuid;

use super::publico::{RepositorioPublico, Tx, fecha};
use super::{fallo, fijar};

impl RepositorioPublico {
    async fn abrir_cita(&self, barberia: Uuid, cita: Uuid) -> Result<Tx, ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        fijar(&mut tx, "app.cita", &cita.to_string()).await?;
        Ok(tx)
    }
}

#[async_trait]
impl RepositorioAvisos for RepositorioPublico {
    async fn cita(
        &self,
        barberia: Uuid,
        cita: Uuid,
    ) -> Result<Option<CitaAviso>, ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        let fila = sqlx::query!(
            r#"SELECT n.nombre AS barberia, n.plazo_cancelacion_h,
                      to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'YYYY-MM-DD') AS "fecha!",
                      to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'HH24:MI') AS "hora!",
                      extract(epoch FROM lower(c.periodo))::bigint AS "inicio!",
                      (c.estado IN ('reservada', 'confirmada')) AS "en_pie!",
                      (c.asistencia_en IS NOT NULL) AS "asiste!"
               FROM cita c JOIN barberia n ON n.id = c.barberia_id
               WHERE c.barberia_id = $1 AND c.id = $2 AND c.anonimizada_en IS NULL"#,
            barberia,
            cita
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        fila.map(|f| {
            Ok(CitaAviso {
                barberia: f.barberia,
                fecha: fecha(&f.fecha)?,
                minuto: leer_hora(&f.hora)
                    .ok_or_else(|| ErrorRepositorio("hora ilegible".into()))?,
                inicio: f.inicio,
                plazo_h: f.plazo_cancelacion_h.into(),
                en_pie: f.en_pie,
                asiste: f.asiste,
            })
        })
        .transpose()
    }

    async fn guardar(
        &self,
        barberia: Uuid,
        cita: Uuid,
        token: &str,
    ) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir_cita(barberia, cita).await?;
        sqlx::query!("SELECT limpiar_avisos_pasados()::text AS _hecho")
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
        sqlx::query!(
            "INSERT INTO suscripcion_aviso (barberia_id, cita_id, token) VALUES ($1, $2, $3)
             ON CONFLICT (cita_id, token) DO NOTHING",
            barberia,
            cita,
            token
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        // Tres dispositivos por cita.
        sqlx::query!(
            "DELETE FROM suscripcion_aviso WHERE cita_id = $1 AND token NOT IN (
                 SELECT token FROM suscripcion_aviso WHERE cita_id = $1
                 ORDER BY creada_en DESC, token LIMIT 3)",
            cita
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }

    async fn quitar(
        &self,
        barberia: Uuid,
        cita: Uuid,
        token: &str,
    ) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir_cita(barberia, cita).await?;
        sqlx::query!(
            "DELETE FROM suscripcion_aviso WHERE cita_id = $1 AND token = $2",
            cita,
            token
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }

    async fn suscritos(
        &self,
        barberia: Uuid,
        cita: Uuid,
    ) -> Result<Vec<Suscrito>, ErrorRepositorio> {
        let mut tx = self.abrir_cita(barberia, cita).await?;
        let filas = sqlx::query!(
            "SELECT token, recordado_de FROM suscripcion_aviso WHERE cita_id = $1
             ORDER BY creada_en, token",
            cita
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(filas
            .into_iter()
            .map(|f| Suscrito {
                token: f.token,
                recordado_de: f.recordado_de,
            })
            .collect())
    }

    async fn recordado(
        &self,
        barberia: Uuid,
        cita: Uuid,
        token: &str,
        inicio: i64,
    ) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir_cita(barberia, cita).await?;
        sqlx::query!(
            "UPDATE suscripcion_aviso SET recordado_de = $3 WHERE cita_id = $1 AND token = $2",
            cita,
            token,
            inicio
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }

    async fn en_espera(&self, barberia: Uuid, cita: Uuid) -> Result<u32, ErrorRepositorio> {
        let mut tx = self.abrir_cita(barberia, cita).await?;
        let fila = sqlx::query!(r#"SELECT espera_de_cita() AS "total!""#)
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
        Ok(u32::try_from(fila.total).unwrap_or(u32::MAX))
    }

    async fn equipo(
        &self,
        barberia: Uuid,
        cita: Uuid,
        excepto: Option<Uuid>,
        tambien: Option<Uuid>,
    ) -> Result<Vec<AlEquipo>, ErrorRepositorio> {
        let mut tx = self.abrir_cita(barberia, cita).await?;
        let filas = sqlx::query!(
            r#"SELECT token AS "token!", nombre AS "nombre!", servicio AS "servicio!",
                      fecha AS "fecha!", hora AS "hora!", slug AS "slug!"
               FROM avisos_de_equipo($1, $2)"#,
            excepto,
            tambien
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        filas
            .into_iter()
            .map(|f| {
                Ok(AlEquipo {
                    token: f.token,
                    nombre: f.nombre,
                    servicio: f.servicio,
                    fecha: fecha(&f.fecha)?,
                    minuto: leer_hora(&f.hora)
                        .ok_or_else(|| ErrorRepositorio("hora ilegible".into()))?,
                    slug: f.slug,
                })
            })
            .collect()
    }

    async fn olvidar_equipo(
        &self,
        barberia: Uuid,
        cita: Uuid,
        token: &str,
    ) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir_cita(barberia, cita).await?;
        sqlx::query!("SELECT olvidar_aviso_de_equipo($1)::text AS _hecho", token)
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }
}
