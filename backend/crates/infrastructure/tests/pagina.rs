//! Repositorio de «Mi página» con PostgreSQL real y el rol de la API.

use application::*;
use domain::{Fecha, Rol};
use infrastructure::postgres::RepositorioPostgres;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use uuid::Uuid;

struct Base {
    dueno: PgPool,
    repo: RepositorioPostgres,
    ana: Miembro,
}

impl Base {
    async fn nueva(opciones: PgConnectOptions) -> Self {
        let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
        let barberia: Uuid = sqlx::query_scalar(
            "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
             VALUES ('el-corte', 'El Corte', 'America/Bogota', 'COP', current_date) RETURNING id",
        )
        .fetch_one(&dueno)
        .await
        .unwrap();
        let usuario: Uuid =
            sqlx::query_scalar("INSERT INTO usuario (correo) VALUES ('ana@b.co') RETURNING id")
                .fetch_one(&dueno)
                .await
                .unwrap();
        sqlx::query(
            "INSERT INTO membresia (barberia_id, correo, rol, usuario_id)
             VALUES ($1, 'ana@b.co', 'dueno', $2)",
        )
        .bind(barberia)
        .bind(usuario)
        .execute(&dueno)
        .await
        .unwrap();
        let api = PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
            .await
            .unwrap();
        Self {
            dueno,
            repo: RepositorioPostgres::new(api),
            ana: Miembro {
                usuario_id: usuario,
                barberia_id: barberia,
                rol: Rol::Dueno,
                hoy: Fecha::desde_dias(20_000),
                minuto: 0,
            },
        }
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn guarda_la_pagina_y_la_deja_auditada(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let base = Base::nueva(opciones).await;
    let datos = DatosPagina {
        descripcion: "Sin afán.".into(),
        mapa: Some("https://waze.com/ul".into()),
        redes: Redes {
            tiktok: Some("https://tiktok.com/@c".into()),
            ..Redes::default()
        },
        paleta: "caribe".into(),
        fondo: None,
        ..DatosPagina::default()
    };
    base.repo.guardar_pagina(&base.ana, &datos).await.unwrap();

    let logo = ImagenLocal::Logo;
    let antes = base
        .repo
        .cambiar_imagen(&base.ana, logo, Some("a.jpg"))
        .await;
    assert_eq!(antes.unwrap(), None);
    let antes = base.repo.cambiar_imagen(&base.ana, logo, None).await;
    assert_eq!(antes.unwrap().as_deref(), Some("a.jpg"));
    let portada = ImagenLocal::Portada;
    base.repo
        .cambiar_imagen(&base.ana, portada, Some("p.jpg"))
        .await
        .unwrap();

    let pagina = base.repo.pagina(&base.ana).await.unwrap();
    assert_eq!(pagina.datos.descripcion, "Sin afán.");
    assert_eq!(pagina.datos.paleta, "caribe");
    assert_eq!(
        pagina.datos.redes.tiktok.as_deref(),
        Some("https://tiktok.com/@c")
    );
    assert_eq!(
        (pagina.logo, pagina.portada.as_deref()),
        (None, Some("p.jpg"))
    );
    let anotadas: i64 = sqlx::query_scalar("SELECT count(*) FROM auditoria")
        .fetch_one(&base.dueno)
        .await
        .unwrap();
    assert_eq!(anotadas, 4);
}
