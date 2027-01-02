use application::{
    Album, AltaPublicacion, ErrorRepositorio, Medio, Miembro, Publicacion, RepositorioPortafolio,
    Reproductor,
};
use async_trait::async_trait;
use domain::{MAX_PUBLICACIONES, RedVideo};
use uuid::Uuid;

use super::admin::auditar;
use super::catalogo::{abrir, cerrar};
use super::{RepositorioPostgres, fallo};

/// Lo que dice la base de una publicación.
pub(super) fn medio(
    red: Option<String>,
    enlace: Option<String>,
    reproductor: Option<String>,
    es_archivo: bool,
) -> Result<Medio, ErrorRepositorio> {
    match (red, enlace) {
        (None, None) => Ok(Medio::Foto),
        (Some(red), Some(enlace)) if red == "web" => Ok(Medio::Web {
            enlace,
            reproductor: reproductor.map(|r| match es_archivo {
                true => Reproductor::Archivo(r),
                false => Reproductor::Marco(r),
            }),
        }),
        (Some(red), Some(enlace)) => Ok(Medio::Video {
            red: RedVideo::desde_codigo(&red)
                .ok_or_else(|| ErrorRepositorio(format!("red desconocida: {red}")))?,
            enlace,
        }),
        _ => Err(ErrorRepositorio("publicación incompleta".into())),
    }
}

#[async_trait]
impl RepositorioPortafolio for RepositorioPostgres {
    async fn album(&self, m: &Miembro, barbero: Uuid) -> Result<Album, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let filas = sqlx::query!(
            "SELECT id, red, enlace, reproductor, es_archivo, portada, texto FROM publicacion
             WHERE barberia_id = $1 AND barbero_id = $2
             ORDER BY creado_en DESC, id",
            m.barberia_id,
            barbero
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        let permiso = sqlx::query!(
            r#"SELECT EXISTS (SELECT 1 FROM permiso_imagen
                              WHERE barberia_id = $1 AND usuario_id = $2) AS "confirmado!""#,
            m.barberia_id,
            m.usuario_id
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        let publicaciones = filas
            .into_iter()
            .map(|f| {
                Ok(Publicacion {
                    id: f.id,
                    medio: medio(f.red, f.enlace, f.reproductor, f.es_archivo)?,
                    portada: f.portada,
                    texto: f.texto,
                })
            })
            .collect::<Result<_, ErrorRepositorio>>()?;
        Ok(Album {
            publicaciones,
            permiso_confirmado: permiso.confirmado,
        })
    }

    async fn publicar(
        &self,
        m: &Miembro,
        barbero: Uuid,
        medio: &Medio,
        portada: &str,
        texto: &str,
        confirma: bool,
    ) -> Result<AltaPublicacion, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        // Dos subidas a la vez esperan turno para que no entre la 31.
        sqlx::query!(
            r#"SELECT pg_advisory_xact_lock(hashtextextended($1, 12))::text AS "hecho""#,
            format!("portafolio:{barbero}")
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        let hay = sqlx::query!(
            r#"SELECT count(*) AS "total!" FROM publicacion
               WHERE barberia_id = $1 AND barbero_id = $2"#,
            m.barberia_id,
            barbero
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?
        .total;
        if usize::try_from(hay).is_ok_and(|hay| hay >= MAX_PUBLICACIONES) {
            return Ok(AltaPublicacion::Lleno);
        }
        if confirma {
            let nuevo = sqlx::query!(
                "INSERT INTO permiso_imagen (barberia_id, usuario_id) VALUES ($1, $2)
                 ON CONFLICT DO NOTHING",
                m.barberia_id,
                m.usuario_id
            )
            .execute(&mut *tx)
            .await
            .map_err(fallo)?;
            if nuevo.rows_affected() > 0 {
                auditar(
                    &mut tx,
                    m.barberia_id,
                    m.usuario_id,
                    "permiso_imagen_confirmado",
                    "{}".into(),
                )
                .await?;
            }
        }
        let (tipo, red, enlace, reproductor, es_archivo) = match medio {
            Medio::Foto => ("foto", None, None, None, false),
            Medio::Video { red, enlace } => {
                let red = Some(red.codigo());
                ("video", red, Some(enlace.as_str()), None, false)
            }
            Medio::Web {
                enlace,
                reproductor,
            } => {
                let (direccion, archivo) = match reproductor {
                    Some(Reproductor::Archivo(r)) => (Some(r.as_str()), true),
                    Some(Reproductor::Marco(r)) => (Some(r.as_str()), false),
                    None => (None, false),
                };
                let enlace = Some(enlace.as_str());
                ("video", Some("web"), enlace, direccion, archivo)
            }
        };
        let id = sqlx::query!(
            "INSERT INTO publicacion (barberia_id, barbero_id, tipo, red, enlace, portada, texto,
                                      reproductor, es_archivo, creado_en)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, clock_timestamp())
             RETURNING id",
            m.barberia_id,
            barbero,
            tipo,
            red,
            enlace,
            portada,
            texto,
            reproductor,
            es_archivo
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?
        .id;
        cerrar(tx, m, "publicacion_creada", id).await?;
        Ok(AltaPublicacion::Hecha)
    }

    async fn quitar(
        &self,
        m: &Miembro,
        barbero: Uuid,
        publicacion: Uuid,
    ) -> Result<Option<String>, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let fila = sqlx::query!(
            "DELETE FROM publicacion WHERE barberia_id = $1 AND barbero_id = $2 AND id = $3
             RETURNING portada",
            m.barberia_id,
            barbero,
            publicacion
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        let Some(fila) = fila else {
            return Ok(None);
        };
        cerrar(tx, m, "publicacion_quitada", publicacion).await?;
        Ok(Some(fila.portada))
    }
}
