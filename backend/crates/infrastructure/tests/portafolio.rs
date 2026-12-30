//! Repositorio del portafolio con PostgreSQL real y el rol de la API.

use application::*;
use domain::{Fecha, RedVideo, Rol};
use infrastructure::postgres::RepositorioPostgres;
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use uuid::Uuid;

struct Base {
    dueno: PgPool,
    repo: RepositorioPostgres,
    ana: Miembro,
    barbero: Uuid,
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
        let sede: Uuid = sqlx::query_scalar(
            "INSERT INTO sede (barberia_id, nombre) VALUES ($1, 'P') RETURNING id",
        )
        .bind(barberia)
        .fetch_one(&dueno)
        .await
        .unwrap();
        let usuario: Uuid =
            sqlx::query_scalar("INSERT INTO usuario (correo) VALUES ('ana@b.co') RETURNING id")
                .fetch_one(&dueno)
                .await
                .unwrap();
        let barbero: Uuid = sqlx::query_scalar(
            "INSERT INTO barbero (barberia_id, sede_id, nombre, color)
             VALUES ($1, $2, 'Santi', 0) RETURNING id",
        )
        .bind(barberia)
        .bind(sede)
        .fetch_one(&dueno)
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
            barbero,
        }
    }

    async fn publicar(&self, medio: &Medio, portada: &str, confirma: bool) -> AltaPublicacion {
        self.repo
            .publicar(&self.ana, self.barbero, medio, portada, "texto", confirma)
            .await
            .unwrap()
    }

    async fn album(&self) -> Album {
        self.repo.album(&self.ana, self.barbero).await.unwrap()
    }

    async fn contar(&self, consulta: &str) -> i64 {
        sqlx::query_scalar(AssertSqlSafe(format!("SELECT count(*) FROM {consulta}")))
            .fetch_one(&self.dueno)
            .await
            .unwrap()
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn publica_lista_y_quita(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let b = Base::nueva(opciones).await;
    assert!(!b.album().await.permiso_confirmado);
    let video = Medio::Video {
        red: RedVideo::YouTube,
        enlace: "https://youtu.be/a".into(),
    };
    b.publicar(&Medio::Foto, "uno.jpg", true).await;
    b.publicar(&video, "dos.jpg", true).await;

    let album = b.album().await;
    assert!(album.permiso_confirmado);
    let portadas: Vec<_> = album.publicaciones.iter().map(|p| &p.portada).collect();
    assert_eq!(portadas, ["dos.jpg", "uno.jpg"]);
    assert_eq!(album.publicaciones[0].medio, video);
    assert_eq!(album.publicaciones[1].medio, Medio::Foto);
    assert_eq!(album.publicaciones[0].texto, "texto");
    assert_eq!(b.contar("permiso_imagen").await, 1);

    let id = album.publicaciones[0].id;
    let quitada = b.repo.quitar(&b.ana, b.barbero, id).await.unwrap();
    assert_eq!(quitada.as_deref(), Some("dos.jpg"));
    assert_eq!(b.repo.quitar(&b.ana, b.barbero, id).await.unwrap(), None);
    for (accion, veces) in [
        ("publicacion_creada", 2),
        ("publicacion_quitada", 1),
        ("permiso_imagen_confirmado", 1),
    ] {
        let consulta = format!("auditoria WHERE accion = '{accion}'");
        assert_eq!(b.contar(&consulta).await, veces, "{accion}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn no_entra_la_31_ni_a_la_vez(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let b = Base::nueva(opciones).await;
    for _ in 0..29 {
        assert_eq!(
            b.publicar(&Medio::Foto, "a.jpg", false).await,
            AltaPublicacion::Hecha
        );
    }
    let (uno, otro) = tokio::join!(
        b.publicar(&Medio::Foto, "b.jpg", false),
        b.publicar(&Medio::Foto, "c.jpg", false),
    );
    assert!(uno != otro, "{uno:?} {otro:?}");
    assert_eq!(b.contar("publicacion").await, 30);
}
