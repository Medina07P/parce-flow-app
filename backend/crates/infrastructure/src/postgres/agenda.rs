use application::{
    AltaPanel, CitaAgenda, ClienteSugerido, Columna, EnEspera, ErrorRepositorio, LineaServicio,
    Miembro, Movida, NuevaCitaPanel, OrdenCambio, RepositorioAgenda, Resultado, ServicioDeCita,
};
use async_trait::async_trait;
use domain::{
    EstadoCita, EstadoPermiso, Fecha, Jornada, Medio, Periodo, PermisosBarbero, QuienCancela, Rol,
    turnos,
};
use uuid::Uuid;

use super::admin::Tx;
use super::catalogo::{abrir, cerrar, corto};
use super::{RepositorioPostgres, fallo};

fn ilegible(dato: &str) -> ErrorRepositorio {
    ErrorRepositorio(format!("dato ilegible: {dato}"))
}

fn minuto(valor: impl TryInto<u16>) -> Result<u16, ErrorRepositorio> {
    valor.try_into().map_err(|_| ilegible("minuto"))
}

fn fecha(texto: &str) -> Result<Fecha, ErrorRepositorio> {
    Fecha::desde_iso(texto).ok_or_else(|| ilegible("fecha"))
}

/// Qué citas leer; lo que quede en `None` no filtra.
#[derive(Default)]
struct Filtro {
    dia: Option<Fecha>,
    cita: Option<Uuid>,
    /// Reservadas desde este día.
    pendientes_desde: Option<Fecha>,
    /// Los dos días incluidos.
    entre: Option<(Fecha, Fecha)>,
}

/// Las filas de `cita_servicio`, en el orden en que se eligieron.
pub(super) async fn guardar_servicios(
    tx: &mut Tx,
    barberia: Uuid,
    cita: Uuid,
    servicios: &[LineaServicio],
) -> Result<(), ErrorRepositorio> {
    let ids: Vec<Uuid> = servicios.iter().map(|l| l.servicio).collect();
    let precios: Vec<i64> = servicios.iter().map(|l| l.precio).collect();
    let minutos = servicios
        .iter()
        .map(|l| corto(l.duracion_min.into()))
        .collect::<Result<Vec<i16>, _>>()?;
    sqlx::query!(
        "INSERT INTO cita_servicio (barberia_id, cita_id, servicio_id, orden, precio, duracion_min)
         SELECT $1, $2, s.id, (s.orden - 1)::smallint, s.precio, s.duracion
         FROM unnest($3::uuid[], $4::int8[], $5::int2[])
           WITH ORDINALITY AS s(id, precio, duracion, orden)",
        barberia,
        cita,
        &ids,
        &precios,
        &minutos
    )
    .execute(&mut **tx)
    .await
    .map_err(fallo)?;
    Ok(())
}

