use application::{
    Configuracion, CumpleDeCita, Cumpleanero, ErrorRepositorio, FidelidadDeCita,
    FidelidadDeCliente, Miembro, PremioDeCliente, RepositorioFidelidad, ResultadoPremio,
};
use async_trait::async_trait;
use domain::{Cortesia, Fecha, Programa};
use uuid::Uuid;

use super::agenda::es_pagada;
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

pub(super) fn cortesia(
    descuento: Option<i16>,
    texto: Option<String>,
) -> Result<Option<Cortesia>, ErrorRepositorio> {
    Ok(match (descuento, texto) {
        (Some(d), _) => Some(Cortesia::Descuento(byte(d)?)),
        (None, texto) => texto.map(Cortesia::Texto),
    })
}

fn resultado(codigo: &str) -> ResultadoPremio {
    match codigo {
        "hecho" => ResultadoPremio::Hecho,
        "no_existe" => ResultadoPremio::NoExiste,
        _ => ResultadoPremio::NoDisponible,
    }
}

fn o_pagada(r: Result<String, sqlx::Error>) -> Result<ResultadoPremio, ErrorRepositorio> {
    match r {
        Ok(codigo) => Ok(resultado(&codigo)),
        Err(e) if es_pagada(&e) => Ok(ResultadoPremio::Pagada),
        Err(e) => Err(fallo(e)),
    }
}

#[async_trait]
impl RepositorioFidelidad for RepositorioPostgres {
    async fn programa(&self, m: &Miembro) -> Result<Configuracion, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let fila = sqlx::query!(
            "SELECT activo, cortes, descuento, reinicio_meses, cumple_activo, cumple_descuento,
                    cumple_texto
             FROM programa_fidelidad WHERE barberia_id = $1",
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
        let (programa, cortesia) = match fila {
            Some(f) => (
                Programa {
                    activo: f.activo,
                    cortes: byte(f.cortes)?,
                    descuento: byte(f.descuento)?,
                    reinicio_meses: f.reinicio_meses.map(byte).transpose()?,
                },
                if f.cumple_activo {
                    cortesia(f.cumple_descuento, f.cumple_texto)?
                } else {
                    None
                },
            ),
            None => (Programa::default(), None),
        };
        Ok(Configuracion {
            programa,
            cortesia,
            servicios,
        })
    }

