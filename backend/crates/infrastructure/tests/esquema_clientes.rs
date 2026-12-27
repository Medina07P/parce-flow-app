//! Migración 0009: la nota y el borrado de un cliente. PostgreSQL real.

use sqlx::postgres::{PgConnectOptions, PgConnection, PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection};
use uuid::Uuid;

async fn id(base: &PgPool, sentencia: String) -> Uuid {
    sqlx::query_scalar(AssertSqlSafe(sentencia))
        .fetch_one(base)
        .await
        .unwrap()
}

/// Una barbería con un cliente que tiene una cita en `cuando`.
async fn sembrar(dueno: &PgPool, cuando: &str) -> (Uuid, Uuid) {
    let barberia = id(
        dueno,
        "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
         VALUES ('el-corte', 'El Corte', 'America/Bogota', 'COP', current_date) RETURNING id"
            .into(),
    )
    .await;
    let sede = id(
        dueno,
        format!("INSERT INTO sede (barberia_id, nombre) VALUES ('{barberia}', 'P') RETURNING id"),
    )
    .await;
    let servicio = id(
        dueno,
        format!(
            "INSERT INTO servicio (barberia_id, nombre, duracion_min, precio)
             VALUES ('{barberia}', 'Corte', 30, 20000) RETURNING id"
        ),
    )
    .await;
    let barbero = id(
        dueno,
        format!(
            "INSERT INTO barbero (barberia_id, sede_id, nombre, color)
             VALUES ('{barberia}', '{sede}', 'Santiago', 0) RETURNING id"
        ),
    )
    .await;
    let cliente = id(
        dueno,
        format!(
            "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
             VALUES ('{barberia}', 'Camila', 'Rojas', '+573001234567') RETURNING id"
        ),
    )
    .await;
    id(
        dueno,
        format!(
            "INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo, estado,
                 precio, duracion_min, nombre, apellido, nota, clave, autorizacion_version)
             VALUES ('{barberia}', '{barbero}', '{servicio}', '{cliente}',
                 tstzrange('{cuando} 10:00-05', '{cuando} 10:30-05'), 'confirmada',
                 20000, 30, 'Camila', 'Rojas', 'Sin máquina', gen_random_uuid(), 'v')
             RETURNING id"
        ),
    )
    .await;
    (barberia, cliente)
}

async fn anonimizar(
    opciones: &PgConnectOptions,
    barberia: Uuid,
    cliente: Uuid,
    dueno: &str,
) -> String {
    let app = opciones
        .clone()
        .username("parce_app")
        .password("parce_app_local");
    let mut conexion = PgConnection::connect_with(&app).await.unwrap();
    let mut tx = conexion.begin().await.unwrap();
    sqlx::query(
        "SELECT set_config('app.barberia_id', $1, true), set_config('app.dueno', $2, true)",
    )
    .bind(barberia.to_string())
    .bind(dueno)
    .execute(&mut *tx)
    .await
    .unwrap();
    let resultado = sqlx::query_scalar("SELECT anonimizar_cliente($1)")
        .bind(cliente)
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    resultado
}

#[sqlx::test(migrations = "../../migrations")]
async fn borra_los_datos_y_deja_la_cita(_: PgPoolOptions, opciones: PgConnectOptions) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let (barberia, cliente) = sembrar(&dueno, "2020-01-06").await;

    assert_eq!(
        anonimizar(&opciones, barberia, cliente, "").await,
        "no_existe"
    );
    assert_eq!(
        anonimizar(&opciones, Uuid::new_v4(), cliente, "si").await,
        "no_existe"
    );
    assert_eq!(
        anonimizar(&opciones, barberia, cliente, "si").await,
        "hecho"
    );

    let fichas: i64 = sqlx::query_scalar("SELECT count(*) FROM cliente")
        .fetch_one(&dueno)
        .await
        .unwrap();
    assert_eq!(fichas, 0);
    let cita: (String, String, String, Option<Uuid>, i64, bool) = sqlx::query_as(
        "SELECT nombre, apellido, nota, cliente_id, precio, anonimizada_en IS NOT NULL FROM cita",
    )
    .fetch_one(&dueno)
    .await
    .unwrap();
    assert_eq!(
        cita,
        (
            "Cliente eliminado".into(),
            String::new(),
            String::new(),
            None,
            20000,
            true
        )
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn con_una_cita_por_venir_no_borra(_: PgPoolOptions, opciones: PgConnectOptions) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let (barberia, cliente) = sembrar(&dueno, "2099-01-05").await;

    assert_eq!(
        anonimizar(&opciones, barberia, cliente, "si").await,
        "con_citas"
    );

    let nombre: String = sqlx::query_scalar("SELECT nombre FROM cita")
        .fetch_one(&dueno)
        .await
        .unwrap();
    assert_eq!(nombre, "Camila");
}

/// Agendar con el celular de quien se está borrando espera el candado y crea otra ficha.
#[sqlx::test(migrations = "../../migrations")]
async fn agendar_mientras_se_borra_espera(_: PgPoolOptions, opciones: PgConnectOptions) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let (barberia, cliente) = sembrar(&dueno, "2020-01-06").await;
    let app = PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
        .await
        .unwrap();
    let sesion =
        "SELECT set_config('app.barberia_id', $1, true), set_config('app.dueno', 'si', true)";

    let mut borrando = app.begin().await.unwrap();
    sqlx::query(sesion)
        .bind(barberia.to_string())
        .execute(&mut *borrando)
        .await
        .unwrap();
    sqlx::query("SELECT anonimizar_cliente($1)")
        .bind(cliente)
        .execute(&mut *borrando)
        .await
        .unwrap();

    let agendando = tokio::spawn(async move {
        let mut tx = app.begin().await.unwrap();
        sqlx::query(sesion)
            .bind(barberia.to_string())
            .execute(&mut *tx)
            .await
            .unwrap();
        let ficha: Uuid =
            sqlx::query_scalar("SELECT ficha_de_celular('Camila', 'Rojas', '+573001234567')")
                .fetch_one(&mut *tx)
                .await
                .unwrap();
        tx.commit().await.unwrap();
        ficha
    });
    // Cada consulta cede el turno a la otra tarea, hasta que queda esperando.
    let mut esperando = 0_i64;
    for _ in 0..2000 {
        esperando = sqlx::query_scalar(
            "SELECT count(*) FROM pg_locks WHERE locktype = 'advisory' AND NOT granted
               AND database = (SELECT oid FROM pg_database WHERE datname = current_database())",
        )
        .fetch_one(&dueno)
        .await
        .unwrap();
        if esperando > 0 {
            break;
        }
    }
    assert_eq!(esperando, 1);
    borrando.commit().await.unwrap();

    assert_ne!(agendando.await.unwrap(), cliente);
}