async fn leer_citas(
    tx: &mut Tx,
    m: &Miembro,
    filtro: Filtro,
) -> Result<Vec<CitaAgenda>, ErrorRepositorio> {
    let filas = sqlx::query!(
        r#"SELECT c.id, c.barbero_id, c.servicio_id,
                  to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'YYYY-MM-DD') AS "fecha!",
                  (extract(hour FROM lower(c.periodo) AT TIME ZONE n.zona_horaria) * 60
                   + extract(minute FROM lower(c.periodo) AT TIME ZONE n.zona_horaria))::int
                    AS "minuto!",
                  c.duracion_min,
                  (extract(epoch FROM upper(c.periodo) - lower(c.periodo)) / 60)::int AS "ocupa!",
                  c.nombre, c.apellido, servicios_de_cita(c.id) AS "servicio!",
                  c.precio, c.nota, s.nombre AS primero,
                  ARRAY(SELECT v.servicio_id FROM cita_servicio v
                        WHERE v.cita_id = c.id ORDER BY v.orden) AS "ids!",
                  ARRAY(SELECT w.nombre FROM cita_servicio v
                        JOIN servicio w ON w.id = v.servicio_id
                        WHERE v.cita_id = c.id ORDER BY v.orden) AS "nombres!",
                  ARRAY(SELECT v.duracion_min FROM cita_servicio v
                        WHERE v.cita_id = c.id ORDER BY v.orden) AS "minutos!",
                  ARRAY(SELECT v.precio FROM cita_servicio v
                        WHERE v.cita_id = c.id ORDER BY v.orden) AS "precios!",
                  c.estado, c.cancelada_por, cl.celular AS "celular?",
                  (c.asistencia_en IS NOT NULL) AS "asiste!",
                  k.estrellas AS "estrellas?",
                  faltas_de(c.cliente_id) AS "inasistencias!", c.en_caja, c.medio_pago
           FROM cita c
           JOIN barberia n ON n.id = c.barberia_id
           JOIN servicio s ON s.id = c.servicio_id
           LEFT JOIN cliente cl ON cl.id = c.cliente_id
           LEFT JOIN calificacion k ON k.cita_id = c.id AND c.estado = 'completada'
           WHERE c.barberia_id = $1
             AND ($2::text IS NULL
                  OR (lower(c.periodo) AT TIME ZONE n.zona_horaria)::date = $2::text::date)
             AND ($3::uuid IS NULL OR c.id = $3)
             AND ($4::text IS NULL
                  OR (c.estado = 'reservada'
                      AND lower(c.periodo) >= $4::text::date::timestamp AT TIME ZONE n.zona_horaria))
             AND ($5::text IS NULL
                  OR (lower(c.periodo) AT TIME ZONE n.zona_horaria)::date
                     BETWEEN $5::text::date AND $6::text::date)
           ORDER BY lower(c.periodo), c.id"#,
        m.barberia_id,
        filtro.dia.map(|d| d.to_string()),
        filtro.cita,
        filtro.pendientes_desde.map(|d| d.to_string()),
        filtro.entre.map(|(desde, _)| desde.to_string()),
        filtro.entre.map(|(_, hasta)| hasta.to_string())
    )
    .fetch_all(&mut **tx)
    .await
    .map_err(fallo)?;
    filas
        .into_iter()
        .map(|f| {
            let mut servicios = f
                .ids
                .into_iter()
                .zip(f.nombres)
                .zip(f.minutos.into_iter().zip(f.precios))
                .map(|((id, nombre), (duracion, precio))| {
                    Ok(ServicioDeCita {
                        id,
                        nombre,
                        duracion_min: minuto(duracion)?,
                        precio,
                    })
                })
                .collect::<Result<Vec<_>, ErrorRepositorio>>()?;
            // Sin filas (la escribió la API anterior) queda el de la cita.
            if servicios.is_empty() {
                servicios.push(ServicioDeCita {
                    id: f.servicio_id,
                    nombre: f.primero,
                    duracion_min: minuto(f.duracion_min)?,
                    precio: f.precio,
                });
            }
            Ok(CitaAgenda {
                servicios,
                id: f.id,
                barbero_id: f.barbero_id,
                servicio_id: f.servicio_id,
                fecha: fecha(&f.fecha)?,
                minuto: minuto(f.minuto)?,
                duracion_min: minuto(f.duracion_min)?,
                ocupa_min: minuto(f.ocupa)?,
                nombre: f.nombre,
                apellido: f.apellido,
                servicio: f.servicio,
                precio: f.precio,
                nota: f.nota,
                estado: EstadoCita::desde_codigo(&f.estado).ok_or_else(|| ilegible("estado"))?,
                celular: f.celular,
                cancelada_por: f
                    .cancelada_por
                    .as_deref()
                    .map(|q| QuienCancela::desde_codigo(q).ok_or_else(|| ilegible("cancelada_por")))
                    .transpose()?,
                en_permiso: false,
                asiste: f.asiste,
                estrellas: f.estrellas.and_then(|n| u8::try_from(n).ok()),
                inasistencias: u32::try_from(f.inasistencias)
                    .map_err(|_| ilegible("inasistencias"))?,
                en_caja: f.en_caja,
                medio_pago: f
                    .medio_pago
                    .as_deref()
                    .map(|c| Medio::desde_codigo(c).ok_or_else(|| ilegible("medio")))
                    .transpose()?,
                codigo: None,
            })
        })
        .collect()
}

