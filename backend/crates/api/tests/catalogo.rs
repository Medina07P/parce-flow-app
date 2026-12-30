//! Rutas de catálogo y barberos de punta a punta, con PostgreSQL real y el rol de la API.

use std::sync::Arc;

use application::{
    Administracion, Agenda, Catalogo, IdentidadExterna, Identidades, Permisos, TokenInvalido,
    VerificadorIdentidad,
};
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use infrastructure::disco::AlmacenEnDisco;
use infrastructure::postgres::RepositorioPostgres;
use infrastructure::reloj::RelojSistema;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use tower::ServiceExt;
use uuid::Uuid;

const ANA: &str = "ana@b.co";
const LUIS: &str = "luis@b.co";
const SANTI: &str = "santi@b.co";
const JPEG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 1, 2, 3];

/// El token de prueba es el correo.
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

async fn barberia(dueno: &PgPool, slug: &str, correo: &str) -> String {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
         VALUES ($1, $1, 'America/Bogota', 'COP', current_date + 7) RETURNING id",
    )
    .bind(slug)
    .fetch_one(dueno)
    .await
    .unwrap();
    sqlx::query("INSERT INTO sede (barberia_id, nombre) VALUES ($1, 'Principal')")
        .bind(id)
        .execute(dueno)
        .await
        .unwrap();
    sqlx::query("INSERT INTO membresia (barberia_id, correo, rol) VALUES ($1, $2, 'dueno')")
        .bind(id)
        .bind(correo)
        .execute(dueno)
        .await
        .unwrap();
    format!("/v1/barberias/{id}")
}

struct Prueba {
    app: Router,
    mia: String,
    ajena: String,
}

async fn preparar(opciones: PgConnectOptions) -> Prueba {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let mia = barberia(&dueno, "la-mia", ANA).await;
    let ajena = barberia(&dueno, "la-ajena", LUIS).await;
    let api = PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
        .await
        .unwrap();
    let identidades = Arc::new(Identidades::new(
        Arc::new(Verificador),
        Arc::new(RepositorioPostgres::new(api.clone())),
        Arc::new(RelojSistema),
    ));
    let administracion = Administracion::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(api.clone())),
        Arc::new(RelojSistema),
    );
    let carpeta = std::env::temp_dir().join(format!("parce-fotos-{}", Uuid::new_v4()));
    let catalogo = Catalogo::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(api.clone())),
        Arc::new(AlmacenEnDisco::new(carpeta)),
    );
    let permisos = Permisos::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(api.clone())),
    );
    let app = api::app(
        identidades.clone(),
        Arc::new(administracion),
        Arc::new(catalogo),
        Arc::new(permisos),
        Arc::new(Agenda::new(
            identidades.clone(),
            Arc::new(RepositorioPostgres::new(api.clone())),
        )),
    );
    Prueba { app, mia, ajena }
}

async fn enviar(
    app: &Router,
    metodo: Method,
    ruta: &str,
    token: &str,
    cuerpo: Vec<u8>,
) -> (StatusCode, Value) {
    let peticion = Request::builder()
        .method(metodo)
        .uri(ruta)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(cuerpo))
        .unwrap();
    let respuesta = app.clone().oneshot(peticion).await.unwrap();
    let estado = respuesta.status();
    let cuerpo = respuesta.into_body().collect().await.unwrap().to_bytes();
    (
        estado,
        serde_json::from_slice(&cuerpo).unwrap_or(Value::Null),
    )
}

async fn pedir(
    app: &Router,
    metodo: Method,
    ruta: &str,
    token: &str,
    cuerpo: Value,
) -> (StatusCode, Value) {
    enviar(app, metodo, ruta, token, cuerpo.to_string().into_bytes()).await
}

fn servicio() -> Value {
    json!({"nombre": "Corte", "duracion_min": 30, "precio": 20000, "visible": true, "activo": true})
}

fn barbero(servicios: Value) -> Value {
    json!({"nombre": "Santiago", "color": 0, "servicios": servicios, "activo": true,
           "soy_yo": false})
}

