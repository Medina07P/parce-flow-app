//! Rutas de horarios y permisos de punta a punta, con PostgreSQL real y el rol de la API.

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

fn barbero() -> Value {
    json!({"nombre": "Santiago", "color": 0, "servicios": [], "activo": true, "soy_yo": false})
}

fn horario() -> Value {
    json!({"jornadas": [
        {"dia": 0, "entrada": "09:00", "salida": "19:00",
         "descanso_desde": "13:00", "descanso_hasta": "14:00"},
        {"dia": 5, "entrada": "08:00", "salida": "18:00"}
    ]})
}

fn permiso(barbero: &Value) -> Value {
    json!({"barbero_id": barbero, "desde": "2099-01-08", "hasta": "2099-01-08",
           "hora_desde": "14:00", "hora_hasta": "16:00", "motivo": "Viaje"})
}

/// Crea una ficha y, si se pide, le da acceso a ese correo.
async fn ficha(app: &Router, base: &str, dueno: &str, correo: Option<&str>) -> String {
    let (_, creado) = pedir(
        app,
        Method::POST,
        &format!("{base}/barberos"),
        dueno,
        barbero(),
    )
    .await;
    let id = creado["id"].as_str().unwrap().to_owned();
    if let Some(correo) = correo {
        let acceso = format!("{base}/barberos/{id}/acceso");
        pedir(app, Method::PUT, &acceso, dueno, json!({"correo": correo})).await;
    }
    id
}