/// Versión de la autorización que marca el equipo (spec 07d, §5).
const AUTORIZACION_PANEL: &str = "panel-1";

fn codigo_sql(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(|e| e.code())
        .map(|c| c.into_owned())
}

/// La base no deja tocar lo que ya se le pagó al barbero (migración 0032).
pub(super) fn es_pagada(error: &sqlx::Error) -> bool {
    codigo_sql(error).as_deref() == Some("PF001")
}

/// Solape, o el interbloqueo de dos escrituras que se cruzan a la vez.
fn es_cruce(codigo: Option<&str>) -> bool {
    matches!(codigo, Some("23P01" | "40P01"))
}

#[async_trait]
impl RepositorioAgenda for RepositorioPostgres {
    async fn espera(&self, m: &Miembro, fecha: Fecha) -> Result<Vec<EnEspera>, ErrorRepositorio> {
        super::espera::lista(self, m, fecha).await
    }

    async fn quitar_espera(&self, m: &Miembro, id: Uuid) -> Result<bool, ErrorRepositorio> {
        super::espera::quitar(self, m, id).await
    }

    async fn yo(&self, m: &Miembro) -> Result<Option<(Uuid, PermisosBarbero)>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let fila = sqlx::query!(
            "SELECT b.id, c.puede_confirmar, c.puede_ver_celular, c.puede_agendar
             FROM barbero b JOIN membresia c ON c.id = b.membresia_id
             WHERE b.barberia_id = $1 AND c.usuario_id = $2",
            m.barberia_id,
            m.usuario_id
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(fila.map(|f| {
            (
                f.id,
                PermisosBarbero {
                    confirmar: f.puede_confirmar,
                    ver_celular: f.puede_ver_celular,
                    agendar: f.puede_agendar,
                },
            )
        }))
    }

    async fn permiso(
        &self,
        m: &Miembro,
        id: Uuid,
    ) -> Result<Option<(Option<Uuid>, Periodo, EstadoPermiso)>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let fila = sqlx::query!(
            r#"SELECT barbero_id, to_char(desde, 'YYYY-MM-DD') AS "desde!",
                      to_char(hasta, 'YYYY-MM-DD') AS "hasta!", hora_desde, hora_hasta, estado
               FROM permiso WHERE barberia_id = $1 AND id = $2"#,
            m.barberia_id,
            id
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        fila.map(|f| {
            let horas = match (f.hora_desde, f.hora_hasta) {
                (Some(desde), Some(hasta)) => Some((minuto(desde)?, minuto(hasta)?)),
                _ => None,
            };
            let periodo = Periodo {
                desde: fecha(&f.desde)?,
                hasta: fecha(&f.hasta)?,
                horas,
            };
            let estado =
                EstadoPermiso::desde_codigo(&f.estado).ok_or_else(|| ilegible("estado"))?;
            Ok((f.barbero_id, periodo, estado))
        })
        .transpose()
    }

