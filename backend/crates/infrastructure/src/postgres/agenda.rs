use application::{
    CitaAgenda, Columna, ErrorRepositorio, Miembro, OrdenCambio, RepositorioAgenda, Resultado,
};
use async_trait::async_trait;
use domain::{EstadoCita, Fecha, Jornada, Periodo, PermisosBarbero, Rol, turnos};
use uuid::Uuid;

use super::admin::Tx;
use super::catalogo::{abrir, cerrar};
use super::{RepositorioPostgres, fallo, leer_rol};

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
}

async fn leer_citas(
    tx: &mut Tx,
    m: &Miembro,
    filtro: Filtro,
) -> Result<Vec<CitaAgenda>, ErrorRepositorio> {
    let filas = sqlx::query!(
        r#"SELECT c.id, c.barbero_id,
                  to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'YYYY-MM-DD') AS "fecha!",
                  (extract(hour FROM lower(c.periodo) AT TIME ZONE n.zona_horaria) * 60
                   + extract(minute FROM lower(c.periodo) AT TIME ZONE n.zona_horaria))::int
                    AS "minuto!",
                  c.duracion_min, c.nombre, c.apellido, s.nombre AS servicio, c.precio, c.nota,
                  c.estado, c.cancelada_por, cl.celular AS "celular?"
           FROM cita c
           JOIN barberia n ON n.id = c.barberia_id
           JOIN servicio s ON s.id = c.servicio_id
           LEFT JOIN cliente cl ON cl.id = c.cliente_id
           WHERE c.barberia_id = $1
             AND ($2::text IS NULL
                  OR (lower(c.periodo) AT TIME ZONE n.zona_horaria)::date = $2::text::date)
             AND ($3::uuid IS NULL OR c.id = $3)
             AND ($4::text IS NULL
                  OR (c.estado = 'reservada'
                      AND lower(c.periodo) >= $4::text::date::timestamp AT TIME ZONE n.zona_horaria))
           ORDER BY lower(c.periodo), c.id"#,
        m.barberia_id,
        filtro.dia.map(|d| d.to_string()),
        filtro.cita,
        filtro.pendientes_desde.map(|d| d.to_string())
    )
    .fetch_all(&mut **tx)
    .await
    .map_err(fallo)?;
    filas
        .into_iter()
        .map(|f| {
            Ok(CitaAgenda {
                id: f.id,
                barbero_id: f.barbero_id,
                fecha: fecha(&f.fecha)?,
                minuto: minuto(f.minuto)?,
                duracion_min: minuto(f.duracion_min)?,
                nombre: f.nombre,
                apellido: f.apellido,
                servicio: f.servicio,
                precio: f.precio,
                nota: f.nota,
                estado: EstadoCita::desde_codigo(&f.estado).ok_or_else(|| ilegible("estado"))?,
                celular: f.celular,
                cancelada_por: f.cancelada_por.as_deref().map(leer_rol).transpose()?,
            })
        })
        .collect()
}

#[async_trait]
impl RepositorioAgenda for RepositorioPostgres {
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
            "UPDATE cita SET estado = $4, cancelada_por = $5
             WHERE barberia_id = $1 AND id = $2 AND estado = $3",
            m.barberia_id,
            orden.cita,
            orden.visto.codigo(),
            orden.hacia.codigo(),
            quien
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

    async fn senal(&self, m: &Miembro) -> Result<Uuid, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let fila = sqlx::query!("SELECT senal FROM barberia WHERE id = $1", m.barberia_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
        Ok(fila.senal)
    }
}
