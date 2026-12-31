//! Los avisos al cliente de punta a punta, con PostgreSQL real y el rol público.

use std::sync::{Arc, Mutex};

use application::*;
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use domain::Fecha;
use http_body_util::BodyExt;
use infrastructure::enlace::FirmaHmac;
use infrastructure::postgres::RepositorioPublico;
use infrastructure::reloj::RelojSistema;
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use tower::ServiceExt;
use uuid::Uuid;

const TOKEN: &str = "token-de-un-celular-1";

struct Humano;

#[async_trait]
impl VerificadorHumano for Humano {
    async fn verificar(&self, _: &str, _: &str) -> bool {
        true
    }
}

/// El de Google se prueba en `infrastructure`.
struct Llama;

#[async_trait]
impl api::VerificaTareas for Llama {
    async fn verificar(&self, token: &str) -> bool {
        token == "de-google"
    }
}

#[derive(Default)]
struct Fuera {
    enviados: Mutex<Vec<String>>,
    tareas: Mutex<Vec<Tarea>>,
    caido: Mutex<bool>,
}

struct Falso(Arc<Fuera>);

#[async_trait]
impl EnviadorDeAvisos for Falso {
    async fn enviar(&self, token: &str, _: &Aviso) -> Result<Entrega, ErrorAviso> {
        if *self.0.caido.lock().unwrap() {
            return Err(ErrorAviso("caído".into()));
        }
        self.0.enviados.lock().unwrap().push(token.into());
        Ok(Entrega::Entregada)
    }
}

#[async_trait]
impl ProgramadorDeRecordatorios for Falso {
    async fn programar(&self, tarea: &Tarea, _: i64) -> Result<(), ErrorAviso> {
        if *self.0.caido.lock().unwrap() {
            return Err(ErrorAviso("caído".into()));
        }
        self.0.tareas.lock().unwrap().push(*tarea);
        Ok(())
    }
}

async fn id(dueno: &PgPool, sentencia: String) -> Uuid {
    sqlx::query_scalar(AssertSqlSafe(sentencia))
        .fetch_one(dueno)
        .await
        .unwrap()
}

