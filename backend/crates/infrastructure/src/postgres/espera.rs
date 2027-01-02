//! La lista de espera del equipo: las políticas deciden qué alcanza cada quien.

use application::{EnEspera, ErrorRepositorio, Miembro};
use domain::Fecha;
use uuid::Uuid;

use super::catalogo::{abrir, cerrar};
use super::{RepositorioPostgres, fallo};

pub(super) async fn lista(
    repositorio: &RepositorioPostgres,
    m: &Miembro,
    fecha: Fecha,
) -> Result<Vec<EnEspera>, ErrorRepositorio> {
    let mut tx = abrir(repositorio, m).await?;
    sqlx::query!("SELECT borrar_espera_pasada()::text AS _hecho")
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
    let filas = sqlx::query!(
        r#"SELECT e.id, e.nombre, e.celular, b.nombre AS "barbero?",
               coalesce((SELECT string_agg(s.nombre, ' + ' ORDER BY p.orden)
                         FROM unnest(e.servicios) WITH ORDINALITY p (id, orden)
                         JOIN servicio s ON s.id = p.id), '') AS "servicio!"
           FROM espera e LEFT JOIN barbero b ON b.id = e.barbero_id
           WHERE e.barberia_id = $1 AND e.fecha = $2::text::date
           ORDER BY e.creada_en, e.id"#,
        m.barberia_id,
        fecha.to_string()
    )
    .fetch_all(&mut *tx)
    .await
    .map_err(fallo)?;
    tx.commit().await.map_err(fallo)?;
    Ok(filas
        .into_iter()
        .map(|f| EnEspera {
            id: f.id,
            nombre: f.nombre,
            celular: Some(f.celular),
            servicio: f.servicio,
            barbero: f.barbero,
        })
        .collect())
}

pub(super) async fn quitar(
    repositorio: &RepositorioPostgres,
    m: &Miembro,
    id: Uuid,
) -> Result<bool, ErrorRepositorio> {
    let mut tx = abrir(repositorio, m).await?;
    let quitada = sqlx::query!(
        "DELETE FROM espera WHERE barberia_id = $1 AND id = $2",
        m.barberia_id,
        id
    )
    .execute(&mut *tx)
    .await
    .map_err(fallo)?;
    if quitada.rows_affected() == 0 {
        return Ok(false);
    }
    cerrar(tx, m, "espera_quitada", id).await?;
    Ok(true)
}
