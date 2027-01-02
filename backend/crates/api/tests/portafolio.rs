//! El portafolio de punta a punta, con PostgreSQL real y los roles de la API y público.

use std::path::PathBuf;
use std::sync::Arc;

use application::{
    Catalogo, Enlaces, IdentidadExterna, Identidades, ObtenedorDePortadas, Portafolio, Reservas,
    TokenInvalido, VerificadorHumano, VerificadorIdentidad,
};
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use domain::RedVideo;
use http_body_util::BodyExt;
use infrastructure::disco::AlmacenEnDisco;
use infrastructure::enlace::FirmaHmac;
use infrastructure::postgres::{RepositorioPostgres, RepositorioPublico};
use infrastructure::reloj::RelojSistema;
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use tower::ServiceExt;
use uuid::Uuid;

const ANA: &str = "ana@b.co";
const LUIS: &str = "luis@b.co";
const SANTI: &str = "santi@b.co";
const JPEG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 1, 2, 3];
const TIKTOK: &str = "https://www.tiktok.com/@santi/video/1";

struct Verificador;

#[async_trait]
impl VerificadorIdentidad for Verificador {
    async fn verificar(&self, token: &str) -> Result<IdentidadExterna, TokenInvalido> {
        Ok(IdentidadExterna {
            uid: token.into(),
            correo: token.into(),
            nombre: String::new(),
            correo_verificado: true,
        })
    }
}

struct Humano;

#[async_trait]
impl VerificadorHumano for Humano {
    async fn verificar(&self, _: &str, _: &str) -> bool {
        true
    }
}

/// YouTube y TikTok entregan la portada; Instagram, no.
struct Portadas;

#[async_trait]
impl ObtenedorDePortadas for Portadas {
    async fn portada(&self, red: RedVideo, _: &str) -> Option<Vec<u8>> {
        (red != RedVideo::Instagram).then(|| JPEG.to_vec())
    }
}

