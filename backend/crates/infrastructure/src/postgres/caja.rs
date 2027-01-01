use application::{AjustesCaja, Cobro, ErrorRepositorio, Miembro, Porcentaje, RepositorioCaja};
use async_trait::async_trait;
use domain::{BaseComision, Fecha, Medio};
use uuid::Uuid;

use super::catalogo::{abrir, cerrar};
use super::{RepositorioPostgres, fallo};

fn ilegible(dato: &str) -> ErrorRepositorio {
    ErrorRepositorio(format!("dato ilegible: {dato}"))
}

#[async_trait]
impl RepositorioCaja for RepositorioPostgres {
    async fn ajustes_de_caja(&self, m: &Miembro) -> Result<AjustesCaja, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let caja = sqlx::query!(
            "SELECT activa, base FROM caja WHERE barberia_id = $1",
            m.barberia_id
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        let filas = sqlx::query!(
            "SELECT barbero_id, servicio_id, porcentaje FROM caja_porcentaje
             WHERE barberia_id = $1 ORDER BY barbero_id, servicio_id NULLS FIRST",
            m.barberia_id
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        let (activa, base) = match caja {
            Some(c) => (
                c.activa,
                BaseComision::desde_codigo(&c.base).ok_or_else(|| ilegible("base"))?,
            ),
            None => (false, BaseComision::default()),
        };
        let porcentajes = filas
            .into_iter()
            .map(|f| {
                Ok(Porcentaje {
                    barbero: f.barbero_id,
                    servicio: f.servicio_id,
                    porcentaje: u8::try_from(f.porcentaje).map_err(|_| ilegible("porcentaje"))?,
                })
            })
            .collect::<Result<_, ErrorRepositorio>>()?;
        Ok(AjustesCaja {
            activa,
            base,
            porcentajes,
        })
    }

    async fn guardar_caja(
        &self,
        m: &Miembro,
        a: &AjustesCaja,
        recalcular: bool,
    ) -> Result<bool, ErrorRepositorio> {
        let barberos: Vec<Uuid> = a.porcentajes.iter().map(|p| p.barbero).collect();
        let servicios: Vec<Option<Uuid>> = a.porcentajes.iter().map(|p| p.servicio).collect();
        let valores: Vec<i16> = a.porcentajes.iter().map(|p| p.porcentaje.into()).collect();
        let mut tx = abrir(self, m).await?;
        let propios = sqlx::query!(
            r#"SELECT bool_and(
                   EXISTS (SELECT 1 FROM barbero b WHERE b.barberia_id = $1 AND b.id = p.barbero)
                   AND (p.servicio IS NULL OR EXISTS (
                     SELECT 1 FROM servicio s WHERE s.barberia_id = $1 AND s.id = p.servicio))
                 ) AS "todos"
               FROM unnest($2::uuid[], $3::uuid[]) AS p(barbero, servicio)"#,
            m.barberia_id,
            &barberos,
            &servicios as &[Option<Uuid>]
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        // Sin filas no hay nada que revisar.
        if propios.todos == Some(false) {
            return Ok(false);
        }
        sqlx::query!(
            "INSERT INTO caja (barberia_id, activa, base) VALUES ($1, $2, $3)
             ON CONFLICT (barberia_id) DO UPDATE SET activa = excluded.activa,
               base = excluded.base",
            m.barberia_id,
            a.activa,
            a.base.codigo()
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        sqlx::query!(
            "DELETE FROM caja_porcentaje WHERE barberia_id = $1",
            m.barberia_id
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        sqlx::query!(
            "INSERT INTO caja_porcentaje (barberia_id, barbero_id, servicio_id, porcentaje)
             SELECT $1, * FROM unnest($2::uuid[], $3::uuid[], $4::int2[])",
            m.barberia_id,
            &barberos,
            &servicios as &[Option<Uuid>],
            &valores
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        if recalcular {
            sqlx::query!("SELECT recalcular_comisiones()::text AS hecho")
                .fetch_one(&mut *tx)
                .await
                .map_err(fallo)?;
        }
        cerrar(tx, m, "caja_ajustes", m.barberia_id).await?;
        Ok(true)
    }

    async fn cobros(&self, m: &Miembro, dia: Fecha) -> Result<Vec<Cobro>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let filas = sqlx::query!(
            r#"SELECT c.id, to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'HH24:MI')
                        AS "hora!",
                      c.nombre, c.apellido, servicios_de_cita(c.id) AS "servicio!",
                      b.id AS barbero, b.nombre AS barbero_nombre, c.precio, c.medio_pago,
                      (SELECT coalesce(sum(s.comision), 0)::int8 FROM cita_servicio s
                       WHERE s.cita_id = c.id) AS "comision!"
               FROM cita c
               JOIN barberia n ON n.id = c.barberia_id
               JOIN barbero b ON b.id = c.barbero_id
               WHERE c.barberia_id = $1 AND c.en_caja
                 AND (lower(c.periodo) AT TIME ZONE n.zona_horaria)::date = $2::text::date
               ORDER BY lower(c.periodo), c.id"#,
            m.barberia_id,
            dia.to_string()
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        filas
            .into_iter()
            .map(|f| {
                Ok(Cobro {
                    cita: f.id,
                    hora: f.hora,
                    nombre: f.nombre,
                    apellido: f.apellido,
                    servicio: f.servicio,
                    barbero: f.barbero,
                    barbero_nombre: f.barbero_nombre,
                    precio: f.precio,
                    medio: f
                        .medio_pago
                        .as_deref()
                        .map(|c| Medio::desde_codigo(c).ok_or_else(|| ilegible("medio")))
                        .transpose()?,
                    comision: f.comision,
                })
            })
            .collect()
    }
}
