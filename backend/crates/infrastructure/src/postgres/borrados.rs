use application::ErrorRepositorio;
use sqlx::postgres::PgPool;
use uuid::Uuid;

use super::fallo;

/// Repite el borrado sobre una copia restaurada. Con el rol dueño de las tablas; sin el
/// candado ni la comprobación de citas por venir de `anonimizar_cliente`, porque el
/// borrado ya ocurrió. `false` si la ficha no estaba.
pub async fn aplicar_borrado(
    dueno: &PgPool,
    barberia: Uuid,
    cliente: Uuid,
) -> Result<bool, ErrorRepositorio> {
    let mut tx = dueno.begin().await.map_err(fallo)?;
    sqlx::query!(
        "UPDATE cita SET nombre = 'Cliente eliminado', apellido = '', nota = '',
             cliente_id = NULL, anonimizada_en = now()
         WHERE barberia_id = $1 AND cliente_id = $2",
        barberia,
        cliente
    )
    .execute(&mut *tx)
    .await
    .map_err(fallo)?;
    let ficha = sqlx::query!(
        "DELETE FROM cliente WHERE barberia_id = $1 AND id = $2",
        barberia,
        cliente
    )
    .execute(&mut *tx)
    .await
    .map_err(fallo)?;
    tx.commit().await.map_err(fallo)?;
    Ok(ficha.rows_affected() > 0)
}
