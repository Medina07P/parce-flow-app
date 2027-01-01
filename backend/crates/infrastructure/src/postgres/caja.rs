use application::{
    AjustesCaja, Cobro, ErrorRepositorio, FiltroMovimientos, Miembro, Movimiento, NuevaSalida,
    NuevoPago, Pendiente, Porcentaje, RepositorioCaja, ResultadoCaja, TipoMovimiento, TipoSalida,
};
use async_trait::async_trait;
use domain::{BaseComision, Fecha, Medio};
use uuid::Uuid;

use super::catalogo::{abrir, cerrar};
use super::{RepositorioPostgres, fallo};

fn ilegible(dato: &str) -> ErrorRepositorio {
    ErrorRepositorio(format!("dato ilegible: {dato}"))
}

fn resultado(codigo: &str) -> ResultadoCaja {
    match codigo {
        "hecho" | "repetido" => ResultadoCaja::Hecho,
        "cambio" => ResultadoCaja::Cambio,
        _ => ResultadoCaja::NoExiste,
    }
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

    async fn movimientos(
        &self,
        m: &Miembro,
        filtro: FiltroMovimientos,
    ) -> Result<Vec<Movimiento>, ErrorRepositorio> {
        let (dia, barbero, tipo, solo_borrables, tope) = match filtro {
            FiltroMovimientos::Dia(f) => (Some(f.to_string()), None, None, false, 500_i64),
            FiltroMovimientos::ValesPendientes(b) => (None, Some(b), Some("vale"), true, 500),
            FiltroMovimientos::UltimosPagos(b) => (None, Some(b), Some("pago"), false, 5),
        };
        let mut tx = abrir(self, m).await?;
        let filas = sqlx::query!(
            r#"SELECT x.id AS "id!", x.tipo AS "tipo!", b.nombre AS "barbero?",
                      x.valor AS "valor!", x.medio AS "medio!", x.nota AS "nota?",
                      to_char(x.creado_en AT TIME ZONE n.zona_horaria, 'YYYY-MM-DD') AS "fecha!",
                      to_char(x.creado_en AT TIME ZONE n.zona_horaria, 'HH24:MI') AS "hora!",
                      x.borrable AS "borrable!"
               FROM (
                 SELECT id, tipo, barbero_id, valor, medio, nota, creado_en,
                        pago_id IS NULL AS borrable
                 FROM caja_salida WHERE barberia_id = $1
                 UNION ALL
                 SELECT p.id, 'pago', p.barbero_id, p.valor, p.medio, NULL, p.creado_en,
                        NOT EXISTS (SELECT 1 FROM caja_pago q
                                    WHERE q.barbero_id = p.barbero_id AND q.creado_en > p.creado_en)
                 FROM caja_pago p WHERE p.barberia_id = $1
               ) x
               JOIN barberia n ON n.id = $1
               LEFT JOIN barbero b ON b.id = x.barbero_id
               WHERE ($2::text IS NULL
                      OR (x.creado_en AT TIME ZONE n.zona_horaria)::date = $2::text::date)
                 AND ($3::uuid IS NULL OR x.barbero_id = $3)
                 AND ($4::text IS NULL OR x.tipo = $4)
                 AND (NOT $5 OR x.borrable)
               ORDER BY x.creado_en DESC
               LIMIT $6"#,
            m.barberia_id,
            dia,
            barbero,
            tipo,
            solo_borrables,
            tope
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        filas
            .into_iter()
            .map(|f| {
                Ok(Movimiento {
                    id: f.id,
                    tipo: match f.tipo.as_str() {
                        "vale" => TipoMovimiento::Vale,
                        "gasto" => TipoMovimiento::Gasto,
                        "pago" => TipoMovimiento::Pago,
                        _ => return Err(ilegible("tipo")),
                    },
                    barbero: f.barbero,
                    valor: f.valor,
                    medio: Medio::desde_codigo(&f.medio).ok_or_else(|| ilegible("medio"))?,
                    nota: f.nota,
                    fecha: f.fecha,
                    hora: f.hora,
                    borrable: f.borrable,
                })
            })
            .collect()
    }

    async fn pendientes(
        &self,
        m: &Miembro,
        barbero: Option<Uuid>,
    ) -> Result<Vec<Pendiente>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let filas = sqlx::query!(
            r#"SELECT b.id, b.nombre,
                      (SELECT coalesce(sum(s.comision), 0)::int8
                       FROM cita c JOIN cita_servicio s ON s.cita_id = c.id
                       WHERE c.barbero_id = b.id AND c.en_caja AND c.pago_id IS NULL)
                        AS "comision!",
                      (SELECT coalesce(sum(v.valor), 0)::int8 FROM caja_salida v
                       WHERE v.barbero_id = b.id AND v.pago_id IS NULL) AS "vales!"
               FROM barbero b
               WHERE b.barberia_id = $1 AND ($2::uuid IS NULL OR b.id = $2)
               ORDER BY b.nombre"#,
            m.barberia_id,
            barbero
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(filas
            .into_iter()
            .map(|f| Pendiente {
                barbero: f.id,
                nombre: f.nombre,
                comision: f.comision,
                vales: f.vales,
            })
            .collect())
    }

    async fn anotar_salida(&self, m: &Miembro, s: &NuevaSalida) -> Result<bool, ErrorRepositorio> {
        let tipo = match s.tipo {
            TipoSalida::Vale => "vale",
            TipoSalida::Gasto => "gasto",
        };
        let mut tx = abrir(self, m).await?;
        let alta = sqlx::query!(
            "INSERT INTO caja_salida (barberia_id, tipo, barbero_id, valor, medio, nota, clave)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             ON CONFLICT (barberia_id, clave) DO NOTHING",
            m.barberia_id,
            tipo,
            s.barbero,
            s.valor,
            s.medio.codigo(),
            s.nota,
            s.clave
        )
        .execute(&mut *tx)
        .await;
        match alta {
            Ok(hecho) if hecho.rows_affected() == 0 => Ok(true),
            Ok(_) => {
                cerrar(tx, m, "caja_salida", s.clave).await?;
                Ok(true)
            }
            Err(e)
                if e.as_database_error()
                    .is_some_and(|d| d.is_foreign_key_violation()) =>
            {
                Ok(false)
            }
            Err(e) => Err(fallo(e)),
        }
    }

    async fn borrar_salida(
        &self,
        m: &Miembro,
        id: Uuid,
    ) -> Result<ResultadoCaja, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let borrada = sqlx::query!(
            "DELETE FROM caja_salida
             WHERE barberia_id = $1 AND id = $2 AND pago_id IS NULL",
            m.barberia_id,
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        if borrada.rows_affected() > 0 {
            cerrar(tx, m, "caja_salida_borrada", id).await?;
            return Ok(ResultadoCaja::Hecho);
        }
        let descontada = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM caja_salida WHERE barberia_id = $1 AND id = $2)
                 AS "hay!""#,
            m.barberia_id,
            id
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        // Si ya no está, borrarla otra vez da lo mismo.
        Ok(if descontada {
            ResultadoCaja::Cambio
        } else {
            ResultadoCaja::Hecho
        })
    }

    async fn pagar(&self, m: &Miembro, p: &NuevoPago) -> Result<ResultadoCaja, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let codigo = sqlx::query_scalar!(
            r#"SELECT pagar_barbero($1, $2, $3, $4, $5) AS "r!""#,
            p.barbero,
            p.comision,
            p.vales,
            p.medio.codigo(),
            p.clave
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        if codigo == "hecho" {
            cerrar(tx, m, "caja_pago", p.clave).await?;
        }
        Ok(resultado(&codigo))
    }

    async fn anular_pago(&self, m: &Miembro, id: Uuid) -> Result<ResultadoCaja, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let codigo = sqlx::query_scalar!(r#"SELECT anular_pago($1) AS "r!""#, id)
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
        match codigo.as_str() {
            "hecho" => {
                cerrar(tx, m, "caja_pago_anulado", id).await?;
                Ok(ResultadoCaja::Hecho)
            }
            // Anulado ya: repetirlo da lo mismo.
            "no_existe" => Ok(ResultadoCaja::Hecho),
            otro => Ok(resultado(otro)),
        }
    }

    async fn mi_ficha(&self, m: &Miembro) -> Result<Option<Uuid>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        sqlx::query_scalar!(
            "SELECT b.id FROM barbero b JOIN membresia x ON x.id = b.membresia_id
             WHERE b.barberia_id = $1 AND x.usuario_id = $2",
            m.barberia_id,
            m.usuario_id
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)
    }
}
