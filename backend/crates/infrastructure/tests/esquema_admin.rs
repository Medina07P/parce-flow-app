//! RLS y permisos de las tablas de administración, con el rol de la API.

use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection, Executor, PgConnection};
use uuid::Uuid;

/// Ejecuta una sentencia como la API, dentro de una transacción que se descarta.
async fn como_api(
    conexion: &mut PgConnection,
    superadmin: bool,
    sentencia: String,
) -> Result<u64, sqlx::Error> {
    let mut tx = conexion.begin().await?;
    if superadmin {
        tx.execute("SELECT set_config('app.superadmin', 'si', true)")
            .await?;
    }
    let filas = sqlx::raw_sql(AssertSqlSafe(sentencia))
        .execute(&mut *tx)
        .await?
        .rows_affected();
    tx.rollback().await?;
    Ok(filas)
}

#[sqlx::test(migrations = "../../migrations")]
async fn solo_el_superadmin_escribe_y_los_pagos_no_se_tocan(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
         VALUES ('el-corte', 'El Corte', 'America/Bogota', 'COP', current_date) RETURNING id",
    )
    .fetch_one(&dueno)
    .await
    .unwrap();
    sqlx::query("INSERT INTO membresia (barberia_id, correo, rol) VALUES ($1, 'a@b.co', 'dueno')")
        .bind(id)
        .execute(&dueno)
        .await
        .unwrap();
    let usuario: Uuid =
        sqlx::query_scalar("INSERT INTO usuario (correo) VALUES ('jefe@b.co') RETURNING id")
            .fetch_one(&dueno)
            .await
            .unwrap();
    let mut api =
        PgConnection::connect_with(&opciones.username("parce_app").password("parce_app_local"))
            .await
            .unwrap();

    let altas = [
        "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
         VALUES ('otra', 'Otra', 'America/Bogota', 'COP', current_date)"
            .to_owned(),
        format!("INSERT INTO sede (barberia_id, nombre) VALUES ('{id}', 'Principal')"),
        format!(
            "INSERT INTO pago (barberia_id, clave, fecha, valor, moneda, medio, paga_hasta, registrado_por)
             VALUES ('{id}', gen_random_uuid(), current_date, 40000, 'COP', 'nequi', current_date, '{usuario}')"
        ),
        format!("INSERT INTO membresia (barberia_id, correo, rol) VALUES ('{id}', 'c@b.co', 'dueno')"),
    ];
    for alta in altas {
        assert!(
            como_api(&mut api, false, alta.clone()).await.is_err(),
            "{alta}"
        );
        assert_eq!(como_api(&mut api, true, alta).await.unwrap(), 1);
    }

    for cambio in [
        "DELETE FROM membresia",
        "UPDATE barberia SET suspendida_en = now()",
    ] {
        assert_eq!(como_api(&mut api, false, cambio.into()).await.unwrap(), 0);
        assert_eq!(como_api(&mut api, true, cambio.into()).await.unwrap(), 1);
    }
    for prohibido in [
        "UPDATE pago SET valor = 1",
        "DELETE FROM pago",
        "UPDATE barberia SET slug = 'x'",
    ] {
        assert!(como_api(&mut api, true, prohibido.into()).await.is_err());
    }
}
