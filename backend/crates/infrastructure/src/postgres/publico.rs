//! Rutas de reserva: rol `parce_publico`, que solo ve la barbería que se abre.

use application::{
    AltaDeCita, AltaDeEspera, BarberoPublico, Cita, ErrorRepositorio, Local, NuevaCita,
    NuevaEspera, Ocupacion, Oferta, Opinion, Opiniones, Publicacion, Redes, RepositorioReservas,
    ServicioPublico,
};
use application::{CambioDeHorario, NuevoHorario};
use application::{DatosPagina, MiPagina};
use async_trait::async_trait;
use domain::{
    Fecha, Jornada, MAX_CITAS_FUTURAS, MAX_DIAS_EN_ESPERA, POR_PAGINA_PUBLICA, Periodo, leer_hora,
};
use sqlx::PgPool;
use uuid::Uuid;

use super::agenda::guardar_servicios;
use super::catalogo::corto;
use super::portafolio::medio;
use super::{fallo, fijar};

pub(super) type Tx = sqlx::Transaction<'static, sqlx::Postgres>;

/// Tipo aparte para que este pool no llegue nunca a las rutas con sesión, ni al revés.
pub struct RepositorioPublico(PgPool);

impl RepositorioPublico {
    pub fn new(pool: PgPool) -> Self {
        Self(pool)
    }

    pub(super) async fn abrir(&self, barberia: Uuid) -> Result<Tx, ErrorRepositorio> {
        let mut tx = self.0.begin().await.map_err(fallo)?;
        fijar(&mut tx, "app.barberia_id", &barberia.to_string()).await?;
        Ok(tx)
    }

    /// Para lo que no es de ninguna barbería.
    pub(super) async fn abrir_sin_barberia(&self) -> Result<Tx, ErrorRepositorio> {
        self.0.begin().await.map_err(fallo)
    }

    /// Una transacción que solo ve lo de esa cuenta.
    pub(super) async fn abrir_cuenta(&self, uid: &str) -> Result<Tx, ErrorRepositorio> {
        let mut tx = self.0.begin().await.map_err(fallo)?;
        fijar(&mut tx, "app.firebase_uid", uid).await?;
        Ok(tx)
    }
}

pub(super) fn fecha(texto: &str) -> Result<Fecha, ErrorRepositorio> {
    Fecha::desde_iso(texto).ok_or_else(|| ErrorRepositorio(format!("fecha ilegible: {texto}")))
}

fn minuto<T: TryInto<u16>>(valor: T) -> Result<u16, ErrorRepositorio> {
    valor
        .try_into()
        .map_err(|_| ErrorRepositorio("hora fuera del día".into()))
}

async fn leer_cita(
    tx: &mut Tx,
    barberia: Uuid,
    clave: Uuid,
) -> Result<Option<Cita>, ErrorRepositorio> {
    let fila = sqlx::query!(
        r#"SELECT c.id, c.barberia_id, b.nombre AS barbero, servicios_de_cita(c.id) AS "servicio!",
                  to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'YYYY-MM-DD') AS "fecha!",
                  to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'HH24:MI') AS "hora!",
                  to_char(lower(c.periodo) AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"')
                    AS "inicio_utc!",
                  c.duracion_min, c.precio, (c.estado = 'confirmada') AS "confirmada!"
           FROM cita c
           JOIN barbero b ON b.id = c.barbero_id
           JOIN barberia n ON n.id = c.barberia_id
           WHERE c.barberia_id = $1 AND c.clave = $2"#,
        barberia,
        clave
    )
    .fetch_optional(&mut **tx)
    .await
    .map_err(fallo)?;
    fila.map(|f| {
        Ok(Cita {
            id: f.id,
            barberia_id: f.barberia_id,
            barbero: f.barbero,
            servicio: f.servicio,
            fecha: fecha(&f.fecha)?,
            inicio: leer_hora(&f.hora).ok_or_else(|| ErrorRepositorio("hora ilegible".into()))?,
            inicio_utc: f.inicio_utc,
            duracion_min: f.duracion_min.into(),
            precio: f.precio,
            confirmada: f.confirmada,
        })
    })
    .transpose()
}

