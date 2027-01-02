use std::time::Duration;

use application::{
    BarberiaDeUsuario, ErrorRepositorio, IdentidadExterna, Membresia, RepositorioIdentidad, Usuario,
};
use async_trait::async_trait;
use domain::{Fecha, Rol};
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

mod admin;
mod agenda;
mod avisos;
mod avisos_equipo;
mod borrados;
mod caja;
mod calificaciones;
mod catalogo;
mod clientes;
mod corte;
mod cuentas;
mod enlace;
mod errores_navegador;
mod espera;
mod fidelidad;
mod fidelidad_publica;
mod invitar;
mod negocio;
mod pagina;
mod permisos;
mod portafolio;
mod premios;
mod publico;
mod registro;
mod reportes;
mod volver;

pub use borrados::aplicar_borrado;
pub use publico::RepositorioPublico;

/// No conecta hasta la primera consulta, para que `/v1/salud` no dependa de la base.
pub fn conectar(url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(5))
        .connect_lazy(url)
}

fn fallo(error: sqlx::Error) -> ErrorRepositorio {
    ErrorRepositorio(error.to_string())
}

fn leer_rol(codigo: &str) -> Result<Rol, ErrorRepositorio> {
    Rol::desde_codigo(codigo).ok_or_else(|| ErrorRepositorio(format!("rol desconocido: {codigo}")))
}

/// Fija un valor del contexto de RLS solo durante la transacción.
async fn fijar(
    tx: &mut Transaction<'_, Postgres>,
    nombre: &str,
    valor: &str,
) -> Result<(), ErrorRepositorio> {
    sqlx::query!("SELECT set_config($1, $2, true)", nombre, valor)
        .fetch_one(&mut **tx)
        .await
        .map_err(fallo)?;
    Ok(())
}

pub struct RepositorioPostgres(PgPool);

impl RepositorioPostgres {
    pub fn new(pool: PgPool) -> Self {
        Self(pool)
    }
}

#[async_trait]
impl RepositorioIdentidad for RepositorioPostgres {
    async fn conocido(&self, correo: &str) -> Result<bool, ErrorRepositorio> {
        let mut tx = self.0.begin().await.map_err(fallo)?;
        fijar(&mut tx, "app.correo", correo).await?;
        let fila = sqlx::query!(
            r#"SELECT (EXISTS (SELECT 1 FROM usuario WHERE correo = $1)
                   OR EXISTS (SELECT 1 FROM membresia WHERE correo = $1)) AS "conocido!""#,
            correo
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(fila.conocido)
    }

    async fn registrar(&self, i: &IdentidadExterna) -> Result<Usuario, ErrorRepositorio> {
        let mut tx = self.0.begin().await.map_err(fallo)?;
        fijar(&mut tx, "app.correo", &i.correo).await?;
        let u = sqlx::query!(
            "INSERT INTO usuario (correo, firebase_uid, nombre) VALUES ($1, $2, $3)
             ON CONFLICT (correo) DO UPDATE SET
               firebase_uid = EXCLUDED.firebase_uid,
               nombre = coalesce(nullif(usuario.nombre, ''), EXCLUDED.nombre)
             RETURNING id, correo, nombre, es_superadmin",
            i.correo,
            i.uid,
            i.nombre
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        fijar(&mut tx, "app.usuario_id", &u.id.to_string()).await?;
        let activadas = sqlx::query!(
            "UPDATE membresia SET usuario_id = $1
             WHERE correo = $2 AND usuario_id IS DISTINCT FROM $1
             RETURNING barberia_id",
            u.id,
            i.correo
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        for activada in activadas {
            sqlx::query!(
                "INSERT INTO auditoria (barberia_id, usuario_id, accion)
                 VALUES ($1, $2, 'acceso_activado')",
                activada.barberia_id,
                u.id
            )
            .execute(&mut *tx)
            .await
            .map_err(fallo)?;
        }
        tx.commit().await.map_err(fallo)?;
        Ok(Usuario {
            id: u.id,
            correo: u.correo,
            nombre: u.nombre,
            es_superadmin: u.es_superadmin,
        })
    }

    async fn membresias(&self, usuario: Uuid) -> Result<Vec<Membresia>, ErrorRepositorio> {
        let mut tx = self.0.begin().await.map_err(fallo)?;
        fijar(&mut tx, "app.usuario_id", &usuario.to_string()).await?;
        let filas = sqlx::query!(
            "SELECT b.id, b.slug, b.nombre, m.rol
             FROM membresia m JOIN barberia b ON b.id = m.barberia_id
             WHERE m.usuario_id = $1
             ORDER BY b.nombre",
            usuario
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        filas
            .into_iter()
            .map(|f| {
                Ok(Membresia {
                    barberia_id: f.id,
                    slug: f.slug,
                    nombre: f.nombre,
                    rol: leer_rol(&f.rol)?,
                })
            })
            .collect()
    }

    async fn barberia_de(
        &self,
        usuario: Uuid,
        barberia: Uuid,
    ) -> Result<Option<BarberiaDeUsuario>, ErrorRepositorio> {
        let mut tx = self.0.begin().await.map_err(fallo)?;
        fijar(&mut tx, "app.usuario_id", &usuario.to_string()).await?;
        fijar(&mut tx, "app.barberia_id", &barberia.to_string()).await?;
        let fila = sqlx::query!(
            r#"SELECT b.id, b.slug, b.nombre, b.zona_horaria, b.moneda,
                      (b.paga_hasta - DATE '1970-01-01') AS "paga_hasta_dias!",
                      (b.suspendida_en IS NOT NULL) AS "suspendida!", b.en_prueba,
                      (b.pidio_premium_en IS NOT NULL) AS "pidio_premium!", m.rol
               FROM membresia m JOIN barberia b ON b.id = m.barberia_id
               WHERE m.usuario_id = $1 AND b.id = $2"#,
            usuario,
            barberia
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        fila.map(|f| {
            Ok(BarberiaDeUsuario {
                id: f.id,
                slug: f.slug,
                nombre: f.nombre,
                zona_horaria: f.zona_horaria,
                moneda: f.moneda,
                paga_hasta: Fecha::desde_dias(f.paga_hasta_dias),
                suspendida: f.suspendida,
                en_prueba: f.en_prueba,
                pidio_premium: f.pidio_premium,
                rol: leer_rol(&f.rol)?,
            })
        })
        .transpose()
    }
}

/// Se ejecuta con el dueño de las tablas, desde el comando `parce`.
pub async fn agregar_superadmin(pool: &PgPool, correo: &str) -> Result<(), ErrorRepositorio> {
    let correo = correo.trim().to_lowercase();
    let mut tx = pool.begin().await.map_err(fallo)?;
    let u = sqlx::query!(
        "INSERT INTO usuario (correo, es_superadmin) VALUES ($1, true)
         ON CONFLICT (correo) DO UPDATE SET es_superadmin = true
         RETURNING id",
        correo
    )
    .fetch_one(&mut *tx)
    .await
    .map_err(fallo)?;
    sqlx::query!(
        "INSERT INTO auditoria (usuario_id, accion) VALUES ($1, 'superadmin_agregado')",
        u.id
    )
    .execute(&mut *tx)
    .await
    .map_err(fallo)?;
    tx.commit().await.map_err(fallo)
}