    async fn guardar_programa(
        &self,
        m: &Miembro,
        c: &Configuracion,
    ) -> Result<bool, ErrorRepositorio> {
        let (p, servicios) = (&c.programa, c.servicios.as_slice());
        let (descuento, texto) = match &c.cortesia {
            Some(Cortesia::Descuento(d)) => (Some(i16::from(*d)), None),
            Some(Cortesia::Texto(t)) => (None, Some(t.as_str())),
            None => (None, None),
        };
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
               (barberia_id, activo, cortes, descuento, reinicio_meses, activado_en,
                cumple_activo, cumple_descuento, cumple_texto)
             VALUES ($1, $2, $3, $4, $5, CASE WHEN $2 THEN now() END, $6, $7, $8)
             ON CONFLICT (barberia_id) DO UPDATE SET
               activo = excluded.activo, cortes = excluded.cortes,
               descuento = excluded.descuento, reinicio_meses = excluded.reinicio_meses,
               cumple_activo = excluded.cumple_activo,
               cumple_descuento = excluded.cumple_descuento,
               cumple_texto = excluded.cumple_texto,
               activado_en = CASE WHEN excluded.activo AND NOT f.activo THEN now()
                                  ELSE f.activado_en END",
            m.barberia_id,
            p.activo,
            i16::from(p.cortes),
            i16::from(p.descuento),
            p.reinicio_meses.map(i16::from),
            c.cortesia.is_some(),
            descuento,
            texto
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
                      participa AS "participa!", ganado AS "ganado?",
                      cumple_descuento AS "cumple_descuento?", cumple_texto AS "cumple_texto?",
                      cumple_aplicado AS "cumple_aplicado?", cumple_valor AS "cumple_valor?"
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
                cumple: match f.cumple_aplicado {
                    Some(aplicado) => Some(CumpleDeCita {
                        descuento: f.cumple_descuento.map(byte).transpose()?,
                        texto: f.cumple_texto,
                        aplicado,
                        valor: f.cumple_valor,
                    }),
                    None => None,
                },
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
        let r = o_pagada(
            sqlx::query_scalar!(r#"SELECT aplicar_premio($1) AS "r!""#, cita)
                .fetch_one(&mut *tx)
                .await,
        )?;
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
        let r = o_pagada(
            sqlx::query_scalar!(r#"SELECT quitar_premio($1) AS "r!""#, cita)
                .fetch_one(&mut *tx)
                .await,
        )?;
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
            r#"SELECT descuento AS "descuento?", texto AS "texto?", cumple AS "cumple!",
                      to_char(ganado, 'YYYY-MM-DD') AS "ganado!",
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
                descuento: p.descuento.map(byte).transpose()?,
                texto: p.texto,
                cumple: p.cumple,
                ganado: fecha(&p.ganado)?,
                usado: p.usado.as_deref().map(fecha).transpose()?,
            })
        })
        .collect::<Result<_, ErrorRepositorio>>()?;
        let ficha = sqlx::query!(
            r#"SELECT cl.cumple_dia, cl.cumple_mes,
                      coalesce(f.cumple_activo, false) AS "pide!"
               FROM cliente cl
               LEFT JOIN programa_fidelidad f ON f.barberia_id = cl.barberia_id
               WHERE cl.id = $1 AND cl.barberia_id = $2"#,
            cliente,
            m.barberia_id
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(Some(FidelidadDeCliente {
            cumple: match (ficha.cumple_dia, ficha.cumple_mes) {
                (Some(dia), Some(mes)) => Some((byte(dia)?, byte(mes)?)),
                _ => None,
            },
            pide_cumple: ficha.pide,
            activo: f.activo,
            sellos: u32::try_from(f.sellos).map_err(|_| ilegible("sellos"))?,
            cortes: byte(f.cortes)?,
            premios,
        }))
    }

    async fn aplicar_cortesia(
        &self,
        m: &Miembro,
        cita: Uuid,
    ) -> Result<ResultadoPremio, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let r = o_pagada(
            sqlx::query_scalar!(r#"SELECT aplicar_cortesia($1) AS "r!""#, cita)
                .fetch_one(&mut *tx)
                .await,
        )?;
        if r == ResultadoPremio::Hecho {
            cerrar(tx, m, "cortesia_aplicada", cita).await?;
        }
        Ok(r)
    }

    async fn quitar_cortesia(
        &self,
        m: &Miembro,
        cita: Uuid,
    ) -> Result<ResultadoPremio, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let r = o_pagada(
            sqlx::query_scalar!(r#"SELECT quitar_cortesia($1) AS "r!""#, cita)
                .fetch_one(&mut *tx)
                .await,
        )?;
        if r == ResultadoPremio::Hecho {
            cerrar(tx, m, "cortesia_quitada", cita).await?;
        }
        Ok(r)
    }

    async fn guardar_cumple(
        &self,
        m: &Miembro,
        cliente: Uuid,
        cumple: Option<(u8, u8)>,
    ) -> Result<bool, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let codigo = sqlx::query_scalar!(
            r#"SELECT guardar_cumple($1, $2, $3) AS "r!""#,
            cliente,
            cumple.map(|(dia, _)| i16::from(dia)),
            cumple.map(|(_, mes)| i16::from(mes))
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        if codigo != "hecho" {
            return Ok(false);
        }
        cerrar(tx, m, "cumple_cliente", cliente).await?;
        Ok(true)
    }

    async fn cumpleanos(&self, m: &Miembro) -> Result<Vec<Cumpleanero>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        sqlx::query!(
            r#"SELECT id AS "id!", nombre AS "nombre!", apellido AS "apellido!",
                      celular AS "celular!", to_char(hasta, 'YYYY-MM-DD') AS "hasta!",
                      descuento AS "descuento?", texto AS "texto?", entregada AS "entregada!"
               FROM cumpleanos_de_semana()"#
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?
        .into_iter()
        .map(|f| {
            Ok(Cumpleanero {
                id: f.id,
                nombre: f.nombre,
                apellido: f.apellido,
                celular: f.celular,
                hasta: fecha(&f.hasta)?,
                descuento: f.descuento.map(byte).transpose()?,
                texto: f.texto,
                entregada: f.entregada,
            })
        })
        .collect()
    }
}
