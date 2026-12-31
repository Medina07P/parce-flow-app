//! El enlace de la cita: rol `parce_publico`, con la barbería y la cita que dice el código.

use application::{
    AccionEnlace, CalificacionHecha, CitaEnlace, ErrorRepositorio, RepositorioEnlace,
};
use async_trait::async_trait;
use domain::{EstadoCita, QuienCancela, leer_hora};
use uuid::Uuid;

use super::publico::{RepositorioPublico, fecha};
use super::{fallo, fijar};

fn ilegible(dato: &str) -> ErrorRepositorio {
    ErrorRepositorio(format!("dato ilegible: {dato}"))
}

#[async_trait]
impl RepositorioEnlace for RepositorioPublico {
    async fn citas(
        &self,
        barberia: Uuid,
        citas: &[Uuid],
    ) -> Result<Vec<(Uuid, CitaEnlace)>, ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        let filas = sqlx::query!(
            r#"SELECT c.id AS cita_id, n.slug, n.nombre AS barberia, n.whatsapp, n.zona_horaria, n.moneda,
                      n.plazo_cancelacion_h, n.senal, n.logo, n.paleta, n.fondo, n.direccion, n.mapa, c.nombre, servicios_de_cita(c.id) AS "servicio!",
                      b.nombre AS barbero, c.precio, c.duracion_min, c.servicio_id, c.barbero_id,
                      ARRAY(SELECT v.servicio_id FROM cita_servicio v
                            WHERE v.cita_id = c.id ORDER BY v.orden) AS "servicios!",
                      to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'YYYY-MM-DD') AS "fecha!",
                      to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'HH24:MI') AS "hora!",
                      to_char(lower(c.periodo) AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"')
                        AS "inicio_utc!",
                      c.estado, c.cancelada_por, (c.asistencia_en IS NOT NULL) AS "asiste!",
                      c.movida, to_char(n.paga_hasta, 'YYYY-MM-DD') AS "paga_hasta!",
                      (n.suspendida_en IS NOT NULL) AS "suspendida!", n.en_prueba,
                      k.estrellas AS "estrellas?", k.comentario AS "comentario?"
               FROM cita c
               JOIN barbero b ON b.id = c.barbero_id
               JOIN barberia n ON n.id = c.barberia_id
               LEFT JOIN calificacion k ON k.cita_id = c.id
               WHERE c.barberia_id = $1 AND c.id = ANY($2) AND c.anonimizada_en IS NULL"#,
            barberia,
            citas
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        let citas = filas.into_iter().map(|f| {
            Ok((
                f.cita_id,
                CitaEnlace {
                    slug: f.slug,
                    barberia: f.barberia,
                    logo: f.logo,
                    paleta: f.paleta,
                    fondo: f.fondo,
                    direccion: f.direccion,
                    mapa: f.mapa,
                    whatsapp: f.whatsapp,
                    zona_horaria: f.zona_horaria,
                    moneda: f.moneda,
                    plazo_h: f.plazo_cancelacion_h.into(),
                    senal: f.senal,
                    nombre: f.nombre,
                    servicio_id: f.servicio_id,
                    servicios: if f.servicios.is_empty() {
                        vec![f.servicio_id]
                    } else {
                        f.servicios
                    },
                    servicio: f.servicio,
                    barbero_id: f.barbero_id,
                    barbero: f.barbero,
                    precio: f.precio,
                    duracion_min: f.duracion_min.into(),
                    fecha: fecha(&f.fecha)?,
                    inicio: leer_hora(&f.hora).ok_or_else(|| ilegible("hora"))?,
                    inicio_utc: f.inicio_utc,
                    estado: EstadoCita::desde_codigo(&f.estado)
                        .ok_or_else(|| ilegible("estado"))?,
                    cancelada_por: f
                        .cancelada_por
                        .as_deref()
                        .map(|q| {
                            QuienCancela::desde_codigo(q).ok_or_else(|| ilegible("cancelada_por"))
                        })
                        .transpose()?,
                    asiste: f.asiste,
                    movida: f.movida,
                    paga_hasta: fecha(&f.paga_hasta)?,
                    suspendida: f.suspendida,
                    en_prueba: f.en_prueba,
                    calificacion: f
                        .estrellas
                        .zip(f.comentario)
                        .map(|(estrellas, comentario)| CalificacionHecha {
                            estrellas: estrellas.try_into().unwrap_or_default(),
                            comentario,
                        }),
                },
            ))
        });
        citas.collect()
    }

    async fn aplicar(
        &self,
        barberia: Uuid,
        cita: Uuid,
        accion: AccionEnlace,
        inicio_utc: &str,
    ) -> Result<bool, ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        fijar(&mut tx, "app.cita", &cita.to_string()).await?;
        let (cambio, auditoria) = match accion {
            AccionEnlace::Asistir => (
                sqlx::query!(
                    r#"UPDATE cita SET asistencia_en = now()
                       WHERE barberia_id = $1 AND id = $2 AND asistencia_en IS NULL
                         AND estado IN ('reservada', 'confirmada')
                         AND to_char(lower(periodo) AT TIME ZONE 'UTC',
                                     'YYYY-MM-DD"T"HH24:MI:SS"Z"') = $3"#,
                    barberia,
                    cita,
                    inicio_utc
                )
                .execute(&mut *tx)
                .await,
                "asistencia_confirmada",
            ),
            AccionEnlace::Cancelar => (
                sqlx::query!(
                    r#"UPDATE cita SET estado = 'cancelada', cancelada_por = 'cliente'
                       WHERE barberia_id = $1 AND id = $2
                         AND estado IN ('reservada', 'confirmada')
                         AND to_char(lower(periodo) AT TIME ZONE 'UTC',
                                     'YYYY-MM-DD"T"HH24:MI:SS"Z"') = $3"#,
                    barberia,
                    cita,
                    inicio_utc
                )
                .execute(&mut *tx)
                .await,
                "cita_cancelada",
            ),
        };
        if cambio.map_err(fallo)?.rows_affected() == 0 {
            return Ok(false);
        }
        let detalle = format!(r#"{{"id":"{cita}"}}"#);
        sqlx::query!(
            "INSERT INTO auditoria (barberia_id, accion, detalle)
             VALUES ($1, $2, $3::text::jsonb)",
            barberia,
            auditoria,
            detalle
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)?;
        Ok(true)
    }

    async fn calificar(
        &self,
        barberia: Uuid,
        cita: Uuid,
        estrellas: u8,
        comentario: &str,
    ) -> Result<bool, ErrorRepositorio> {
        let mut tx = self.abrir(barberia).await?;
        fijar(&mut tx, "app.cita", &cita.to_string()).await?;
        let puestas = sqlx::query!(
            "INSERT INTO calificacion
                 (cita_id, barberia_id, barbero_id, estrellas, nombre, comentario)
             SELECT c.id, c.barberia_id, c.barbero_id, $3, left(split_part(c.nombre, ' ', 1), 60), $4
             FROM cita c
             WHERE c.barberia_id = $1 AND c.id = $2 AND c.estado = 'completada'
               AND c.anonimizada_en IS NULL
             ON CONFLICT (cita_id) DO NOTHING",
            barberia,
            cita,
            i16::from(estrellas),
            comentario
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        if puestas.rows_affected() == 0 {
            return Ok(false);
        }
        let detalle = format!(r#"{{"id":"{cita}"}}"#);
        sqlx::query!(
            "INSERT INTO auditoria (barberia_id, accion, detalle)
             VALUES ($1, 'cita_calificada', $2::text::jsonb)",
            barberia,
            detalle
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)?;
        Ok(true)
    }
}