    async fn columnas(&self, m: &Miembro, dia: Fecha) -> Result<Vec<Columna>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let texto = dia.to_string();
        // Los que ya no atienden siguen saliendo en los días en que tienen citas.
        let barberos = sqlx::query!(
            r#"SELECT b.id, b.nombre, b.color, h.entrada AS "entrada?", h.salida AS "salida?",
                      h.descanso_desde, h.descanso_hasta
               FROM barbero b
               JOIN barberia n ON n.id = b.barberia_id
               LEFT JOIN jornada h
                 ON h.barberia_id = b.barberia_id AND h.barbero_id = b.id AND h.dia = $3
               WHERE b.barberia_id = $1
                 AND (b.activo OR EXISTS (
                   SELECT 1 FROM cita c WHERE c.barbero_id = b.id
                     AND (lower(c.periodo) AT TIME ZONE n.zona_horaria)::date = $2::text::date))
               ORDER BY b.creado_en, b.nombre"#,
            m.barberia_id,
            texto,
            i16::from(dia.dia_semana())
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        let permisos = sqlx::query!(
            r#"SELECT barbero_id, hora_desde, hora_hasta FROM permiso
               WHERE barberia_id = $1 AND estado = 'aprobado'
                 AND $2::text::date BETWEEN desde AND hasta"#,
            m.barberia_id,
            texto
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        barberos
            .into_iter()
            .map(|b| {
                let mut jornadas = Vec::new();
                if let (Some(entrada), Some(salida)) = (b.entrada, b.salida) {
                    let descanso = match (b.descanso_desde, b.descanso_hasta) {
                        (Some(desde), Some(hasta)) => Some((minuto(desde)?, minuto(hasta)?)),
                        _ => None,
                    };
                    jornadas.push(Jornada {
                        dia: dia.dia_semana(),
                        entrada: minuto(entrada)?,
                        salida: minuto(salida)?,
                        descanso,
                    });
                }
                let suyos = permisos
                    .iter()
                    .filter(|p| p.barbero_id.is_none_or(|id| id == b.id))
                    .map(|p| {
                        let horas = match (p.hora_desde, p.hora_hasta) {
                            (Some(desde), Some(hasta)) => Some((minuto(desde)?, minuto(hasta)?)),
                            _ => None,
                        };
                        Ok(Periodo {
                            desde: dia,
                            hasta: dia,
                            horas,
                        })
                    })
                    .collect::<Result<Vec<_>, ErrorRepositorio>>()?;
                Ok(Columna {
                    descanso: jornadas.first().and_then(|j| j.descanso),
                    permisos: suyos.iter().map(|p| p.horas.unwrap_or((0, 1440))).collect(),
                    id: b.id,
                    nombre: b.nombre,
                    color: u8::try_from(b.color).map_err(|_| ilegible("color"))?,
                    turnos: turnos(&jornadas, &suyos, dia),
                })
            })
            .collect()
    }

    async fn citas(&self, m: &Miembro, dia: Fecha) -> Result<Vec<CitaAgenda>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let filtro = Filtro {
            dia: Some(dia),
            ..Filtro::default()
        };
        leer_citas(&mut tx, m, filtro).await
    }

