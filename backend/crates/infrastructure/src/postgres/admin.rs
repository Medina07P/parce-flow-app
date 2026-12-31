use application::{
    Alta, Cambios, DatosBarberia, Dueno, EnEmbudo, ErrorRepositorio, Expediente, NuevaBarberia,
    Pago, PagoNuevo, RepositorioAdmin, Retiro,
};
use async_trait::async_trait;
use domain::{Fecha, Hechos, MedioPago};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::{RepositorioPostgres, fallo, fijar};

pub(super) type Tx = Transaction<'static, Postgres>;

/// El permiso ya lo comprobó el caso de uso; esto se lo dice a RLS.
async fn abrir(repositorio: &RepositorioPostgres) -> Result<Tx, ErrorRepositorio> {
    let mut tx = repositorio.0.begin().await.map_err(fallo)?;
    fijar(&mut tx, "app.superadmin", "si").await?;
    Ok(tx)
}

pub(super) async fn auditar(
    tx: &mut Tx,
    barberia: Uuid,
    actor: Uuid,
    accion: &str,
    detalle: String,
) -> Result<(), ErrorRepositorio> {
    sqlx::query!(
        "INSERT INTO auditoria (barberia_id, usuario_id, accion, detalle)
         VALUES ($1, $2, $3, $4::text::jsonb)",
        barberia,
        actor,
        accion,
        detalle
    )
    .execute(&mut **tx)
    .await
    .map_err(fallo)?;
    Ok(())
}

/// Ordena los cambios sobre una barbería. `false` si no existe.
async fn bloquear(tx: &mut Tx, barberia: Uuid) -> Result<bool, ErrorRepositorio> {
    let fila = sqlx::query!("SELECT id FROM barberia WHERE id = $1 FOR UPDATE", barberia)
        .fetch_optional(&mut **tx)
        .await
        .map_err(fallo)?;
    Ok(fila.is_some())
}

