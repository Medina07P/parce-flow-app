use application::{
    Acceso, Ajustes, Barbero, DatosBarbero, DatosPerfil, DatosServicio, ErrorRepositorio, Guardado,
    Ligado, Miembro, Redes, RepositorioCatalogo, Servicio,
};
use async_trait::async_trait;
use domain::{Jornada, Rol};
use uuid::Uuid;

use super::admin::{Tx, auditar};
use super::{RepositorioPostgres, fallo, fijar};

/// El permiso ya lo comprobó el caso de uso; esto se lo dice a RLS.
pub(super) async fn abrir(
    repositorio: &RepositorioPostgres,
    m: &Miembro,
) -> Result<Tx, ErrorRepositorio> {
    let mut tx = repositorio.0.begin().await.map_err(fallo)?;
    fijar(&mut tx, "app.usuario_id", &m.usuario_id.to_string()).await?;
    fijar(&mut tx, "app.barberia_id", &m.barberia_id.to_string()).await?;
    let dueno = if m.rol == Rol::Dueno { "si" } else { "" };
    fijar(&mut tx, "app.dueno", dueno).await?;
    Ok(tx)
}

/// Audita con el identificador de lo que cambió y confirma. Sin datos personales.
pub(super) async fn cerrar(
    mut tx: Tx,
    m: &Miembro,
    accion: &str,
    id: Uuid,
) -> Result<(), ErrorRepositorio> {
    let detalle = format!(r#"{{"id":"{id}"}}"#);
    auditar(&mut tx, m.barberia_id, m.usuario_id, accion, detalle).await?;
    tx.commit().await.map_err(fallo)
}

/// Los límites ya los validó el caso de uso.
pub(super) fn corto(valor: i32) -> Result<i16, ErrorRepositorio> {
    i16::try_from(valor).map_err(|e| ErrorRepositorio(e.to_string()))
}

async fn son_de_la_barberia(
    tx: &mut Tx,
    m: &Miembro,
    servicios: &[Uuid],
) -> Result<bool, ErrorRepositorio> {
    let fila = sqlx::query!(
        r#"SELECT count(*) AS "total!" FROM servicio
           WHERE barberia_id = $1 AND id = ANY($2)"#,
        m.barberia_id,
        servicios
    )
    .fetch_one(&mut **tx)
    .await
    .map_err(fallo)?;
    Ok(usize::try_from(fila.total).is_ok_and(|total| total == servicios.len()))
}

async fn ligar_servicios(
    tx: &mut Tx,
    m: &Miembro,
    barbero: Uuid,
    servicios: &[Uuid],
) -> Result<(), ErrorRepositorio> {
    sqlx::query!(
        "DELETE FROM barbero_servicio WHERE barberia_id = $1 AND barbero_id = $2",
        m.barberia_id,
        barbero
    )
    .execute(&mut **tx)
    .await
    .map_err(fallo)?;
    sqlx::query!(
        "INSERT INTO barbero_servicio (barberia_id, barbero_id, servicio_id)
         SELECT $1, $2, unnest($3::uuid[])",
        m.barberia_id,
        barbero,
        servicios
    )
    .execute(&mut **tx)
    .await
    .map_err(fallo)?;
    Ok(())
}

/// Bloquea la ficha y dice qué cuenta tiene. `None` si no existe.
async fn cuenta_de(
    tx: &mut Tx,
    m: &Miembro,
    barbero: Uuid,
) -> Result<Option<Option<Uuid>>, ErrorRepositorio> {
    let fila = sqlx::query!(
        "SELECT membresia_id FROM barbero WHERE barberia_id = $1 AND id = $2 FOR UPDATE",
        m.barberia_id,
        barbero
    )
    .fetch_optional(&mut **tx)
    .await
    .map_err(fallo)?;
    Ok(fila.map(|f| f.membresia_id))
}

#[async_trait]
impl RepositorioCatalogo for RepositorioPostgres {
    async fn servicios(&self, m: &Miembro) -> Result<Vec<Servicio>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let filas = sqlx::query!(
            "SELECT id, nombre, duracion_min, precio, visible, activo
             FROM servicio WHERE barberia_id = $1
             ORDER BY activo DESC, creado_en, nombre",
            m.barberia_id
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(filas
            .into_iter()
            .map(|f| Servicio {
                id: f.id,
                nombre: f.nombre,
                duracion_min: f.duracion_min.into(),
                precio: f.precio,
                visible: f.visible,
                activo: f.activo,
            })
            .collect())
    }

    async fn crear_servicio(
        &self,
        m: &Miembro,
        d: &DatosServicio,
    ) -> Result<Uuid, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let fila = sqlx::query!(
            "INSERT INTO servicio (barberia_id, nombre, duracion_min, precio, visible, activo)
             VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
            m.barberia_id,
            d.nombre,
            corto(d.duracion_min)?,
            d.precio,
            d.visible,
            d.activo
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        // Con un solo barbero no hay nada que elegir: queda reservable de una vez.
        sqlx::query!(
            "INSERT INTO barbero_servicio (barberia_id, barbero_id, servicio_id)
             SELECT $1, id, $2 FROM barbero
             WHERE barberia_id = $1 AND activo
               AND (SELECT count(*) FROM barbero WHERE barberia_id = $1 AND activo) = 1",
            m.barberia_id,
            fila.id
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        cerrar(tx, m, "servicio_creado", fila.id).await?;
        Ok(fila.id)
    }

    async fn cambiar_servicio(
        &self,
        m: &Miembro,
        id: Uuid,
        d: &DatosServicio,
    ) -> Result<bool, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let cambiadas = sqlx::query!(
            "UPDATE servicio SET nombre = $3, duracion_min = $4, precio = $5,
                    visible = $6, activo = $7
             WHERE barberia_id = $1 AND id = $2",
            m.barberia_id,
            id,
            d.nombre,
            corto(d.duracion_min)?,
            d.precio,
            d.visible,
            d.activo
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?
        .rows_affected();
        if cambiadas == 0 {
            return Ok(false);
        }
        cerrar(tx, m, "servicio_cambiado", id).await?;
        Ok(true)
    }

    async fn barberos(&self, m: &Miembro) -> Result<Vec<Barbero>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let filas = sqlx::query!(
            r#"SELECT b.id, b.nombre, b.color, b.descripcion, b.foto, b.activo,
                      b.identificador, b.especialidades, b.instagram, b.tiktok, b.youtube,
                      b.facebook,
                      c.correo AS "correo?", c.rol AS "rol?",
                      (c.usuario_id IS NOT NULL) AS "entro!",
                      coalesce(c.usuario_id = $2, false) AS "es_mio!"
               FROM barbero b LEFT JOIN membresia c ON c.id = b.membresia_id
               WHERE b.barberia_id = $1
               ORDER BY b.activo DESC, b.creado_en, b.nombre"#,
            m.barberia_id,
            m.usuario_id
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        let ligas = sqlx::query!(
            "SELECT barbero_id, servicio_id FROM barbero_servicio WHERE barberia_id = $1",
            m.barberia_id
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        let jornadas = sqlx::query!(
            "SELECT barbero_id, dia, entrada, salida, descanso_desde, descanso_hasta
             FROM jornada WHERE barberia_id = $1 ORDER BY dia",
            m.barberia_id
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(filas
            .into_iter()
            .map(|f| Barbero {
                id: f.id,
                nombre: f.nombre,
                color: f.color.into(),
                identificador: f.identificador,
                descripcion: f.descripcion,
                especialidades: f.especialidades,
                redes: Redes {
                    instagram: f.instagram,
                    tiktok: f.tiktok,
                    youtube: f.youtube,
                    facebook: f.facebook,
                },
                foto: f.foto,
                activo: f.activo,
                servicios: ligas
                    .iter()
                    .filter(|l| l.barbero_id == f.id)
                    .map(|l| l.servicio_id)
                    .collect(),
                acceso: f.correo.map(|correo| Acceso {
                    correo,
                    activo: f.entro,
                    es_dueno: f.rol.as_deref() == Some(Rol::Dueno.codigo()),
                }),
                es_mio: f.es_mio,
                horario: jornadas
                    .iter()
                    .filter(|j| j.barbero_id == f.id)
                    .map(|j| Jornada {
                        dia: j.dia as u8,
                        entrada: j.entrada as u16,
                        salida: j.salida as u16,
                        descanso: j
                            .descanso_desde
                            .zip(j.descanso_hasta)
                            .map(|(a, b)| (a as u16, b as u16)),
                    })
                    .collect(),
            })
            .collect())
    }

    async fn crear_barbero(
        &self,
        m: &Miembro,
        d: &DatosBarbero,
        ligar_actor: bool,
    ) -> Result<Guardado, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        if !son_de_la_barberia(&mut tx, m, &d.servicios).await? {
            return Ok(Guardado::ServicioAjeno);
        }
        let cuenta = if ligar_actor {
            let fila = sqlx::query!(
                "SELECT id FROM membresia WHERE barberia_id = $1 AND usuario_id = $2",
                m.barberia_id,
                m.usuario_id
            )
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
            Some(fila.id)
        } else {
            None
        };
        // `membresia_id` es único: dos envíos a la vez no crean dos fichas propias.
        let fila = sqlx::query!(
            "INSERT INTO barbero (barberia_id, sede_id, membresia_id, nombre, color, activo)
             SELECT $1, id, $2, $3, $4, $5 FROM sede WHERE barberia_id = $1
             ORDER BY id LIMIT 1
             ON CONFLICT (membresia_id) DO NOTHING
             RETURNING id",
            m.barberia_id,
            cuenta,
            d.nombre,
            corto(d.color)?,
            d.activo
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        let Some(fila) = fila else {
            return if cuenta.is_some() {
                Ok(Guardado::YaTieneFicha)
            } else {
                Err(ErrorRepositorio("la barbería no tiene sede".into()))
            };
        };
        ligar_servicios(&mut tx, m, fila.id, &d.servicios).await?;
        cerrar(tx, m, "barbero_creado", fila.id).await?;
        Ok(Guardado::Hecho(fila.id))
    }

    async fn cambiar_barbero(
        &self,
        m: &Miembro,
        id: Uuid,
        d: &DatosBarbero,
    ) -> Result<Guardado, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        if !son_de_la_barberia(&mut tx, m, &d.servicios).await? {
            // Primero se dice si la ficha no existe.
            return Ok(match cuenta_de(&mut tx, m, id).await? {
                Some(_) => Guardado::ServicioAjeno,
                None => Guardado::NoExiste,
            });
        }
        // El cambio bloquea la ficha: los servicios se reemplazan de a uno.
        let cambiadas = sqlx::query!(
            "UPDATE barbero SET nombre = $3, color = $4, activo = $5
             WHERE barberia_id = $1 AND id = $2",
            m.barberia_id,
            id,
            d.nombre,
            corto(d.color)?,
            d.activo
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?
        .rows_affected();
        if cambiadas == 0 {
            return Ok(Guardado::NoExiste);
        }
        ligar_servicios(&mut tx, m, id, &d.servicios).await?;
        cerrar(tx, m, "barbero_cambiado", id).await?;
        Ok(Guardado::Hecho(id))
    }

    async fn cambiar_horario(
        &self,
        m: &Miembro,
        id: Uuid,
        semana: &[Jornada],
    ) -> Result<bool, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        // El bloqueo de la ficha evita que dos cambios de semana se mezclen.
        if cuenta_de(&mut tx, m, id).await?.is_none() {
            return Ok(false);
        }
        sqlx::query!(
            "DELETE FROM jornada WHERE barberia_id = $1 AND barbero_id = $2",
            m.barberia_id,
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        for j in semana {
            sqlx::query!(
                "INSERT INTO jornada (barberia_id, barbero_id, dia, entrada, salida,
                                      descanso_desde, descanso_hasta)
                 VALUES ($1, $2, $3, $4, $5, $6, $7)",
                m.barberia_id,
                id,
                i16::from(j.dia),
                corto(j.entrada.into())?,
                corto(j.salida.into())?,
                j.descanso.map(|d| d.0 as i16),
                j.descanso.map(|d| d.1 as i16)
            )
            .execute(&mut *tx)
            .await
            .map_err(fallo)?;
        }
        cerrar(tx, m, "horario_cambiado", id).await?;
        Ok(true)
    }

    async fn dar_acceso(
        &self,
        m: &Miembro,
        id: Uuid,
        correo: &str,
    ) -> Result<Ligado, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let Some(actual) = cuenta_de(&mut tx, m, id).await? else {
            return Ok(Ligado::NoExiste);
        };
        sqlx::query!(
            "INSERT INTO membresia (barberia_id, correo, rol) VALUES ($1, $2, 'barbero')
             ON CONFLICT (barberia_id, correo) DO NOTHING",
            m.barberia_id,
            correo
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        let cuenta = sqlx::query!(
            "SELECT id FROM membresia WHERE barberia_id = $1 AND correo = $2",
            m.barberia_id,
            correo
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?
        .id;
        if let Some(anterior) = actual {
            return Ok(if anterior == cuenta {
                Ligado::Hecho
            } else {
                Ligado::ConAcceso
            });
        }
        let ligada = sqlx::query!(
            "UPDATE barbero SET membresia_id = $3 WHERE barberia_id = $1 AND id = $2",
            m.barberia_id,
            id,
            cuenta
        )
        .execute(&mut *tx)
        .await;
        match ligada {
            Err(e)
                if e.as_database_error()
                    .is_some_and(|d| d.is_unique_violation()) =>
            {
                return Ok(Ligado::CorreoOcupado);
            }
            otro => otro.map_err(fallo)?,
        };
        cerrar(tx, m, "acceso_dado", id).await?;
        Ok(Ligado::Hecho)
    }

    async fn quitar_acceso(&self, m: &Miembro, id: Uuid) -> Result<bool, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let Some(actual) = cuenta_de(&mut tx, m, id).await? else {
            return Ok(false);
        };
        let Some(cuenta) = actual else {
            return Ok(true);
        };
        sqlx::query!(
            "UPDATE barbero SET membresia_id = NULL WHERE barberia_id = $1 AND id = $2",
            m.barberia_id,
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        // La cuenta de un dueño se conserva: solo se desliga.
        sqlx::query!(
            "DELETE FROM membresia WHERE barberia_id = $1 AND id = $2 AND rol = 'barbero'",
            m.barberia_id,
            cuenta
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        cerrar(tx, m, "acceso_quitado", id).await?;
        Ok(true)
    }

    async fn cambiar_perfil(
        &self,
        m: &Miembro,
        id: Uuid,
        d: &DatosPerfil,
    ) -> Result<bool, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let cambiadas = sqlx::query!(
            "UPDATE barbero SET descripcion = $3, especialidades = $4, instagram = $5,
                    tiktok = $6, youtube = $7, facebook = $8
             WHERE barberia_id = $1 AND id = $2",
            m.barberia_id,
            id,
            d.descripcion,
            &d.especialidades,
            d.redes.instagram.as_deref(),
            d.redes.tiktok.as_deref(),
            d.redes.youtube.as_deref(),
            d.redes.facebook.as_deref()
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?
        .rows_affected();
        if cambiadas == 0 {
            return Ok(false);
        }
        cerrar(tx, m, "perfil_cambiado", id).await?;
        Ok(true)
    }

    async fn cambiar_foto(
        &self,
        m: &Miembro,
        id: Uuid,
        foto: Option<&str>,
    ) -> Result<Option<Option<String>>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let Some(anterior) = sqlx::query!(
            "SELECT foto FROM barbero WHERE barberia_id = $1 AND id = $2 FOR UPDATE",
            m.barberia_id,
            id
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?
        else {
            return Ok(None);
        };
        sqlx::query!(
            "UPDATE barbero SET foto = $3 WHERE barberia_id = $1 AND id = $2",
            m.barberia_id,
            id,
            foto
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        cerrar(tx, m, "foto_cambiada", id).await?;
        Ok(Some(anterior.foto))
    }

    async fn ajustes(&self, m: &Miembro) -> Result<Ajustes, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let f = sqlx::query!(
            "SELECT nombre, whatsapp, intervalo_min, confirma_sola, plazo_cancelacion_h,
                    anticipacion_min
             FROM barberia WHERE id = $1",
            m.barberia_id
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(Ajustes {
            nombre: f.nombre,
            whatsapp: f.whatsapp,
            intervalo_min: f.intervalo_min.into(),
            confirma_sola: f.confirma_sola,
            plazo_cancelacion_h: f.plazo_cancelacion_h.into(),
            anticipacion_min: f.anticipacion_min.into(),
        })
    }

    async fn cambiar_ajustes(&self, m: &Miembro, a: &Ajustes) -> Result<(), ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let cambiadas = sqlx::query!(
            "UPDATE barberia SET nombre = $2, whatsapp = $3, intervalo_min = $4,
                    confirma_sola = $5, plazo_cancelacion_h = $6, anticipacion_min = $7
             WHERE id = $1",
            m.barberia_id,
            a.nombre,
            a.whatsapp,
            corto(a.intervalo_min)?,
            a.confirma_sola,
            corto(a.plazo_cancelacion_h)?,
            corto(a.anticipacion_min)?
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?
        .rows_affected();
        if cambiadas == 0 {
            return Err(ErrorRepositorio("no se guardaron los ajustes".into()));
        }
        cerrar(tx, m, "ajustes_cambiados", m.barberia_id).await
    }
}