    async fn citas_entre(
        &self,
        m: &Miembro,
        desde: Fecha,
        hasta: Fecha,
    ) -> Result<Vec<CitaAgenda>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let filtro = Filtro {
            entre: Some((desde, hasta)),
            ..Filtro::default()
        };
        leer_citas(&mut tx, m, filtro).await
    }

    async fn solicitudes(&self, m: &Miembro) -> Result<Vec<CitaAgenda>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let filtro = Filtro {
            pendientes_desde: Some(m.hoy),
            ..Filtro::default()
        };
        leer_citas(&mut tx, m, filtro).await
    }

    async fn cita(&self, m: &Miembro, id: Uuid) -> Result<Option<CitaAgenda>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let filtro = Filtro {
            cita: Some(id),
            ..Filtro::default()
        };
        Ok(leer_citas(&mut tx, m, filtro).await?.pop())
    }

    async fn cambiar_estado(
        &self,
        m: &Miembro,
        orden: &OrdenCambio,
    ) -> Result<Resultado, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        // Dos envíos iguales a la vez: el segundo espera aquí y ve que ya está.
        let nueva = sqlx::query!(
            "INSERT INTO operacion (barberia_id, clave) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            m.barberia_id,
            orden.clave
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        if nueva.rows_affected() == 0 {
            return Ok(Resultado::Repetido);
        }
        let quien = (orden.hacia == EstadoCita::Cancelada).then(|| Rol::codigo(m.rol));
        let cambio = sqlx::query!(
            "UPDATE cita SET estado = $4, cancelada_por = $5,
                 periodo = tstzrange(lower(periodo),
                   lower(periodo) + make_interval(mins => coalesce($6::int, duracion_min::int)))
             WHERE barberia_id = $1 AND id = $2 AND estado = $3",
            m.barberia_id,
            orden.cita,
            orden.visto.codigo(),
            orden.hacia.codigo(),
            quien,
            orden.ocupa.map(i32::from)
        )
        .execute(&mut *tx)
        .await;
        // Al salir sin confirmar se deshace también la operación anotada.
        match cambio {
            Ok(hecho) if hecho.rows_affected() == 0 => Ok(Resultado::CambioAntes),
            Ok(_) => {
                let accion = format!("cita_{}", orden.hacia.codigo());
                cerrar(tx, m, &accion, orden.cita).await?;
                Ok(Resultado::Hecho)
            }
            Err(e)
                if e.as_database_error()
                    .is_some_and(|d| d.code().as_deref() == Some("23P01")) =>
            {
                Ok(Resultado::FranjaOcupada)
            }
            Err(e) if es_pagada(&e) => Ok(Resultado::Pagada),
            Err(e) => Err(fallo(e)),
        }
    }

    async fn permisos_de(
        &self,
        m: &Miembro,
        barbero: Uuid,
    ) -> Result<Option<PermisosBarbero>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let fila = sqlx::query!(
            "SELECT c.puede_confirmar, c.puede_ver_celular, c.puede_agendar
             FROM barbero b JOIN membresia c ON c.id = b.membresia_id
             WHERE b.barberia_id = $1 AND b.id = $2 AND c.rol = 'barbero'",
            m.barberia_id,
            barbero
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(fila.map(|f| PermisosBarbero {
            confirmar: f.puede_confirmar,
            ver_celular: f.puede_ver_celular,
            agendar: f.puede_agendar,
        }))
    }

    async fn guardar_permisos(
        &self,
        m: &Miembro,
        barbero: Uuid,
        permisos: PermisosBarbero,
    ) -> Result<bool, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let cambio = sqlx::query!(
            "UPDATE membresia SET puede_confirmar = $3, puede_ver_celular = $4, puede_agendar = $5
             WHERE barberia_id = $1 AND rol = 'barbero'
               AND id = (SELECT membresia_id FROM barbero WHERE barberia_id = $1 AND id = $2)",
            m.barberia_id,
            barbero,
            permisos.confirmar,
            permisos.ver_celular,
            permisos.agendar
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        if cambio.rows_affected() == 0 {
            return Ok(false);
        }
        cerrar(tx, m, "permisos_barbero", barbero).await?;
        Ok(true)
    }

    async fn caja_activa(&self, m: &Miembro) -> Result<bool, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM caja WHERE barberia_id = $1 AND activa) AS "activa!""#,
            m.barberia_id
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)
    }

    async fn anotar_pago(
        &self,
        m: &Miembro,
        cita: Uuid,
        medio: Medio,
    ) -> Result<Resultado, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let cambio = sqlx::query!(
            "UPDATE cita SET medio_pago = $3
             WHERE barberia_id = $1 AND id = $2 AND en_caja AND precio > 0",
            m.barberia_id,
            cita,
            medio.codigo()
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        if cambio.rows_affected() == 0 {
            return Ok(Resultado::CambioAntes);
        }
        cerrar(tx, m, "cita_pago", cita).await?;
        Ok(Resultado::Hecho)
    }

    async fn senal(&self, m: &Miembro) -> Result<Uuid, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let fila = sqlx::query!("SELECT senal FROM barberia WHERE id = $1", m.barberia_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
        Ok(fila.senal)
    }

    async fn oferta(
        &self,
        m: &Miembro,
        barbero: Uuid,
        servicios: &[Uuid],
    ) -> Result<Option<Vec<LineaServicio>>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let filas = sqlx::query!(
            "SELECT s.id, s.duracion_min, s.precio
             FROM unnest($3::uuid[]) WITH ORDINALITY AS pedido(servicio, orden)
             JOIN barbero b ON b.barberia_id = $1 AND b.id = $2 AND b.activo
             JOIN barbero_servicio h
               ON h.barberia_id = b.barberia_id AND h.barbero_id = b.id
                  AND h.servicio_id = pedido.servicio
             JOIN servicio s
               ON s.barberia_id = h.barberia_id AND s.id = h.servicio_id AND s.activo
             ORDER BY pedido.orden",
            m.barberia_id,
            barbero,
            servicios
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        if filas.len() != servicios.len() {
            return Ok(None);
        }
        filas
            .into_iter()
            .map(|f| {
                Ok(LineaServicio {
                    servicio: f.id,
                    duracion_min: minuto(f.duracion_min)?,
                    precio: f.precio,
                })
            })
            .collect::<Result<_, _>>()
            .map(Some)
    }

    async fn por_clave(
        &self,
        m: &Miembro,
        clave: Uuid,
    ) -> Result<Option<CitaAgenda>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let fila = sqlx::query!(
            "SELECT id FROM cita WHERE barberia_id = $1 AND clave = $2",
            m.barberia_id,
            clave
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        let Some(fila) = fila else {
            return Ok(None);
        };
        let filtro = Filtro {
            cita: Some(fila.id),
            ..Filtro::default()
        };
        Ok(leer_citas(&mut tx, m, filtro).await?.pop())
    }

    async fn agendar(
        &self,
        m: &Miembro,
        n: &NuevaCitaPanel,
    ) -> Result<AltaPanel, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let cliente = match &n.celular {
            Some(celular) => sqlx::query!(
                r#"SELECT ficha_de_celular($1, $2, $3) AS "id!""#,
                n.nombre,
                n.apellido,
                celular
            )
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?
            .id
            .into(),
            None => None,
        };
        // Sin cliente no hay autorización: hay que pasar NULL, que `autorizada_en` no lo trae.
        let alta = sqlx::query!(
            "INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo, estado,
                               precio, duracion_min, nombre, apellido, nota, clave,
                               autorizada_en, autorizacion_version, autorizada_por)
             SELECT $1, $2, $3, $4,
                    tstzrange(
                      ($5::text::date + make_interval(mins => $6)) AT TIME ZONE zona_horaria,
                      ($5::text::date + make_interval(mins => $7)) AT TIME ZONE zona_horaria),
                    'confirmada', $8, $9, $10, $11, $12, $13,
                    CASE WHEN $4::uuid IS NOT NULL THEN now() END,
                    CASE WHEN $4::uuid IS NOT NULL THEN $14::text END,
                    CASE WHEN $4::uuid IS NOT NULL THEN $15::uuid END
             FROM barberia WHERE id = $1
             RETURNING id",
            m.barberia_id,
            n.barbero,
            n.servicios.first().map(|l| l.servicio),
            cliente as Option<Uuid>,
            n.fecha.to_string(),
            i32::from(n.minuto),
            i32::from(n.minuto) + i32::from(n.duracion_min),
            n.precio,
            corto(n.duracion_min.into())?,
            n.nombre,
            n.apellido,
            n.nota,
            n.clave,
            AUTORIZACION_PANEL,
            m.usuario_id
        )
        .fetch_one(&mut *tx)
        .await;
        match alta {
            Ok(cita) => {
                guardar_servicios(&mut tx, m.barberia_id, cita.id, &n.servicios).await?;
                cerrar(tx, m, "cita_creada", cita.id).await?;
                Ok(AltaPanel::Creada(cita.id))
            }
            Err(e) => {
                let codigo = codigo_sql(&e);
                let cruce = es_cruce(codigo.as_deref());
                if !cruce && codigo.as_deref() != Some("23505") {
                    return Err(fallo(e));
                }
                drop(tx);
                // La misma clave a la vez choca consigo misma: ya quedó.
                match self.por_clave(m, n.clave).await? {
                    Some(previa) => Ok(AltaPanel::Creada(previa.id)),
                    None if cruce => Ok(AltaPanel::FranjaOcupada),
                    None => Err(fallo(e)),
                }
            }
        }
    }

    async fn buscar_clientes(
        &self,
        m: &Miembro,
        texto: &str,
        digitos: &str,
    ) -> Result<Vec<ClienteSugerido>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let filas = sqlx::query!(
            "SELECT cl.id, cl.nombre, cl.apellido, cl.celular
             FROM cliente cl
             CROSS JOIN LATERAL (SELECT
                 translate(lower(cl.nombre || ' ' || cl.apellido), 'áéíóúüñ', 'aeiouun') AS completo,
                 translate(lower($2::text), 'áéíóúüñ', 'aeiouun') AS buscado) t
             WHERE cl.barberia_id = $1
               AND (($2 <> '' AND strpos(t.completo, t.buscado) > 0)
                    OR ($3::text <> '' AND strpos(cl.celular, $3) > 0))
             ORDER BY strpos(' ' || t.completo, ' ' || t.buscado) = 0,
               (SELECT max(lower(c.periodo)) FROM cita c
                WHERE c.cliente_id = cl.id AND c.estado = 'completada') DESC NULLS LAST,
               cl.creado_en DESC, cl.id
             LIMIT 5",
            m.barberia_id,
            texto,
            digitos
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(filas
            .into_iter()
            .map(|f| ClienteSugerido {
                id: f.id,
                nombre: f.nombre,
                apellido: f.apellido,
                celular: f.celular,
            })
            .collect())
    }

    async fn faltas_de_celular(&self, m: &Miembro, celular: &str) -> Result<u32, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let faltas = sqlx::query_scalar!(r#"SELECT faltas_de_celular($1) AS "faltas!""#, celular)
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
        u32::try_from(faltas).map_err(|_| ilegible("inasistencias"))
    }

    async fn mover(&self, m: &Miembro, c: &Movida) -> Result<Resultado, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let nueva = sqlx::query!(
            "INSERT INTO operacion (barberia_id, clave) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            m.barberia_id,
            c.clave
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        if nueva.rows_affected() == 0 {
            return Ok(Resultado::Repetido);
        }
        let cambio = sqlx::query!(
            "UPDATE cita c
             SET barbero_id = $3, servicio_id = coalesce($4, c.servicio_id),
                 periodo = tstzrange(
                   ($5::text::date + make_interval(mins => $6)) AT TIME ZONE n.zona_horaria,
                   ($5::text::date + make_interval(mins => $7)) AT TIME ZONE n.zona_horaria),
                 precio = $8, duracion_min = $9
             FROM barberia n
             WHERE n.id = c.barberia_id AND c.barberia_id = $1 AND c.id = $2
               AND c.estado = $10 AND c.barbero_id = $11
               AND lower(c.periodo) =
                 ($12::text::date + make_interval(mins => $13)) AT TIME ZONE n.zona_horaria",
            m.barberia_id,
            c.cita,
            c.barbero,
            c.servicios
                .as_deref()
                .and_then(|s| s.first())
                .map(|l| l.servicio),
            c.fecha.to_string(),
            i32::from(c.minuto),
            i32::from(c.minuto) + i32::from(c.duracion_min),
            c.precio,
            corto(c.duracion_min.into())?,
            c.visto.estado.codigo(),
            c.visto.barbero,
            c.visto.fecha.to_string(),
            i32::from(c.visto.minuto)
        )
        .execute(&mut *tx)
        .await;
        // Al salir sin confirmar se deshace también la operación anotada.
        match cambio {
            Ok(hecho) if hecho.rows_affected() == 0 => Ok(Resultado::CambioAntes),
            Ok(_) => {
                if let Some(servicios) = &c.servicios {
                    sqlx::query!("DELETE FROM cita_servicio WHERE cita_id = $1", c.cita)
                        .execute(&mut *tx)
                        .await
                        .map_err(fallo)?;
                    guardar_servicios(&mut tx, m.barberia_id, c.cita, servicios).await?;
                }
                cerrar(tx, m, "cita_movida", c.cita).await?;
                Ok(Resultado::Hecho)
            }
            Err(e) if es_cruce(codigo_sql(&e).as_deref()) => Ok(Resultado::FranjaOcupada),
            Err(e) if es_pagada(&e) => Ok(Resultado::Pagada),
            Err(e) => Err(fallo(e)),
        }
    }
}
