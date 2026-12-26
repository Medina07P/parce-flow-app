use application::{DatosPermiso, ErrorRepositorio, Miembro, Permiso, RepositorioPermisos};
use async_trait::async_trait;
use domain::{EstadoPermiso, Fecha, Periodo};
use uuid::Uuid;

use super::catalogo::{abrir, cerrar, corto};
use super::{RepositorioPostgres, fallo};

/// La ficha ligada a la cuenta de quien pregunta.
async fn ficha_de(
    repositorio: &RepositorioPostgres,
    m: &Miembro,
) -> Result<Option<Uuid>, ErrorRepositorio> {
    let mut tx = abrir(repositorio, m).await?;
    let fila = sqlx::query!(
        "SELECT b.id FROM barbero b JOIN membresia c ON c.id = b.membresia_id
         WHERE b.barberia_id = $1 AND c.usuario_id = $2",
        m.barberia_id,
        m.usuario_id
    )
    .fetch_optional(&mut *tx)
    .await
    .map_err(fallo)?;
    Ok(fila.map(|f| f.id))
}

#[async_trait]
impl RepositorioPermisos for RepositorioPostgres {
    async fn permisos(&self, m: &Miembro) -> Result<Vec<Permiso>, ErrorRepositorio> {
        let mia = ficha_de(self, m).await?;
        let mut tx = abrir(self, m).await?;
        // Las fechas viajan como días desde 1970 y los instantes, en UTC.
        // Lo que el dueño registra nace respondido por él mismo.
        let filas = sqlx::query!(
            r#"SELECT p.id, p.barbero_id, b.nombre AS "nombre?",
                      (p.desde - DATE '1970-01-01') AS "desde!",
                      (p.hasta - DATE '1970-01-01') AS "hasta!",
                      p.hora_desde, p.hora_hasta, p.motivo, p.estado, p.respuesta,
                      coalesce(p.respondido_por = p.solicitado_por, false) AS "del_dueno!",
                      to_char(p.solicitado_en AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"')
                        AS "solicitado!",
                      to_char(p.respondido_en AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"')
                        AS "respondido?",
                      to_char(p.anulado_en AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"')
                        AS "anulado?"
               FROM permiso p LEFT JOIN barbero b ON b.id = p.barbero_id
               WHERE p.barberia_id = $1
               ORDER BY p.desde, p.hora_desde, p.solicitado_en"#,
            m.barberia_id
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        filas
            .into_iter()
            .map(|f| {
                let estado = EstadoPermiso::desde_codigo(&f.estado)
                    .ok_or_else(|| ErrorRepositorio(format!("estado desconocido: {}", f.estado)))?;
                Ok(Permiso {
                    id: f.id,
                    barbero: f.barbero_id.zip(f.nombre),
                    periodo: Periodo {
                        desde: Fecha::desde_dias(f.desde),
                        hasta: Fecha::desde_dias(f.hasta),
                        horas: f
                            .hora_desde
                            .zip(f.hora_hasta)
                            .map(|(a, b)| (a as u16, b as u16)),
                    },
                    motivo: f.motivo,
                    estado,
                    respuesta: f.respuesta,
                    es_mio: f.barbero_id.is_some() && f.barbero_id == mia,
                    pedido_por_dueno: f.del_dueno,
                    solicitado_en: f.solicitado,
                    respondido_en: f.respondido,
                    anulado_en: f.anulado,
                })
            })
            .collect()
    }

    async fn ficha_propia(&self, m: &Miembro) -> Result<Option<Uuid>, ErrorRepositorio> {
        ficha_de(self, m).await
    }

    async fn crear_permiso(
        &self,
        m: &Miembro,
        d: &DatosPermiso,
        estado: EstadoPermiso,
    ) -> Result<Option<Uuid>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        if let Some(barbero) = d.barbero {
            let fila = sqlx::query!(
                "SELECT id FROM barbero WHERE barberia_id = $1 AND id = $2",
                m.barberia_id,
                barbero
            )
            .fetch_optional(&mut *tx)
            .await
            .map_err(fallo)?;
            if fila.is_none() {
                return Ok(None);
            }
        }
        let hora = |h: u16| corto(h.into());
        let fila = sqlx::query!(
            "INSERT INTO permiso (barberia_id, barbero_id, desde, hasta, hora_desde, hora_hasta,
                                  motivo, estado, solicitado_por, respondido_por, respondido_en)
             VALUES ($1, $2, DATE '1970-01-01' + $3::int, DATE '1970-01-01' + $4::int, $5, $6,
                     $7, $8::text, $9::uuid,
                     CASE WHEN $8::text = 'aprobado' THEN $9::uuid END,
                     CASE WHEN $8::text = 'aprobado' THEN now() END)
             RETURNING id",
            m.barberia_id,
            d.barbero,
            d.periodo.desde.dias(),
            d.periodo.hasta.dias(),
            d.periodo.horas.map(|h| hora(h.0)).transpose()?,
            d.periodo.horas.map(|h| hora(h.1)).transpose()?,
            d.motivo,
            estado.codigo(),
            m.usuario_id
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        cerrar(tx, m, "permiso_creado", fila.id).await?;
        Ok(Some(fila.id))
    }

    async fn responder_permiso(
        &self,
        m: &Miembro,
        id: Uuid,
        desde: EstadoPermiso,
        hacia: EstadoPermiso,
        respuesta: &str,
    ) -> Result<bool, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        // La condición sobre el estado hace que solo gane la primera respuesta.
        let cambio = if hacia == EstadoPermiso::Anulado {
            sqlx::query!(
                "UPDATE permiso SET estado = $4, anulado_por = $5, anulado_en = now()
                 WHERE barberia_id = $1 AND id = $2 AND estado = $3",
                m.barberia_id,
                id,
                desde.codigo(),
                hacia.codigo(),
                m.usuario_id
            )
            .execute(&mut *tx)
            .await
        } else {
            sqlx::query!(
                "UPDATE permiso SET estado = $4, respondido_por = $5, respondido_en = now(),
                        respuesta = $6
                 WHERE barberia_id = $1 AND id = $2 AND estado = $3",
                m.barberia_id,
                id,
                desde.codigo(),
                hacia.codigo(),
                m.usuario_id,
                respuesta
            )
            .execute(&mut *tx)
            .await
        };
        if cambio.map_err(fallo)?.rows_affected() == 0 {
            return Ok(false);
        }
        let accion = format!("permiso_{}", hacia.codigo());
        cerrar(tx, m, &accion, id).await?;
        Ok(true)
    }
}