#[sqlx::test(migrations = "../../migrations")]
async fn horario_y_permisos_entre_dueno_y_barbero(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let Prueba { app, mia, .. } = preparar(opciones).await;
    let ruta = |fin: &str| format!("{mia}{fin}");
    let santi = ficha(&app, &mia, ANA, Some(SANTI)).await;
    let de_santi = ruta(&format!("/barberos/{santi}"));
    let horarios = format!("{de_santi}/horario");

    let (estado, con) = pedir(&app, Method::PUT, &horarios, ANA, horario()).await;
    assert_eq!(estado, StatusCode::OK, "{con}");
    assert_eq!(con["horario"][0]["descanso_desde"], "13:00");
    assert_eq!(con["horario"][1]["salida"], "18:00");
    let (_, lista) = pedir(&app, Method::GET, &ruta("/barberos"), SANTI, Value::Null).await;
    assert_eq!(lista[0]["horario"].as_array().unwrap().len(), 2);
    for malo in [
        json!({"jornadas": [{"dia": 0, "entrada": "9:00", "salida": "19:00"}]}),
        json!({"jornadas": [{"dia": 0, "entrada": "19:00", "salida": "09:00"}]}),
        json!({"jornadas": [{"dia": 0, "entrada": "09:00", "salida": "19:00",
                             "descanso_desde": "13:00"}]}),
    ] {
        let (estado, cuerpo) = pedir(&app, Method::PUT, &horarios, ANA, malo).await;
        assert_eq!(
            (estado, &cuerpo["campo"]),
            (StatusCode::UNPROCESSABLE_ENTITY, &json!("horario"))
        );
    }

    let permisos = ruta("/permisos");
    let de_todos = json!({"desde": "2020-01-01", "hasta": "2020-01-02", "motivo": ""});
    let (estado, festivo) = pedir(&app, Method::POST, &permisos, ANA, de_todos).await;
    assert_eq!(estado, StatusCode::CREATED, "{festivo}");
    assert_eq!(festivo["estado"], "aprobado");
    assert_eq!(festivo["pedido_por_dueno"], true);
    assert_eq!(festivo["barbero_id"], Value::Null);

    let (estado, pedido) =
        pedir(&app, Method::POST, &permisos, SANTI, permiso(&json!(santi))).await;
    assert_eq!(estado, StatusCode::CREATED, "{pedido}");
    assert_eq!(pedido["estado"], "pendiente");
    assert_eq!(pedido["es_mio"], true);
    assert_eq!(pedido["hora_hasta"], "16:00");
    let uno = format!("{permisos}/{}", pedido["id"].as_str().unwrap());

    let aprobar = json!({"accion": "aprobar", "respuesta": "Vale"});
    let (estado, _) = pedir(&app, Method::PATCH, &uno, SANTI, aprobar.clone()).await;
    assert_eq!(estado, StatusCode::FORBIDDEN);
    let (estado, aprobado) = pedir(&app, Method::PATCH, &uno, ANA, aprobar.clone()).await;
    assert_eq!(estado, StatusCode::OK, "{aprobado}");
    assert_eq!(aprobado["respuesta"], "Vale");
    let (estado, otra) = pedir(&app, Method::PATCH, &uno, ANA, aprobar).await;
    assert_eq!(
        (estado, &otra["codigo"]),
        (StatusCode::CONFLICT, &json!("permiso_ya_respondido"))
    );
    let (estado, anulado) =
        pedir(&app, Method::PATCH, &uno, ANA, json!({"accion": "anular"})).await;
    assert_eq!(estado, StatusCode::OK, "{anulado}");
    assert_eq!(anulado["estado"], "anulado");

    let (_, lista) = pedir(&app, Method::GET, &permisos, SANTI, Value::Null).await;
    assert_eq!(lista.as_array().unwrap().len(), 2);

    let (estado, _) = pedir(&app, Method::PUT, &horarios, SANTI, horario()).await;
    assert_eq!(estado, StatusCode::FORBIDDEN);
    for (cambio, campo) in [
        (json!({"desde": "8/1/2099"}), "fechas"),
        (json!({"hora_desde": "2 pm"}), "horas"),
        (json!({"hora_hasta": null}), "horas"),
        (json!({"barbero_id": Uuid::new_v4()}), "barbero_id"),
    ] {
        let mut datos = permiso(&json!(santi));
        for (clave, valor) in cambio.as_object().unwrap() {
            datos[clave] = valor.clone();
        }
        let (estado, cuerpo) = pedir(&app, Method::POST, &permisos, ANA, datos).await;
        assert_eq!(
            (estado, &cuerpo["campo"]),
            (StatusCode::UNPROCESSABLE_ENTITY, &json!(campo)),
            "{campo}"
        );
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn las_rutas_nuevas_no_tocan_otra_barberia(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let Prueba { app, mia, ajena } = preparar(opciones).await;
    let pedro = ficha(&app, &ajena, LUIS, None).await;
    let (_, suyo) = pedir(
        &app,
        Method::POST,
        &format!("{ajena}/permisos"),
        LUIS,
        permiso(&json!(pedro)),
    )
    .await;
    let suyo = suyo["id"].as_str().unwrap();

    let anular = json!({"accion": "anular"});
    let intentos = [
        (
            Method::PUT,
            format!("{ajena}/barberos/{pedro}/horario"),
            horario(),
        ),
        (
            Method::PUT,
            format!("{mia}/barberos/{pedro}/horario"),
            horario(),
        ),
        (Method::GET, format!("{ajena}/permisos"), Value::Null),
        (
            Method::POST,
            format!("{ajena}/permisos"),
            permiso(&json!(pedro)),
        ),
        (
            Method::PATCH,
            format!("{ajena}/permisos/{suyo}"),
            anular.clone(),
        ),
        (Method::PATCH, format!("{mia}/permisos/{suyo}"), anular),
    ];
    for (metodo, ruta, cuerpo) in intentos {
        let (estado, respuesta) = pedir(&app, metodo.clone(), &ruta, ANA, cuerpo).await;
        assert_eq!(estado, StatusCode::NOT_FOUND, "{metodo} {ruta}");
        assert!(!respuesta.to_string().contains("Viaje"), "{ruta}");
    }
    let (_, lista) = pedir(
        &app,
        Method::GET,
        &format!("{mia}/permisos"),
        ANA,
        Value::Null,
    )
    .await;
    assert_eq!(lista.as_array().unwrap().len(), 0);
}