#[async_trait]
impl RepositorioReservas for RepositorioPublico {
    async fn local(&self, slug: &str) -> Result<Option<Local>, ErrorRepositorio> {
        let mut tx = self.0.begin().await.map_err(fallo)?;
        fijar(&mut tx, "app.slug", slug).await?;
        let fila = sqlx::query!(
            r#"SELECT id, nombre, whatsapp, zona_horaria, moneda,
                      to_char(paga_hasta, 'YYYY-MM-DD') AS "paga_hasta!",
                      (suspendida_en IS NOT NULL) AS "suspendida!", en_prueba,
                      intervalo_min, confirma_sola, anticipacion_min, senal,
                      logo, portada, descripcion, direccion, mapa, instagram, tiktok, youtube,
                      facebook, paleta, fondo
               FROM barberia WHERE slug = $1"#,
            slug
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        fila.map(|f| {
            Ok(Local {
                id: f.id,
                nombre: f.nombre,
                whatsapp: f.whatsapp,
                zona_horaria: f.zona_horaria,
                moneda: f.moneda,
                paga_hasta: fecha(&f.paga_hasta)?,
                suspendida: f.suspendida,
                en_prueba: f.en_prueba,
                intervalo_min: f.intervalo_min.into(),
                confirma_sola: f.confirma_sola,
                anticipacion_min: f.anticipacion_min.into(),
                senal: f.senal,
                pagina: MiPagina {
                    datos: DatosPagina {
                        descripcion: f.descripcion,
                        direccion: f.direccion,
                        mapa: f.mapa,
                        redes: Redes {
                            instagram: f.instagram,
                            tiktok: f.tiktok,
                            youtube: f.youtube,
                            facebook: f.facebook,
                        },
                        paleta: f.paleta,
                        fondo: f.fondo,
                    },
                    logo: f.logo,
                    portada: f.portada,
                },
            })
        })
        .transpose()
    }

    async fn publicaciones(
        &self,
        local: Uuid,
        barbero: Uuid,
    ) -> Result<Vec<Publicacion>, ErrorRepositorio> {
        let mut tx = self.abrir(local).await?;
        sqlx::query!(
            "SELECT id, red, enlace, reproductor, es_archivo, portada, texto FROM publicacion
             WHERE barberia_id = $1 AND barbero_id = $2
             ORDER BY creado_en DESC, id",
            local,
            barbero
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?
        .into_iter()
        .map(|f| {
            Ok(Publicacion {
                id: f.id,
                medio: medio(f.red, f.enlace, f.reproductor, f.es_archivo)?,
                portada: f.portada,
                texto: f.texto,
            })
        })
        .collect()
    }

    async fn opiniones(
        &self,
        local: Uuid,
        barbero: Uuid,
        pagina: u32,
    ) -> Result<Opiniones, ErrorRepositorio> {
        let mut tx = self.abrir(local).await?;
        let resumen = sqlx::query!(
            r#"SELECT round(avg(k.estrellas), 1)::float8 AS promedio, count(*) AS "total!"
               FROM calificacion k
               JOIN cita c ON c.id = k.cita_id AND c.estado = 'completada'
               WHERE k.barberia_id = $1 AND k.barbero_id = $2"#,
            local,
            barbero
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        let desde = i64::from(pagina) * POR_PAGINA_PUBLICA;
        let filas = sqlx::query!(
            r#"SELECT k.estrellas, k.nombre,
                      CASE WHEN k.oculta_en IS NULL THEN k.comentario ELSE '' END AS "comentario!",
                      to_char(k.creada_en AT TIME ZONE n.zona_horaria, 'YYYY-MM') AS "mes!"
               FROM calificacion k
               JOIN cita c ON c.id = k.cita_id AND c.estado = 'completada'
               JOIN barberia n ON n.id = k.barberia_id
               WHERE k.barberia_id = $1 AND k.barbero_id = $2
               ORDER BY k.creada_en DESC, k.cita_id LIMIT $3 OFFSET $4"#,
            local,
            barbero,
            POR_PAGINA_PUBLICA,
            desde
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        let total = u32::try_from(resumen.total).unwrap_or(u32::MAX);
        Ok(Opiniones {
            promedio: resumen.promedio,
            total,
            hay_mas: desde + POR_PAGINA_PUBLICA < resumen.total,
            lista: filas
                .into_iter()
                .map(|f| Opinion {
                    estrellas: f.estrellas.try_into().unwrap_or_default(),
                    nombre: f.nombre,
                    comentario: f.comentario,
                    mes: f.mes,
                })
                .collect(),
        })
    }

    async fn oferta(&self, local: Uuid) -> Result<Oferta, ErrorRepositorio> {
        let mut tx = self.abrir(local).await?;
        let servicios = sqlx::query!(
            "SELECT id, nombre, duracion_min, precio FROM servicio
             WHERE barberia_id = $1 AND visible AND activo ORDER BY creado_en, id",
            local
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        let barberos = sqlx::query!(
            "SELECT id, nombre, color, descripcion, foto, identificador, especialidades, instagram,
                    tiktok, youtube, facebook
             FROM barbero
             WHERE barberia_id = $1 AND activo ORDER BY creado_en, id",
            local
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        let hace = sqlx::query!(
            "SELECT barbero_id, servicio_id FROM barbero_servicio WHERE barberia_id = $1",
            local
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        let jornadas = sqlx::query!(
            "SELECT barbero_id, dia, entrada, salida, descanso_desde, descanso_hasta
             FROM jornada WHERE barberia_id = $1 ORDER BY dia",
            local
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        let notas = sqlx::query!(
            r#"SELECT k.barbero_id, round(avg(k.estrellas), 1)::float8 AS "promedio!",
                      count(*) AS "total!"
               FROM calificacion k
               JOIN cita c ON c.id = k.cita_id AND c.estado = 'completada'
               WHERE k.barberia_id = $1 GROUP BY k.barbero_id"#,
            local
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        let mut oferta = Oferta {
            servicios: servicios
                .into_iter()
                .map(|s| ServicioPublico {
                    id: s.id,
                    nombre: s.nombre,
                    duracion_min: s.duracion_min.into(),
                    precio: s.precio,
                })
                .collect(),
            barberos: Vec::with_capacity(barberos.len()),
        };
        for b in barberos {
            let mut semana = Vec::new();
            for j in jornadas.iter().filter(|j| j.barbero_id == b.id) {
                let descanso = match (j.descanso_desde, j.descanso_hasta) {
                    (Some(desde), Some(hasta)) => Some((minuto(desde)?, minuto(hasta)?)),
                    _ => None,
                };
                semana.push(Jornada {
                    dia: u8::try_from(j.dia).map_err(|e| ErrorRepositorio(e.to_string()))?,
                    entrada: minuto(j.entrada)?,
                    salida: minuto(j.salida)?,
                    descanso,
                });
            }
            let nota = notas.iter().find(|n| n.barbero_id == b.id);
            oferta.barberos.push(BarberoPublico {
                promedio: nota.map(|n| n.promedio),
                calificaciones: nota.map_or(0, |n| n.total.try_into().unwrap_or(u32::MAX)),
                id: b.id,
                nombre: b.nombre,
                color: b.color.into(),
                identificador: b.identificador,
                descripcion: b.descripcion,
                especialidades: b.especialidades,
                redes: Redes {
                    instagram: b.instagram,
                    tiktok: b.tiktok,
                    youtube: b.youtube,
                    facebook: b.facebook,
                },
                foto: b.foto,
                servicios: hace
                    .iter()
                    .filter(|h| h.barbero_id == b.id)
                    .map(|h| h.servicio_id)
                    .collect(),
                jornadas: semana,
            });
        }
        Ok(oferta)
    }

    async fn ocupacion(
        &self,
        local: Uuid,
        barbero: Uuid,
        dia: Fecha,
        zona_horaria: &str,
        salvo: Option<Uuid>,
    ) -> Result<Ocupacion, ErrorRepositorio> {
        let mut tx = self.abrir(local).await?;
        let dia = dia.to_string();
        // Minutos desde la medianoche local, recortados al día.
        let citas = sqlx::query!(
            r#"SELECT greatest(0, extract(epoch FROM
                        (lower(periodo) AT TIME ZONE $4) - $3::text::date::timestamp) / 60)::int
                        AS "desde!",
                      least(1440, extract(epoch FROM
                        (CASE WHEN estado IN ('completada', 'no_asistio')
                              THEN lower(periodo) + make_interval(mins => duracion_min::int)
                              ELSE upper(periodo) END
                         AT TIME ZONE $4) - $3::text::date::timestamp) / 60)::int
                        AS "hasta!"
               FROM cita
               WHERE barberia_id = $1 AND barbero_id = $2 AND estado <> 'cancelada'
                 AND ($5::uuid IS NULL OR id <> $5)
                 AND periodo && tstzrange($3::text::date::timestamp AT TIME ZONE $4,
                                          ($3::text::date + 1)::timestamp AT TIME ZONE $4)"#,
            local,
            barbero,
            dia,
            zona_horaria,
            salvo
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        let permisos = sqlx::query!(
            r#"SELECT to_char(desde, 'YYYY-MM-DD') AS "desde!",
                      to_char(hasta, 'YYYY-MM-DD') AS "hasta!", hora_desde, hora_hasta
               FROM permiso
               WHERE barberia_id = $1 AND (barbero_id = $2 OR barbero_id IS NULL)
                 AND estado = 'aprobado' AND $3::text::date BETWEEN desde AND hasta"#,
            local,
            barbero,
            dia
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        let mut ocupacion = Ocupacion {
            citas: u32::try_from(citas.len()).unwrap_or(u32::MAX),
            ..Ocupacion::default()
        };
        for c in citas {
            ocupacion
                .ocupados
                .push((minuto(c.desde)?, minuto(c.hasta)?));
        }
        for p in permisos {
            let horas = match (p.hora_desde, p.hora_hasta) {
                (Some(desde), Some(hasta)) => Some((minuto(desde)?, minuto(hasta)?)),
                _ => None,
            };
            ocupacion.permisos.push(Periodo {
                desde: fecha(&p.desde)?,
                hasta: fecha(&p.hasta)?,
                horas,
            });
        }
        Ok(ocupacion)
    }

    async fn anotar_espera(
        &self,
        local: Uuid,
        n: &NuevaEspera,
    ) -> Result<AltaDeEspera, ErrorRepositorio> {
        let mut tx = self.abrir(local).await?;
        let fila = sqlx::query!(
            r#"SELECT anotar_espera($1::text::date, $2, $3, $4, $5, $6, $7) AS "resultado!""#,
            n.fecha.to_string(),
            n.nombre,
            n.celular,
            n.barbero,
            &n.servicios,
            n.autorizacion,
            MAX_DIAS_EN_ESPERA
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        // También con el tope: la limpieza de los días pasados se queda.
        tx.commit().await.map_err(fallo)?;
        Ok(if fila.resultado == "limite" {
            AltaDeEspera::Limite
        } else {
            AltaDeEspera::Anotada
        })
    }

    async fn por_clave(&self, local: Uuid, clave: Uuid) -> Result<Option<Cita>, ErrorRepositorio> {
        let mut tx = self.abrir(local).await?;
        leer_cita(&mut tx, local, clave).await
    }

    async fn crear(&self, local: &Local, n: &NuevaCita) -> Result<AltaDeCita, ErrorRepositorio> {
        let mut tx = self.abrir(local.id).await?;
        // Serializa las reservas de un celular en esta barbería.
        let cerrojo = format!("{}:{}", local.id, n.celular);
        sqlx::query!(
            r#"SELECT pg_advisory_xact_lock(hashtextextended($1, 0))::text AS "hecho""#,
            cerrojo
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        if let Some(cita) = leer_cita(&mut tx, local.id, n.clave).await? {
            return Ok(AltaDeCita::Creada(cita));
        }
        let futuras = sqlx::query!(
            r#"SELECT count(*) AS "total!" FROM cita c JOIN cliente k ON k.id = c.cliente_id
               WHERE c.barberia_id = $1 AND k.celular = $2 AND lower(c.periodo) > now()
                 AND c.estado IN ('reservada', 'confirmada')"#,
            local.id,
            n.celular
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        if futuras.total >= MAX_CITAS_FUTURAS {
            return Ok(AltaDeCita::Limite);
        }
        // La ficha se crea solo si no existe; una reserva anónima nunca la cambia.
        sqlx::query!(
            "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
             VALUES ($1, $2, $3, $4) ON CONFLICT (barberia_id, celular) DO NOTHING",
            local.id,
            n.nombre,
            n.apellido,
            n.celular
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        let cliente = sqlx::query!(
            "SELECT id FROM cliente WHERE barberia_id = $1 AND celular = $2",
            local.id,
            n.celular
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        let estado = if n.confirmada {
            "confirmada"
        } else {
            "reservada"
        };
        let dia = n.fecha.to_string();
        let alta = sqlx::query!(
            "INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo, estado,
                               precio, duracion_min, nombre, apellido, nota, clave,
                               autorizacion_version)
             VALUES ($1, $2, $3, $4,
                     tstzrange(($5::text::date + make_interval(mins => $6)) AT TIME ZONE $8,
                               ($5::text::date + make_interval(mins => $7)) AT TIME ZONE $8),
                     $9, $10, $11, $12, $13, $14, $15, $16)
             RETURNING id",
            local.id,
            n.barbero,
            n.servicios.first().map(|l| l.servicio),
            cliente.id,
            dia,
            i32::from(n.inicio),
            i32::from(n.inicio) + n.duracion_min,
            local.zona_horaria,
            estado,
            n.precio,
            corto(n.duracion_min)?,
            n.nombre,
            n.apellido,
            n.nota,
            n.clave,
            n.autorizacion
        )
        .fetch_one(&mut *tx)
        .await;
        let cita = match alta {
            Ok(cita) => cita,
            Err(sqlx::Error::Database(e)) => {
                return match e.code().as_deref() {
                    // Solape, o el interbloqueo de dos altas que se cruzan a la vez.
                    Some("23P01" | "40P01") => Ok(AltaDeCita::FranjaOcupada),
                    // La misma clave llegó a la vez con otro celular.
                    Some("23505") => {
                        drop(tx);
                        let previa = self.por_clave(local.id, n.clave).await?;
                        previa
                            .map(AltaDeCita::Creada)
                            .ok_or_else(|| ErrorRepositorio(e.to_string()))
                    }
                    _ => Err(ErrorRepositorio(e.to_string())),
                };
            }
            Err(e) => return Err(fallo(e)),
        };
        guardar_servicios(&mut tx, local.id, cita.id, &n.servicios).await?;
        if n.volver {
            sqlx::query!(r#"SELECT anotar_volver($1)::text AS "hecho""#, cita.id)
                .fetch_one(&mut *tx)
                .await
                .map_err(fallo)?;
        }
        if let Some((dia, mes)) = n.cumple {
            sqlx::query!(
                r#"SELECT anotar_cumple($1, $2, $3)::text AS "hecho""#,
                cita.id,
                i16::from(dia),
                i16::from(mes)
            )
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
        }
        let detalle = format!(r#"{{"id":"{}"}}"#, cita.id);
        sqlx::query!(
            "INSERT INTO auditoria (barberia_id, accion, detalle)
             VALUES ($1, 'cita_creada', $2::text::jsonb)",
            local.id,
            detalle
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        let creada = leer_cita(&mut tx, local.id, n.clave)
            .await?
            .ok_or_else(|| ErrorRepositorio("la cita no quedó guardada".into()))?;
        tx.commit().await.map_err(fallo)?;
        Ok(AltaDeCita::Creada(creada))
    }

    async fn cambiar_hora(
        &self,
        local: &Local,
        n: &NuevoHorario,
    ) -> Result<CambioDeHorario, ErrorRepositorio> {
        let mut tx = self.abrir(local.id).await?;
        fijar(&mut tx, "app.cita", &n.cita.to_string()).await?;
        let estado = if n.confirmada {
            "confirmada"
        } else {
            "reservada"
        };
        let dia = n.fecha.to_string();
        let cambio = sqlx::query!(
            r#"UPDATE cita SET barbero_id = $3, estado = $8, asistencia_en = NULL,
                   periodo = tstzrange(
                       ($4::text::date + make_interval(mins => $5)) AT TIME ZONE $7,
                       ($4::text::date + make_interval(mins => $6)) AT TIME ZONE $7)
               WHERE barberia_id = $1 AND id = $2 AND barbero_id = $9
                 AND estado IN ('reservada', 'confirmada')
                 AND to_char(lower(periodo) AT TIME ZONE 'UTC',
                             'YYYY-MM-DD"T"HH24:MI:SS"Z"') = $10"#,
            local.id,
            n.cita,
            n.barbero,
            dia,
            i32::from(n.inicio),
            i32::from(n.inicio) + n.duracion_min,
            local.zona_horaria,
            estado,
            n.barbero_antes,
            n.inicio_antes
        )
        .execute(&mut *tx)
        .await;
        match cambio {
            Ok(hecho) if hecho.rows_affected() == 0 => return Ok(CambioDeHorario::CitaCambio),
            Ok(_) => {}
            // Solape, o el interbloqueo de dos cambios que se cruzan.
            Err(sqlx::Error::Database(e))
                if matches!(e.code().as_deref(), Some("23P01" | "40P01")) =>
            {
                return Ok(CambioDeHorario::FranjaOcupada);
            }
            Err(e) => return Err(fallo(e)),
        }
        let detalle = format!(r#"{{"id":"{}","antes":"{}"}}"#, n.cita, n.inicio_antes);
        sqlx::query!(
            "INSERT INTO auditoria (barberia_id, accion, detalle)
             VALUES ($1, 'cita_hora_cambiada', $2::text::jsonb)",
            local.id,
            detalle
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)?;
        Ok(CambioDeHorario::Hecho)
    }
}