/// Devuelve el servicio de una barbería con un barbero que trabaja todos los días.
async fn sembrar(dueno: &PgPool, slug: &str) -> Uuid {
    let barberia = id(
        dueno,
        format!(
            "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
             VALUES ('{slug}', '{slug}', 'America/Bogota', 'COP', current_date + 7) RETURNING id"
        ),
    )
    .await;
    let sede = id(
        dueno,
        format!("INSERT INTO sede (barberia_id, nombre) VALUES ('{barberia}', 'P') RETURNING id"),
    )
    .await;
    let barbero = id(
        dueno,
        format!(
            "INSERT INTO barbero (barberia_id, sede_id, nombre, color)
             VALUES ('{barberia}', '{sede}', 'Santi', 0) RETURNING id"
        ),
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
    sqlx::raw_sql(AssertSqlSafe(format!(
        "INSERT INTO barbero_servicio VALUES ('{barberia}', '{barbero}', '{servicio}');
         INSERT INTO jornada (barberia_id, barbero_id, dia, entrada, salida)
         SELECT '{barberia}', '{barbero}', d, 540, 1080 FROM generate_series(0, 6) d;"
    )))
    .execute(dueno)
    .await
    .unwrap();
    servicio
}

struct Prueba {
    app: Router,
    /// Sin Cloud Tasks configurado.
    sin_tareas: Router,
    fuera: Arc<Fuera>,
    /// El de una cita para dentro de una semana.
    codigo: String,
}

async fn preparar(opciones: PgConnectOptions) -> Prueba {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let servicio = sembrar(&dueno, "el-corte").await;
    let publico = PgPool::connect_with(
        opciones
            .username("parce_publico")
            .password("parce_publico_local"),
    )
    .await
    .unwrap();
    let repositorio = Arc::new(RepositorioPublico::new(publico));
    let firma = Arc::new(FirmaHmac::new("secreto-de-prueba-de-32-caracteres!!").unwrap());
    let fuera = Arc::new(Fuera::default());
    let avisos = Arc::new(Avisos::new(
        repositorio.clone(),
        Arc::new(Falso(fuera.clone())),
        Arc::new(Falso(fuera.clone())),
        firma.clone(),
        Arc::new(RelojSistema),
    ));
    let reservas = Arc::new(Reservas::new(
        repositorio.clone(),
        Arc::new(Humano),
        Arc::new(RelojSistema),
    ));
    let enlaces = Arc::new(Enlaces::new(repositorio, firma, Arc::new(RelojSistema)));
    let publicas = api::publico(reservas, enlaces, None);
    let app = publicas
        .clone()
        .merge(api::avisos(avisos.clone(), Some(Arc::new(Llama)), None));
    let sin_tareas = api::avisos(avisos, None, None);

    let (_, portada) = pedir(
        &app,
        Method::GET,
        "/v1/publico/barberias/el-corte",
        &[],
        None,
    )
    .await;
    let hoy = Fecha::desde_iso(portada["hoy"].as_str().unwrap()).unwrap();
    let cita = json!({"servicio": servicio, "barbero": null, "fecha": hoy.mas_dias(7).to_string(),
                      "hora": "09:00", "nombre": "Camila", "apellido": "Rojas",
                      "celular": "300 000 0000", "autoriza": true, "turnstile": "ok"});
    let clave = Uuid::new_v4().to_string();
    let (estado, creada) = pedir(
        &app,
        Method::POST,
        "/v1/publico/barberias/el-corte/citas",
        &[("idempotency-key", &clave)],
        Some(cita),
    )
    .await;
    assert!(estado.is_success(), "{creada}");
    Prueba {
        app,
        sin_tareas,
        fuera,
        codigo: creada["codigo"].as_str().unwrap().into(),
    }
}

async fn pedir(
    app: &Router,
    metodo: Method,
    ruta: &str,
    cabeceras: &[(&str, &str)],
    cuerpo: Option<Value>,
) -> (StatusCode, Value) {
    let mut peticion = Request::builder()
        .method(metodo)
        .uri(ruta)
        .header(header::CONTENT_TYPE, "application/json");
    for (nombre, valor) in cabeceras {
        peticion = peticion.header(*nombre, *valor);
    }
    let cuerpo = cuerpo.map(|c| c.to_string()).unwrap_or_default();
    let respuesta = app
        .clone()
        .oneshot(peticion.body(Body::from(cuerpo)).unwrap())
        .await
        .unwrap();
    let estado = respuesta.status();
    let cuerpo = respuesta.into_body().collect().await.unwrap().to_bytes();
    (
        estado,
        serde_json::from_slice(&cuerpo).unwrap_or(Value::Null),
    )
}

const AVISOS: &str = "/v1/publico/cita/avisos";
const INTERNA: &str = "/v1/interno/recordatorios";

async fn activar(p: &Prueba, codigo: &str, token: &str) -> (StatusCode, Value) {
    pedir(
        &p.app,
        Method::PUT,
        AVISOS,
        &[("x-codigo-cita", codigo)],
        Some(json!({ "token": token })),
    )
    .await
}

fn cuerpo(t: &Tarea) -> Value {
    json!({"barberia": t.barberia, "cita": t.cita, "inicio": t.inicio, "revisar": t.revisar})
}

#[sqlx::test(migrations = "../../migrations")]
async fn activar_llega_hasta_el_recordatorio(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let (estado, respuesta) = activar(&p, &p.codigo, TOKEN).await;
    assert_eq!(estado, StatusCode::OK, "{respuesta}");
    let tarea = p.fuera.tareas.lock().unwrap()[0];
    assert_eq!(respuesta["cita"], tarea.cita.to_string());

    let google = [("authorization", "Bearer de-google")];
    let (estado, _) = pedir(&p.app, Method::POST, INTERNA, &google, Some(cuerpo(&tarea))).await;
    assert_eq!(estado, StatusCode::NO_CONTENT);
    assert_eq!(*p.fuera.enviados.lock().unwrap(), [TOKEN]);

    let (estado, _) = pedir(
        &p.app,
        Method::DELETE,
        AVISOS,
        &[("x-codigo-cita", &p.codigo)],
        Some(json!({ "token": TOKEN })),
    )
    .await;
    assert_eq!(estado, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrations = "../../migrations")]
async fn la_ruta_interna_solo_la_llama_google(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    activar(&p, &p.codigo, TOKEN).await;
    let tarea = cuerpo(&p.fuera.tareas.lock().unwrap()[0]);
    let google = [("authorization", "Bearer de-google")];
    for (app, cabeceras) in [
        (&p.app, &[][..]),
        (&p.app, &[("authorization", "Bearer otro")][..]),
        (&p.sin_tareas, &google[..]),
    ] {
        let (estado, _) = pedir(app, Method::POST, INTERNA, cabeceras, Some(tarea.clone())).await;
        assert_eq!(estado, StatusCode::FORBIDDEN);
    }
    assert!(p.fuera.enviados.lock().unwrap().is_empty());

    // Con el envío caído, Cloud Tasks debe reintentar.
    *p.fuera.caido.lock().unwrap() = true;
    let (estado, _) = pedir(&p.app, Method::POST, INTERNA, &google, Some(tarea)).await;
    assert_eq!(estado, StatusCode::SERVICE_UNAVAILABLE);
}

#[sqlx::test(migrations = "../../migrations")]
async fn activar_rechaza_y_tiene_limite(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let (estado, error) = activar(&p, &format!("{}x", p.codigo), TOKEN).await;
    assert_eq!(
        (estado, error["codigo"].as_str()),
        (StatusCode::NOT_FOUND, Some("cita_no_encontrada"))
    );
    let (estado, _) = activar(&p, &p.codigo, "corto").await;
    assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);
    *p.fuera.caido.lock().unwrap() = true;
    let (estado, error) = activar(&p, &p.codigo, TOKEN).await;
    assert_eq!(
        (estado, error["codigo"].as_str()),
        (StatusCode::SERVICE_UNAVAILABLE, Some("aviso_no_programado"))
    );
    for _ in 0..7 {
        activar(&p, &p.codigo, TOKEN).await;
    }
    let (estado, _) = activar(&p, &p.codigo, TOKEN).await;
    assert_eq!(estado, StatusCode::TOO_MANY_REQUESTS);
}
