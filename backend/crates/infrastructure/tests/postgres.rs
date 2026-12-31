//! Necesita PostgreSQL y `DATABASE_URL` del dueño de las tablas.

use application::{IdentidadExterna, RepositorioIdentidad};
use domain::Rol;
use infrastructure::postgres::{RepositorioPostgres, agregar_superadmin};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use uuid::Uuid;

/// Conexión con el rol de la API, sujeto a RLS.
async fn como_api(opciones: PgConnectOptions) -> PgPool {
    PgPoolOptions::new()
        .max_connections(2)
        .connect_with(opciones.username("parce_app").password("parce_app_local"))
        .await
        .unwrap()
}

async fn barberia_con_invitacion(dueno: &PgPool, slug: &str, correo: &str) -> Uuid {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
         VALUES ($1, $1, 'America/Bogota', 'COP', current_date) RETURNING id",
    )
    .bind(slug)
    .fetch_one(dueno)
    .await
    .unwrap();
    sqlx::query("INSERT INTO membresia (barberia_id, correo, rol) VALUES ($1, $2, 'dueno')")
        .bind(id)
        .bind(correo)
        .execute(dueno)
        .await
        .unwrap();
    id
}

fn identidad(correo: &str) -> IdentidadExterna {
    IdentidadExterna {
        uid: format!("uid-{correo}"),
        correo: correo.into(),
        nombre: "Ana".into(),
        correo_verificado: true,
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn activa_la_invitacion_y_no_deja_ver_otra_barberia(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let mia = barberia_con_invitacion(&dueno, "la-mia", "ana@correo.com").await;
    let ajena = barberia_con_invitacion(&dueno, "la-ajena", "luis@correo.com").await;
    let repo = RepositorioPostgres::new(como_api(opciones).await);

    assert!(repo.conocido("ana@correo.com").await.unwrap());
    assert!(!repo.conocido("nadie@correo.com").await.unwrap());

    let ana = repo.registrar(&identidad("ana@correo.com")).await.unwrap();
    repo.registrar(&identidad("ana@correo.com")).await.unwrap();

    let membresias = repo.membresias(ana.id).await.unwrap();
    assert_eq!(membresias.len(), 1);
    assert_eq!(
        (membresias[0].barberia_id, membresias[0].rol),
        (mia, Rol::Dueno)
    );
    assert!(repo.barberia_de(ana.id, mia).await.unwrap().is_some());
    assert!(repo.barberia_de(ana.id, ajena).await.unwrap().is_none());

    let auditadas: i64 = sqlx::query_scalar("SELECT count(*) FROM auditoria")
        .fetch_one(&dueno)
        .await
        .unwrap();
    assert_eq!(auditadas, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn sin_contexto_no_se_ve_nada_y_la_api_no_crea_superadmins(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    barberia_con_invitacion(&dueno, "la-mia", "ana@correo.com").await;
    agregar_superadmin(&dueno, " Jefe@Correo.com ")
        .await
        .unwrap();
    let api = como_api(opciones).await;

    for consulta in [
        "SELECT count(*) FROM usuario",
        "SELECT count(*) FROM barberia",
        "SELECT count(*) FROM membresia",
    ] {
        let filas: i64 = sqlx::query_scalar(consulta).fetch_one(&api).await.unwrap();
        assert_eq!(filas, 0, "{consulta}");
    }

    let ascenso = sqlx::query("UPDATE usuario SET es_superadmin = true")
        .execute(&api)
        .await;
    assert!(ascenso.is_err());

    let jefe = RepositorioPostgres::new(api)
        .registrar(&identidad("jefe@correo.com"))
        .await
        .unwrap();
    assert!(jefe.es_superadmin);
}