async fn id(pool: &PgPool, sentencia: String) -> Uuid {
    sqlx::query_scalar(AssertSqlSafe(sentencia))
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Una barbería con su dueño y un barbero llamado Santi, con horario.
async fn sembrar(pool: &PgPool, slug: &str, dueno: &str) -> (Uuid, Uuid, Uuid) {
    let barberia = id(
        pool,
        format!(
            "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
             VALUES ('{slug}', '{slug}', 'America/Bogota', 'COP', current_date + 7) RETURNING id"
        ),
    )
    .await;
    let sede = id(
        pool,
        format!("INSERT INTO sede (barberia_id, nombre) VALUES ('{barberia}', 'P') RETURNING id"),
    )
    .await;
    sqlx::raw_sql(AssertSqlSafe(format!(
        "INSERT INTO membresia (barberia_id, correo, rol) VALUES ('{barberia}', '{dueno}', 'dueno')"
    )))
    .execute(pool)
    .await
    .unwrap();
    let barbero = id(
        pool,
        format!(
            "INSERT INTO barbero (barberia_id, sede_id, nombre, color)
             VALUES ('{barberia}', '{sede}', 'Santi', 0) RETURNING id"
        ),
    )
    .await;
    sqlx::raw_sql(AssertSqlSafe(format!(
        "INSERT INTO jornada (barberia_id, barbero_id, dia, entrada, salida)
         SELECT '{barberia}', '{barbero}', d, 540, 1080 FROM generate_series(0, 6) d"
    )))
    .execute(pool)
    .await
    .unwrap();
    (barberia, sede, barbero)
}

struct Prueba {
    app: Router,
    pool: PgPool,
    carpeta: PathBuf,
    /// Ruta del portafolio de Santi.
    santi: String,
    /// La de un compañero sin acceso.
    mateo: String,
    santi_id: Uuid,
    barberia: Uuid,
}

async fn preparar(opciones: PgConnectOptions) -> Prueba {
    let pool = PgPool::connect_with(opciones.clone()).await.unwrap();
    let (barberia, sede, santi) = sembrar(&pool, "el-corte", ANA).await;
    sembrar(&pool, "la-otra", LUIS).await;
    let cuenta = id(
        &pool,
        format!(
            "INSERT INTO membresia (barberia_id, correo, rol)
             VALUES ('{barberia}', '{SANTI}', 'barbero') RETURNING id"
        ),
    )
    .await;
    sqlx::raw_sql(AssertSqlSafe(format!(
        "UPDATE barbero SET membresia_id = '{cuenta}' WHERE id = '{santi}'"
    )))
    .execute(&pool)
    .await
    .unwrap();
    let mateo = id(
        &pool,
        format!(
            "INSERT INTO barbero (barberia_id, sede_id, nombre, color)
             VALUES ('{barberia}', '{sede}', 'Mateo', 1) RETURNING id"
        ),
    )
    .await;
    let conectar = |rol: &str| {
        let opciones = opciones
            .clone()
            .username(rol)
            .password(&format!("{rol}_local"));
        async { PgPool::connect_with(opciones).await.unwrap() }
    };
    let api = conectar("parce_app").await;
    let identidades = Arc::new(Identidades::new(
        Arc::new(Verificador),
        Arc::new(RepositorioPostgres::new(api.clone())),
        Arc::new(RelojSistema),
    ));
    let carpeta = std::env::temp_dir().join(format!("parce-portafolio-{}", Uuid::new_v4()));
    let catalogo = Arc::new(Catalogo::new(
        identidades,
        Arc::new(RepositorioPostgres::new(api.clone())),
        Arc::new(AlmacenEnDisco::new(carpeta.clone())),
    ));
    let portafolio = Portafolio::new(
        catalogo,
        Arc::new(RepositorioPostgres::new(api)),
        Arc::new(Portadas),
    );
    let publico = Arc::new(RepositorioPublico::new(conectar("parce_publico").await));
    let reservas = Reservas::new(publico.clone(), Arc::new(Humano), Arc::new(RelojSistema));
    let enlaces = Enlaces::new(
        publico,
        Arc::new(FirmaHmac::new("secreto-de-prueba-de-32-caracteres!!").unwrap()),
        Arc::new(RelojSistema),
    );
    let app = api::portafolio(Arc::new(portafolio)).merge(api::publico(
        Arc::new(reservas),
        Arc::new(enlaces),
        None,
    ));
    let ruta = |barbero: Uuid| format!("/v1/barberias/{barberia}/barberos/{barbero}/portafolio");
    Prueba {
        app,
        pool,
        carpeta,
        santi: ruta(santi),
        mateo: ruta(mateo),
        santi_id: santi,
        barberia,
    }
}

async fn responder(app: &Router, peticion: Request<Body>) -> (StatusCode, Value) {
    let respuesta = app.clone().oneshot(peticion).await.unwrap();
    let estado = respuesta.status();
    let cuerpo = respuesta.into_body().collect().await.unwrap().to_bytes();
    (
        estado,
        serde_json::from_slice(&cuerpo).unwrap_or(Value::Null),
    )
}

async fn pedir(app: &Router, metodo: Method, ruta: &str, token: &str) -> (StatusCode, Value) {
    let mut peticion = Request::builder().method(metodo).uri(ruta);
    if !token.is_empty() {
        peticion = peticion.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    responder(app, peticion.body(Body::empty()).unwrap()).await
}

/// Envía el formulario como lo hace el navegador.
async fn publicar(
    app: &Router,
    ruta: &str,
    token: &str,
    campos: &[(&str, &str)],
    imagen: Option<&[u8]>,
) -> (StatusCode, Value) {
    let mut cuerpo = Vec::new();
    for (nombre, valor) in campos {
        cuerpo.extend_from_slice(
            format!(
                "--corte\r\nContent-Disposition: form-data; name=\"{nombre}\"\r\n\r\n{valor}\r\n"
            )
            .as_bytes(),
        );
    }
    if let Some(bytes) = imagen {
        cuerpo.extend_from_slice(
            b"--corte\r\nContent-Disposition: form-data; name=\"imagen\"; filename=\"a.jpg\"\r\n\
              Content-Type: image/jpeg\r\n\r\n",
        );
        cuerpo.extend_from_slice(bytes);
        cuerpo.extend_from_slice(b"\r\n");
    }
    cuerpo.extend_from_slice(b"--corte--\r\n");
    let peticion = Request::builder()
        .method(Method::POST)
        .uri(ruta)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "multipart/form-data; boundary=corte")
        .body(Body::from(cuerpo))
        .unwrap();
    responder(app, peticion).await
}

fn archivos(carpeta: &PathBuf) -> usize {
    std::fs::read_dir(carpeta).map_or(0, Iterator::count)
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_barbero_publica_y_el_cliente_lo_ve(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;

    let sin = publicar(&p.app, &p.santi, SANTI, &[], Some(JPEG)).await;
    assert_eq!(sin.0, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(sin.1["codigo"], "permiso_de_imagen_requerido");

    let campos = [("acepta", "si"), ("texto", "Degradado")];
    let (estado, album) = publicar(&p.app, &p.santi, SANTI, &campos, Some(JPEG)).await;
    assert_eq!(estado, StatusCode::CREATED, "{album}");
    assert_eq!(album["permiso_confirmado"], true);
    assert_eq!(album["maximo"], 30);

    let (estado, album) = publicar(&p.app, &p.santi, SANTI, &[("enlace", TIKTOK)], None).await;
    assert_eq!(estado, StatusCode::CREATED, "{album}");
    let video = &album["publicaciones"][0];
    assert_eq!(video["red"], "tiktok");
    assert_eq!(video["enlace"], TIKTOK);
    assert_eq!(video["reproductor"], "https://www.tiktok.com/player/v1/1");
    assert!(video["portada"].as_str().unwrap().starts_with("/v1/fotos/"));
    assert_eq!(album["publicaciones"][1]["red"], Value::Null);
    assert_eq!(album["publicaciones"][1]["reproductor"], Value::Null);
    assert_eq!(album["publicaciones"][1]["texto"], "Degradado");
    assert_eq!(archivos(&p.carpeta), 2);

    // De otro sitio, un archivo de video con su portada subida.
    let mp4 = "https://videos.ejemplo.com/a.mp4";
    let (estado, con_mp4) = publicar(&p.app, &p.santi, SANTI, &[("enlace", mp4)], Some(JPEG)).await;
    assert_eq!(estado, StatusCode::CREATED, "{con_mp4}");
    assert_eq!(con_mp4["publicaciones"][0]["red"], "web");
    let quitar = format!(
        "{}/{}",
        p.santi,
        con_mp4["publicaciones"][0]["id"].as_str().unwrap()
    );
    assert_eq!(
        pedir(&p.app, Method::DELETE, &quitar, ANA).await.0,
        StatusCode::OK
    );

    let publica = "/v1/publico/barberias/el-corte/barberos/santi";
    let (estado, trabajos) = pedir(&p.app, Method::GET, publica, "").await;
    assert_eq!(estado, StatusCode::OK, "{trabajos}");
    assert_eq!(trabajos["publicaciones"], album["publicaciones"]);

    let uno = format!("{}/{}", p.santi, video["id"].as_str().unwrap());
    let (estado, album) = pedir(&p.app, Method::DELETE, &uno, ANA).await;
    assert_eq!(estado, StatusCode::OK, "{album}");
    assert_eq!(album["publicaciones"].as_array().unwrap().len(), 1);
    assert_eq!(archivos(&p.carpeta), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn responde_cada_fallo_con_su_codigo(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let acepta = ("acepta", "si");
    let grande = [JPEG, &vec![0; 700_000]].concat();
    for (campos, imagen, codigo) in [
        (
            vec![acepta, ("enlace", "http://vimeo.com/1")],
            None,
            "enlace_no_valido",
        ),
        (
            vec![acepta, ("enlace", "https://instagram.com/reel/a")],
            None,
            "portada_requerida",
        ),
        (vec![acepta], None, "imagen_no_valida"),
        (vec![acepta], Some(&grande[..]), "imagen_no_valida"),
    ] {
        let (estado, error) = publicar(&p.app, &p.santi, ANA, &campos, imagen).await;
        assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY, "{codigo} {error}");
        assert_eq!(error["codigo"], codigo);
    }

    let ajeno = publicar(&p.app, &p.mateo, SANTI, &[acepta], Some(JPEG)).await;
    assert_eq!(ajeno.0, StatusCode::FORBIDDEN);
    assert_eq!(
        pedir(&p.app, Method::GET, &p.mateo, SANTI).await.0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        pedir(&p.app, Method::GET, &p.santi, LUIS).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        pedir(&p.app, Method::GET, &p.santi, "").await.0,
        StatusCode::UNAUTHORIZED
    );

    sqlx::raw_sql(AssertSqlSafe(format!(
        "INSERT INTO publicacion (barberia_id, barbero_id, tipo, portada)
         SELECT '{}', '{}', 'foto', 'a.jpg' FROM generate_series(1, 30)",
        p.barberia, p.santi_id
    )))
    .execute(&p.pool)
    .await
    .unwrap();
    let (estado, error) = publicar(&p.app, &p.santi, ANA, &[acepta], Some(JPEG)).await;
    assert_eq!(estado, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["codigo"], "portafolio_lleno");
    assert_eq!(archivos(&p.carpeta), 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn no_expone_lo_que_no_debe(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let de = |slug: &str, barbero: &str| format!("/v1/publico/barberias/{slug}/barberos/{barbero}");
    let santi = de("el-corte", "santi");
    assert_eq!(
        pedir(&p.app, Method::GET, &santi, "").await.0,
        StatusCode::OK
    );
    for ruta in [de("el-corte", "nadie"), de("no-existe", "santi")] {
        assert_eq!(
            pedir(&p.app, Method::GET, &ruta, "").await.0,
            StatusCode::NOT_FOUND
        );
    }
    for sentencia in [
        "UPDATE barbero SET activo = false WHERE nombre = 'Santi'",
        "UPDATE barbero SET activo = true;
         UPDATE barberia SET suspendida_en = now() WHERE slug = 'el-corte'",
    ] {
        sqlx::raw_sql(sentencia).execute(&p.pool).await.unwrap();
        let (estado, cuerpo) = pedir(&p.app, Method::GET, &santi, "").await;
        assert_eq!(estado, StatusCode::NOT_FOUND, "{sentencia}");
        assert_eq!(cuerpo["publicaciones"], json!(null));
    }
    // Entre todas las consultas de esta IP hay un tope por minuto.
    let mut ultimo = StatusCode::OK;
    for _ in 0..60 {
        ultimo = pedir(&p.app, Method::GET, &santi, "").await.0;
    }
    assert_eq!(ultimo, StatusCode::TOO_MANY_REQUESTS);
}