#[async_trait]
impl RepositorioAdmin for RepositorioPostgres {
    async fn listar(&self) -> Result<Vec<DatosBarberia>, ErrorRepositorio> {
        let mut tx = abrir(self).await?;
        let filas = sqlx::query!(
            r#"SELECT id, slug, nombre, zona_horaria, moneda,
                      (paga_hasta - DATE '1970-01-01') AS "paga_hasta!",
                      (suspendida_en IS NOT NULL) AS "suspendida!", en_prueba
               FROM barberia ORDER BY nombre"#
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(filas
            .into_iter()
            .map(|f| DatosBarberia {
                id: f.id,
                slug: f.slug,
                nombre: f.nombre,
                zona_horaria: f.zona_horaria,
                moneda: f.moneda,
                paga_hasta: Fecha::desde_dias(f.paga_hasta),
                suspendida: f.suspendida,
                en_prueba: f.en_prueba,
            })
            .collect())
    }

    async fn embudo(&self) -> Result<Vec<EnEmbudo>, ErrorRepositorio> {
        let mut tx = abrir(self).await?;
        let filas = sqlx::query!(
            r#"SELECT barberia_id AS "barberia!", lista AS "lista!",
                      con_reserva AS "con_reserva!", con_pago AS "con_pago!",
                      pidio AS "pidio!", celular AS "celular?"
               FROM embudo()"#
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(filas
            .into_iter()
            .map(|f| EnEmbudo {
                barberia: f.barberia,
                hechos: Hechos {
                    lista: f.lista,
                    con_reserva: f.con_reserva,
                    con_pago: f.con_pago,
                    pidio: f.pidio,
                },
                celular: f.celular,
            })
            .collect())
    }

    async fn ver(&self, id: Uuid) -> Result<Option<Expediente>, ErrorRepositorio> {
        let mut tx = abrir(self).await?;
        let Some(f) = sqlx::query!(
            r#"SELECT id, slug, nombre, zona_horaria, moneda,
                      (paga_hasta - DATE '1970-01-01') AS "paga_hasta!",
                      (suspendida_en IS NOT NULL) AS "suspendida!", en_prueba
               FROM barberia WHERE id = $1"#,
            id
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?
        else {
            return Ok(None);
        };
        let duenos = sqlx::query!(
            r#"SELECT id, correo, (usuario_id IS NOT NULL) AS "activo!"
               FROM membresia WHERE barberia_id = $1 AND rol = 'dueno'
               ORDER BY creada_en, correo"#,
            id
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?
        .into_iter()
        .map(|d| Dueno {
            id: d.id,
            correo: d.correo,
            activo: d.activo,
        })
        .collect();
        let pagos = sqlx::query!(
            r#"SELECT (fecha - DATE '1970-01-01') AS "fecha!", valor, moneda, medio,
                      (paga_hasta - DATE '1970-01-01') AS "paga_hasta!"
               FROM pago WHERE barberia_id = $1
               ORDER BY fecha DESC, creado_en DESC"#,
            id
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?
        .into_iter()
        .map(|p| {
            Ok(Pago {
                fecha: Fecha::desde_dias(p.fecha),
                valor: p.valor,
                moneda: p.moneda,
                medio: MedioPago::desde_codigo(&p.medio)
                    .ok_or_else(|| ErrorRepositorio(format!("medio desconocido: {}", p.medio)))?,
                paga_hasta: Fecha::desde_dias(p.paga_hasta),
            })
        })
        .collect::<Result<_, ErrorRepositorio>>()?;
        Ok(Some(Expediente {
            barberia: DatosBarberia {
                id: f.id,
                slug: f.slug,
                nombre: f.nombre,
                zona_horaria: f.zona_horaria,
                moneda: f.moneda,
                paga_hasta: Fecha::desde_dias(f.paga_hasta),
                suspendida: f.suspendida,
                en_prueba: f.en_prueba,
            },
            duenos,
            pagos,
        }))
    }

    async fn crear(&self, actor: Uuid, n: &NuevaBarberia) -> Result<Alta, ErrorRepositorio> {
        let mut tx = abrir(self).await?;
        let Some(fila) = sqlx::query!(
            "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta, en_prueba)
             VALUES ($1, $2, $3, $4, DATE '1970-01-01' + $5::int, true)
             ON CONFLICT (slug) DO NOTHING
             RETURNING id",
            n.slug.as_str(),
            n.nombre,
            n.zona_horaria,
            n.moneda,
            n.paga_hasta.dias()
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?
        else {
            return Ok(Alta::EnlaceOcupado);
        };
        sqlx::query!(
            "INSERT INTO sede (barberia_id, nombre) VALUES ($1, 'Principal')",
            fila.id
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        sqlx::query!(
            "INSERT INTO membresia (barberia_id, correo, rol) VALUES ($1, $2, 'dueno')",
            fila.id,
            n.correo_dueno
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        let detalle = format!(r#"{{"paga_hasta":"{}"}}"#, n.paga_hasta);
        auditar(&mut tx, fila.id, actor, "barberia_creada", detalle).await?;
        tx.commit().await.map_err(fallo)?;
        Ok(Alta::Creada(fila.id))
    }

    async fn cambiar(
        &self,
        actor: Uuid,
        id: Uuid,
        cambios: &Cambios,
    ) -> Result<bool, ErrorRepositorio> {
        let mut tx = abrir(self).await?;
        if !bloquear(&mut tx, id).await? {
            return Ok(false);
        }
        if let Some(suspendida) = cambios.suspendida {
            sqlx::query!(
                "UPDATE barberia
                 SET suspendida_en = CASE WHEN $2 THEN coalesce(suspendida_en, now()) END
                 WHERE id = $1",
                id,
                suspendida
            )
            .execute(&mut *tx)
            .await
            .map_err(fallo)?;
            let accion = if suspendida {
                "barberia_suspendida"
            } else {
                "barberia_reactivada"
            };
            auditar(&mut tx, id, actor, accion, "{}".into()).await?;
        }
        if let Some(fecha) = cambios.paga_hasta {
            sqlx::query!(
                "UPDATE barberia SET paga_hasta = DATE '1970-01-01' + $2::int WHERE id = $1",
                id,
                fecha.dias()
            )
            .execute(&mut *tx)
            .await
            .map_err(fallo)?;
            let detalle = format!(r#"{{"paga_hasta":"{fecha}"}}"#);
            auditar(&mut tx, id, actor, "fecha_cambiada", detalle).await?;
        }
        tx.commit().await.map_err(fallo)?;
        Ok(true)
    }

    async fn agregar_dueno(
        &self,
        actor: Uuid,
        id: Uuid,
        correo: &str,
    ) -> Result<bool, ErrorRepositorio> {
        let mut tx = abrir(self).await?;
        if !bloquear(&mut tx, id).await? {
            return Ok(false);
        }
        let nueva = sqlx::query!(
            "INSERT INTO membresia (barberia_id, correo, rol) VALUES ($1, $2, 'dueno')
             ON CONFLICT (barberia_id, correo) DO NOTHING
             RETURNING id",
            id,
            correo
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        if let Some(membresia) = nueva {
            let detalle = format!(r#"{{"membresia":"{}"}}"#, membresia.id);
            auditar(&mut tx, id, actor, "dueno_agregado", detalle).await?;
        }
        tx.commit().await.map_err(fallo)?;
        Ok(true)
    }

    async fn quitar_dueno(
        &self,
        actor: Uuid,
        id: Uuid,
        membresia: Uuid,
    ) -> Result<Retiro, ErrorRepositorio> {
        let mut tx = abrir(self).await?;
        if !bloquear(&mut tx, id).await? {
            return Ok(Retiro::NoExiste);
        }
        let duenos = sqlx::query!(
            "SELECT id FROM membresia WHERE barberia_id = $1 AND rol = 'dueno'",
            id
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        if !duenos.iter().any(|d| d.id == membresia) {
            return Ok(Retiro::NoExiste);
        }
        if duenos.len() == 1 {
            return Ok(Retiro::UltimoDueno);
        }
        sqlx::query!("DELETE FROM membresia WHERE id = $1", membresia)
            .execute(&mut *tx)
            .await
            .map_err(fallo)?;
        let detalle = format!(r#"{{"membresia":"{membresia}"}}"#);
        auditar(&mut tx, id, actor, "dueno_quitado", detalle).await?;
        tx.commit().await.map_err(fallo)?;
        Ok(Retiro::Quitado)
    }

    async fn registrar_pago(
        &self,
        actor: Uuid,
        id: Uuid,
        p: &PagoNuevo,
    ) -> Result<bool, ErrorRepositorio> {
        let mut tx = abrir(self).await?;
        if !bloquear(&mut tx, id).await? {
            return Ok(false);
        }
        let nuevo = sqlx::query!(
            "INSERT INTO pago
               (barberia_id, clave, fecha, valor, moneda, medio, paga_hasta, registrado_por)
             SELECT id, $2, DATE '1970-01-01' + $3::int, $4, moneda, $5,
                    DATE '1970-01-01' + $6::int, $7
             FROM barberia WHERE id = $1
             ON CONFLICT (barberia_id, clave) DO NOTHING
             RETURNING id",
            id,
            p.clave,
            p.fecha.dias(),
            p.valor,
            p.medio.codigo(),
            p.paga_hasta.dias(),
            actor
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        if let Some(pago) = nuevo {
            // El primer pago termina la prueba y atiende la solicitud.
            sqlx::query!(
                "UPDATE barberia
                 SET paga_hasta = DATE '1970-01-01' + $2::int, en_prueba = false,
                     pidio_premium_en = NULL
                 WHERE id = $1",
                id,
                p.paga_hasta.dias()
            )
            .execute(&mut *tx)
            .await
            .map_err(fallo)?;
            let detalle = format!(
                r#"{{"pago":"{}","paga_hasta":"{}"}}"#,
                pago.id, p.paga_hasta
            );
            auditar(&mut tx, id, actor, "pago_registrado", detalle).await?;
        }
        tx.commit().await.map_err(fallo)?;
        Ok(true)
    }
}