fn ajustes() -> Value {
    json!({"nombre": "La Mía", "whatsapp": "300 000 0000", "intervalo_min": 20,
           "confirma_sola": false, "plazo_cancelacion_h": 3, "anticipacion_min": 60})
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_dueno_arma_su_barberia_y_el_barbero_entra(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let Prueba { app, mia, .. } = preparar(opciones).await;
    let ruta = |fin: &str| format!("{mia}{fin}");

    let (estado, corte) = pedir(&app, Method::POST, &ruta("/servicios"), ANA, servicio()).await;
    assert_eq!(estado, StatusCode::CREATED, "{corte}");
    let mut inactivo = servicio();
    inactivo["nombre"] = json!("Tinte");
    inactivo["activo"] = json!(false);
    pedir(&app, Method::POST, &ruta("/servicios"), ANA, inactivo).await;

    let datos = barbero(json!([corte["id"]]));
    let (estado, santi) = pedir(&app, Method::POST, &ruta("/barberos"), ANA, datos).await;
    assert_eq!(estado, StatusCode::CREATED, "{santi}");
    let mateo = barbero(json!([]));
    let (_, mateo) = pedir(&app, Method::POST, &ruta("/barberos"), ANA, mateo).await;
    let de_santi = ruta(&format!("/barberos/{}", santi["id"].as_str().unwrap()));
    let de_mateo = ruta(&format!("/barberos/{}", mateo["id"].as_str().unwrap()));

    let acceso = json!({"correo": SANTI});
    let (estado, con_acceso) = pedir(
        &app,
        Method::PUT,
        &format!("{de_santi}/acceso"),
        ANA,
        acceso,
    )
    .await;
    assert_eq!(estado, StatusCode::OK, "{con_acceso}");
    assert_eq!(con_acceso["acceso"]["activo"], false);

    let (estado, guardados) = pedir(&app, Method::PATCH, &ruta("/ajustes"), ANA, ajustes()).await;
    assert_eq!(estado, StatusCode::OK, "{guardados}");
    assert_eq!(guardados["whatsapp"], "3000000000");

    // El barbero entra: ve lo suyo y los servicios activos.
    let (_, yo) = pedir(&app, Method::GET, "/v1/yo", SANTI, Value::Null).await;
    assert_eq!(yo["barberias"][0]["rol"], "barbero");
    let (_, lista) = pedir(&app, Method::GET, &ruta("/barberos"), SANTI, Value::Null).await;
    assert_eq!(lista.as_array().unwrap().len(), 1);
    assert_eq!(lista[0]["es_mio"], true);
    let (_, lista) = pedir(&app, Method::GET, &ruta("/servicios"), SANTI, Value::Null).await;
    assert_eq!(lista.as_array().unwrap().len(), 1);

    let perfil = json!({
        "descripcion": "Degradados",
        "especialidades": ["Barba"],
        "instagram": "https://instagram.com/santi",
    });
    let (estado, mio) = pedir(
        &app,
        Method::PATCH,
        &format!("{de_santi}/perfil"),
        SANTI,
        perfil.clone(),
    )
    .await;
    assert_eq!(
        (estado, &mio["descripcion"]),
        (StatusCode::OK, &json!("Degradados"))
    );
    assert_eq!(mio["especialidades"], json!(["Barba"]));
    assert_eq!(mio["instagram"], "https://instagram.com/santi");
    assert_eq!(mio["tiktok"], Value::Null);
    assert_eq!(mio["identificador"], "santiago");

    let foto = format!("{de_santi}/foto");
    let (estado, con_foto) = enviar(&app, Method::PUT, &foto, SANTI, JPEG.to_vec()).await;
    assert_eq!(estado, StatusCode::OK, "{con_foto}");
    let direccion = con_foto["foto"].as_str().unwrap().to_owned();
    let publica = Request::get(&direccion).body(Body::empty()).unwrap();
    let respuesta = app.clone().oneshot(publica).await.unwrap();
    assert_eq!(respuesta.status(), StatusCode::OK);
    assert_eq!(respuesta.headers()[header::CONTENT_TYPE], "image/jpeg");
    assert_eq!(
        respuesta.headers()[header::X_CONTENT_TYPE_OPTIONS],
        "nosniff"
    );
    assert!(respuesta.headers().contains_key(header::CACHE_CONTROL));
    let bytes = respuesta.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&bytes[..], JPEG);

    for malo in [b"no soy una imagen".to_vec(), vec![0xFF; 3_000_000]] {
        let (estado, cuerpo) = enviar(&app, Method::PUT, &foto, SANTI, malo).await;
        assert_eq!(
            (estado, &cuerpo["codigo"]),
            (StatusCode::UNPROCESSABLE_ENTITY, &json!("imagen_no_valida"))
        );
    }

    let (estado, sin_foto) = pedir(&app, Method::DELETE, &foto, SANTI, Value::Null).await;
    assert_eq!((estado, &sin_foto["foto"]), (StatusCode::OK, &Value::Null));
    let (estado, _) = pedir(&app, Method::GET, &direccion, ANA, Value::Null).await;
    assert_eq!(estado, StatusCode::NOT_FOUND);

    // Lo que un barbero no puede.
    let intentos = [
        (Method::POST, ruta("/servicios"), servicio()),
        (
            Method::PATCH,
            ruta(&format!("/servicios/{}", corte["id"].as_str().unwrap())),
            servicio(),
        ),
        (Method::POST, ruta("/barberos"), barbero(json!([]))),
        (Method::PATCH, de_santi.clone(), barbero(json!([]))),
        (
            Method::PUT,
            format!("{de_santi}/acceso"),
            json!({"correo": "x@b.co"}),
        ),
        (Method::DELETE, format!("{de_santi}/acceso"), Value::Null),
        (Method::PATCH, format!("{de_mateo}/perfil"), perfil),
        (Method::DELETE, format!("{de_mateo}/foto"), Value::Null),
        (Method::GET, ruta("/ajustes"), Value::Null),
        (Method::PATCH, ruta("/ajustes"), ajustes()),
    ];
    for (metodo, ruta, cuerpo) in intentos {
        let (estado, respuesta) = pedir(&app, metodo.clone(), &ruta, SANTI, cuerpo).await;
        assert_eq!(estado, StatusCode::FORBIDDEN, "{metodo} {ruta}");
        assert_eq!(respuesta["codigo"], "sin_permiso", "{metodo} {ruta}");
    }

    let (estado, sin_acceso) = pedir(
        &app,
        Method::DELETE,
        &format!("{de_santi}/acceso"),
        ANA,
        Value::Null,
    )
    .await;
    assert_eq!(
        (estado, &sin_acceso["acceso"]),
        (StatusCode::OK, &Value::Null)
    );
    let (estado, _) = pedir(&app, Method::GET, &ruta("/barberos"), SANTI, Value::Null).await;
    assert_eq!(estado, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ninguna_ruta_toca_otra_barberia(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let Prueba { app, mia, ajena } = preparar(opciones).await;
    let (_, corte) = pedir(
        &app,
        Method::POST,
        &format!("{ajena}/servicios"),
        LUIS,
        servicio(),
    )
    .await;
    let datos = barbero(json!([]));
    let (_, pedro) = pedir(
        &app,
        Method::POST,
        &format!("{ajena}/barberos"),
        LUIS,
        datos,
    )
    .await;
    let corte = corte["id"].as_str().unwrap();
    let pedro = pedro["id"].as_str().unwrap();

    // Contra la barbería ajena, y con identificadores ajenos desde la propia.
    for base in [&ajena, &mia] {
        let ficha = format!("{base}/barberos/{pedro}");
        let mut intentos = vec![
            (
                Method::PATCH,
                format!("{base}/servicios/{corte}"),
                servicio(),
            ),
            (Method::PATCH, ficha.clone(), barbero(json!([]))),
            (
                Method::PUT,
                format!("{ficha}/acceso"),
                json!({"correo": "x@b.co"}),
            ),
            (Method::DELETE, format!("{ficha}/acceso"), Value::Null),
            (
                Method::PATCH,
                format!("{ficha}/perfil"),
                json!({"descripcion": "x", "especialidades": []}),
            ),
            (Method::DELETE, format!("{ficha}/foto"), Value::Null),
        ];
        if base == &ajena {
            intentos.extend([
                (Method::GET, format!("{base}/servicios"), Value::Null),
                (Method::POST, format!("{base}/servicios"), servicio()),
                (Method::GET, format!("{base}/barberos"), Value::Null),
                (Method::POST, format!("{base}/barberos"), barbero(json!([]))),
                (Method::GET, format!("{base}/ajustes"), Value::Null),
                (Method::PATCH, format!("{base}/ajustes"), ajustes()),
            ]);
        }
        for (metodo, ruta, cuerpo) in intentos {
            let (estado, respuesta) = pedir(&app, metodo.clone(), &ruta, ANA, cuerpo).await;
            assert_eq!(estado, StatusCode::NOT_FOUND, "{metodo} {ruta}");
            assert!(!respuesta.to_string().contains("la-ajena"), "{ruta}");
        }
        let foto = format!("{ficha}/foto");
        let (estado, _) = enviar(&app, Method::PUT, &foto, ANA, JPEG.to_vec()).await;
        assert_eq!(estado, StatusCode::NOT_FOUND, "PUT {foto}");
    }
}
