use application::{
    ErrorRepositorio, FidelidadDeCita, FidelidadDeCliente, Miembro, PremioDeCliente,
    RepositorioFidelidad, ResultadoPremio,
};
use async_trait::async_trait;
use domain::{Fecha, Programa};
use uuid::Uuid;

use super::catalogo::{abrir, cerrar};
use super::{RepositorioPostgres, fallo};

fn ilegible(dato: &str) -> ErrorRepositorio {
    ErrorRepositorio(format!("dato ilegible: {dato}"))
}

fn byte(valor: i16) -> Result<u8, ErrorRepositorio> {
    u8::try_from(valor).map_err(|_| ilegible("número"))
}

fn fecha(texto: &str) -> Result<Fecha, ErrorRepositorio> {
    Fecha::desde_iso(texto).ok_or_else(|| ilegible("fecha"))
}

fn resultado(codigo: &str) -> ResultadoPremio {
    match codigo {
        "hecho" => ResultadoPremio::Hecho,
        "no_existe" => ResultadoPremio::NoExiste,
        _ => ResultadoPremio::NoDisponible,
    }
}

#[async_trait]
impl RepositorioFidelidad for RepositorioPostgres {
    async fn programa(&self, m: &Miembro) -> Result<(Programa, Vec<Uuid>), ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let fila = sqlx::query!(
            "SELECT activo, cortes, descuento, reinicio_meses FROM programa_fidelidad
             WHERE barberia_id = $1",
            m.barberia_id
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        let servicios = sqlx::query_scalar!(
            "SELECT servicio_id FROM fidelidad_servicio WHERE barberia_id = $1
             ORDER BY servicio_id",
            m.barberia_id
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        let programa = match fila {
            Some(f) => Programa {
                activo: f.activo,
                cortes: byte(f.cortes)?,
                descuento: byte(f.descuento)?,
                reinicio_meses: f.reinicio_meses.map(byte).transpose()?,
            },
            None => Programa::default(),
        };
        Ok((programa, servicios))
    }

    async fn guardar_programa(
        &self,
        m: &Miembro,
        p: &Programa,
        servicios: &[Uuid],
    ) -> Result<bool, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let propios = sqlx::query_scalar!(
            r#"SELECT count(*) AS "total!" FROM servicio WHERE barberia_id = $1 AND id = ANY($2)"#,
            m.barberia_id,
            servicios
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        if usize::try_from(propios) != Ok(servicios.len()) {
            return Ok(false);
        }
        // La fecha de activación cambia solo al pasar de apagado a encendido.
        sqlx::query!(
            "INSERT INTO programa_fidelidad AS f
               (barberia_id, activo, cortes, descuento, reinicio_meses, activado_en)
             VALUES ($1, $2, $3, $4, $5, CASE WHEN $2 THEN now() END)
             ON CONFLICT (barberia_id) DO UPDATE SET
               activo = excluded.activo, cortes = excluded.cortes,
               descuento = excluded.descuento, reinicio_meses = excluded.reinicio_meses,
               activado_en = CASE WHEN excluded.activo AND NOT f.activo THEN now()
                                  ELSE f.activado_en END",
            m.barberia_id,
            p.activo,
            i16::from(p.cortes),
            i16::from(p.descuento),
            p.reinicio_meses.map(i16::from)
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        sqlx::query!(
            "DELETE FROM fidelidad_servicio WHERE barberia_id = $1",
            m.barberia_id
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        sqlx::query!(
            "INSERT INTO fidelidad_servicio (barberia_id, servicio_id)
             SELECT $1, unnest($2::uuid[])",
            m.barberia_id,
            servicios
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        cerrar(tx, m, "fidelidad_cambiada", m.barberia_id).await?;
        Ok(true)
    }

    async fn de_cita(
        &self,
        m: &Miembro,
        cita: Uuid,
    ) -> Result<Option<FidelidadDeCita>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let fila = sqlx::query!(
            r#"SELECT activo AS "activo!", sellos AS "sellos!", cortes AS "cortes!",
                      premio AS "premio?", aplicado AS "aplicado?", valor AS "valor?",
                      participa AS "participa!", ganado AS "ganado?"
               FROM fidelidad_de_cita($1)"#,
            cita
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        fila.map(|f| {
            Ok(FidelidadDeCita {
                activo: f.activo,
                sellos: u32::try_from(f.sellos).map_err(|_| ilegible("sellos"))?,
                cortes: byte(f.cortes)?,
                premio: f.premio.map(byte).transpose()?,
                aplicado: match (f.aplicado, f.valor) {
                    (Some(d), Some(v)) => Some((byte(d)?, v)),
                    _ => None,
                },
                participa: f.participa,
                ganado: f.ganado.map(byte).transpose()?,
            })
        })
        .transpose()
    }

    async fn aplicar_premio(
        &self,
        m: &Miembro,
        cita: Uuid,
    ) -> Result<ResultadoPremio, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let codigo = sqlx::query_scalar!(r#"SELECT aplicar_premio($1) AS "r!""#, cita)
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
        let r = resultado(&codigo);
        if r == ResultadoPremio::Hecho {
            cerrar(tx, m, "premio_aplicado", cita).await?;
        }
        Ok(r)
    }

    async fn quitar_premio(
        &self,
        m: &Miembro,
        cita: Uuid,
    ) -> Result<ResultadoPremio, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let codigo = sqlx::query_scalar!(r#"SELECT quitar_premio($1) AS "r!""#, cita)
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
        let r = resultado(&codigo);
        if r == ResultadoPremio::Hecho {
            cerrar(tx, m, "premio_quitado", cita).await?;
        }
        Ok(r)
    }

    async fn de_cliente(
        &self,
        m: &Miembro,
        cliente: Uuid,
    ) -> Result<Option<FidelidadDeCliente>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let fila = sqlx::query!(
            r#"SELECT activo AS "activo!", sellos AS "sellos!", cortes AS "cortes!"
               FROM fidelidad_de_cliente($1)"#,
            cliente
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        let Some(f) = fila else {
            return Ok(None);
        };
        let premios = sqlx::query!(
            r#"SELECT descuento AS "descuento!", to_char(ganado, 'YYYY-MM-DD') AS "ganado!",
                      to_char(usado, 'YYYY-MM-DD') AS "usado?"
               FROM premios_de($1)"#,
            cliente
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?
        .into_iter()
        .map(|p| {
            Ok(PremioDeCliente {
                descuento: byte(p.descuento)?,
                ganado: fecha(&p.ganado)?,
                usado: p.usado.as_deref().map(fecha).transpose()?,
            })
        })
        .collect::<Result<_, ErrorRepositorio>>()?;
        Ok(Some(FidelidadDeCliente {
            activo: f.activo,
            sellos: u32::try_from(f.sellos).map_err(|_| ilegible("sellos"))?,
            cortes: byte(f.cortes)?,
            premios,
        }))
    }
}
