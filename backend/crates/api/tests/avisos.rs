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
use infrastructure::postgres::{RepositorioPostgres, RepositorioPublico};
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

/// El de Google se prueba en `infrastructure`.
struct Llama;

#[async_trait]
impl api::VerificaTareas for Llama {
    async fn verificar(&self, token: &str) -> bool {
        token == "de-google"
    }
}

#[async_trait]
impl ProgramadorDeFinDePrueba for Falso {
    async fn programar_fin(&self, _: Uuid, _: Fecha, _: i64) -> Result<(), ErrorAviso> {
        Ok(())
    }
}

#[derive(Default)]
struct Fuera {
    /// (barbería, ficha, hora).
    volver: Mutex<Vec<(Uuid, Uuid, i64)>>,
    enviados: Mutex<Vec<String>>,
    tareas: Mutex<Vec<Tarea>>,
    caido: Mutex<bool>,
}

struct Falso(Arc<Fuera>);

#[async_trait]
impl ProgramadorDeVolver for Falso {
    async fn programar_volver(&self, b: Uuid, c: Uuid, cuando: i64) -> Result<(), ErrorAviso> {
        self.0.volver.lock().unwrap().push((b, c, cuando));
        Ok(())
    }
}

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
    sqlx::raw_sql(AssertSqlSafe(format!(
        "INSERT INTO membresia (barberia_id, correo, rol)
         VALUES ('{barberia}', 'ana@b.co', 'dueno')"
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
    /// La ruta de los avisos del equipo de la barbería.
    equipo: String,
    servicio: Uuid,
}

async fn preparar(opciones: PgConnectOptions) -> Prueba {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let servicio = sembrar(&dueno, "el-corte").await;
    let barberia = id(&dueno, "SELECT id FROM barberia".into()).await;
    let miembros = PgPool::connect_with(
        opciones
            .clone()
            .username("parce_app")
            .password("parce_app_local"),
    )
    .await
    .unwrap();
    let identidades = Arc::new(Identidades::new(
        Arc::new(Verificador),
        Arc::new(RepositorioPostgres::new(miembros.clone())),
        Arc::new(RelojSistema),
    ));
    let del_equipo = Arc::new(AvisosEquipo::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(miembros.clone())),
    ));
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
    let negocio = Arc::new(AvisosDeNegocio::new(
        identidades,
        Arc::new(RepositorioPostgres::new(miembros)),
        repositorio.clone(),
        Arc::new(Falso(fuera.clone())),
        Arc::new(Falso(fuera.clone())),
        Arc::new(RelojSistema),
    ));
    let avisos = Arc::new(
        Avisos::new(
            repositorio.clone(),
            Arc::new(Falso(fuera.clone())),
            Arc::new(Falso(fuera.clone())),
            firma.clone(),
            Arc::new(RelojSistema),
        )
        .con_prueba(negocio)
        .con_volver(
            repositorio.clone(),
            Arc::new(Volver::new(
                repositorio.clone(),
                repositorio.clone(),
                Arc::new(Falso(fuera.clone())),
                Arc::new(Falso(fuera.clone())),
                Arc::new(RelojSistema),
            )),
        ),
    );
    let reservas = Arc::new(
        Reservas::new(
            repositorio.clone(),
            Arc::new(Humano),
            Arc::new(RelojSistema),
        )
        .con_avisos(avisos.clone())
        .con_volver(repositorio.clone()),
    );
    let enlaces = Arc::new(
        Enlaces::new(repositorio, firma, Arc::new(RelojSistema)).con_avisos(avisos.clone()),
    );
    let publicas = api::publico(reservas, enlaces, None);
    let app = publicas
        .clone()
        .merge(api::avisos(avisos.clone(), Some(Arc::new(Llama)), None))
        .merge(api::avisos_equipo(del_equipo));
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
        equipo: format!("/v1/barberias/{barberia}/avisos"),
        servicio,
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

#[sqlx::test(migrations = "../../migrations")]
async fn el_equipo_activa_y_se_entera_de_reservas_y_cancelaciones(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    let ana = [("authorization", "Bearer ana@b.co")];
    let cuerpo = json!({ "token": "token-del-celular-de-ana" });
    for (ruta, cabeceras, esperado) in [
        (p.equipo.clone(), &[][..], StatusCode::UNAUTHORIZED),
        (
            format!("/v1/barberias/{}/avisos", Uuid::new_v4()),
            &ana[..],
            StatusCode::NOT_FOUND,
        ),
        (p.equipo.clone(), &ana[..], StatusCode::NO_CONTENT),
    ] {
        let (estado, _) = pedir(&p.app, Method::PUT, &ruta, cabeceras, Some(cuerpo.clone())).await;
        assert_eq!(estado, esperado, "{ruta}");
    }
    let corto = json!({ "token": "corto" });
    let (estado, _) = pedir(&p.app, Method::PUT, &p.equipo, &ana, Some(corto)).await;
    assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);

    let (_, portada) = pedir(
        &p.app,
        Method::GET,
        "/v1/publico/barberias/el-corte",
        &[],
        None,
    )
    .await;
    let hoy = Fecha::desde_iso(portada["hoy"].as_str().unwrap()).unwrap();
    let cita = json!({"servicio": p.servicio, "barbero": null,
                      "fecha": hoy.mas_dias(8).to_string(), "hora": "10:00",
                      "nombre": "Camila", "apellido": "Rojas", "celular": "300 000 0001",
                      "autoriza": true, "turnstile": "ok"});
    let clave = Uuid::new_v4().to_string();
    let (estado, creada) = pedir(
        &p.app,
        Method::POST,
        "/v1/publico/barberias/el-corte/citas",
        &[("idempotency-key", &clave)],
        Some(cita),
    )
    .await;
    assert!(estado.is_success(), "{creada}");
    assert_eq!(
        *p.fuera.enviados.lock().unwrap(),
        ["token-del-celular-de-ana"]
    );

    // Con el envío caído, el cliente cancela igual.
    *p.fuera.caido.lock().unwrap() = true;
    let codigo = [("x-codigo-cita", creada["codigo"].as_str().unwrap())];
    let (_, vista) = pedir(&p.app, Method::GET, "/v1/publico/cita", &codigo, None).await;
    let (estado, respuesta) = pedir(
        &p.app,
        Method::POST,
        "/v1/publico/cita/cancelacion",
        &codigo,
        Some(json!({ "visto": vista["inicio_utc"] })),
    )
    .await;
    assert!(estado.is_success(), "{respuesta}");

    let (estado, _) = pedir(&p.app, Method::DELETE, &p.equipo, &ana, Some(cuerpo)).await;
    assert_eq!(estado, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_fin_de_prueba_llega_solo_con_la_firma_de_la_cola(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let p = preparar(opciones).await;
    let barberia = id(
        &dueno,
        "UPDATE barberia SET en_prueba = true RETURNING id".into(),
    )
    .await;
    sqlx::raw_sql(AssertSqlSafe(format!(
        "WITH u AS (INSERT INTO usuario (correo) VALUES ('ana@b.co') RETURNING id),
              m AS (UPDATE membresia SET usuario_id = u.id FROM u RETURNING membresia.usuario_id)
         INSERT INTO suscripcion_aviso (barberia_id, usuario_id, token)
         SELECT '{barberia}', usuario_id, '{TOKEN}' FROM m"
    )))
    .execute(&dueno)
    .await
    .unwrap();
    let hasta: i32 = sqlx::query_scalar("SELECT paga_hasta - DATE '1970-01-01' FROM barberia")
        .fetch_one(&dueno)
        .await
        .unwrap();
    let tarea = json!({ "barberia": barberia, "prueba_hasta": hasta });

    let (estado, _) = pedir(&p.app, Method::POST, INTERNA, &[], Some(tarea.clone())).await;
    assert_eq!(estado, StatusCode::FORBIDDEN);
    let firmado = [("authorization", "Bearer de-google")];
    let (estado, _) = pedir(&p.app, Method::POST, INTERNA, &firmado, Some(tarea)).await;
    assert_eq!(estado, StatusCode::NO_CONTENT);
    assert_eq!(*p.fuera.enviados.lock().unwrap(), [TOKEN]);

    // Con otra fecha, la tarea quedó vieja: no sale nada.
    let vieja = json!({ "barberia": barberia, "prueba_hasta": hasta - 1 });
    pedir(&p.app, Method::POST, INTERNA, &firmado, Some(vieja)).await;
    assert_eq!(p.fuera.enviados.lock().unwrap().len(), 1);
}

const VOLVER: &str = "/v1/publico/cita/volver";

async fn volver(p: &Prueba, cuerpo: Value) -> (StatusCode, Value) {
    pedir(
        &p.app,
        Method::PUT,
        VOLVER,
        &[("x-codigo-cita", &p.codigo)],
        Some(cuerpo),
    )
    .await
}

#[sqlx::test(migrations = "../../migrations")]
async fn autorizar_que_le_recuerden_programa_una_revision(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let p = preparar(opciones).await;
    let codigo = [("x-codigo-cita", p.codigo.as_str())];

    let (estado, antes) = pedir(&p.app, Method::GET, VOLVER, &codigo, None).await;
    assert_eq!(estado, StatusCode::OK, "{antes}");
    assert_eq!(
        antes,
        json!({"ofrece": true, "activo": false, "semanas": null})
    );

    let (estado, respuesta) =
        volver(&p, json!({"activo": true, "semanas": 3, "token": TOKEN})).await;
    assert_eq!(estado, StatusCode::OK, "{respuesta}");
    assert!(respuesta["cita"].is_string());
    let (_, ahora) = pedir(&p.app, Method::GET, VOLVER, &codigo, None).await;
    assert_eq!(ahora, json!({"ofrece": true, "activo": true, "semanas": 3}));
    let marcadas: i64 = sqlx::query_scalar("SELECT count(*) FROM suscripcion_aviso WHERE volver")
        .fetch_one(&dueno)
        .await
        .unwrap();
    assert_eq!(marcadas, 1);

    // La cita es futura: la tarea es para revisar cuando termine.
    let tareas = p.fuera.volver.lock().unwrap().clone();
    assert_eq!(tareas.len(), 1);
    let (barberia, ficha, cuando) = tareas[0];
    let tarea = json!({"barberia": barberia, "volver": ficha, "cuando": cuando});
    let (estado, _) = pedir(&p.app, Method::POST, INTERNA, &[], Some(tarea.clone())).await;
    assert_eq!(estado, StatusCode::FORBIDDEN);
    let google = [("authorization", "Bearer de-google")];
    let (estado, _) = pedir(&p.app, Method::POST, INTERNA, &google, Some(tarea)).await;
    assert_eq!(estado, StatusCode::NO_CONTENT);
    assert!(p.fuera.enviados.lock().unwrap().is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn la_casilla_al_reservar_deja_el_permiso(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let (_, portada) = pedir(
        &p.app,
        Method::GET,
        "/v1/publico/barberias/el-corte",
        &[],
        None,
    )
    .await;
    assert_eq!(portada["volver"], true);
    let hoy = Fecha::desde_iso(portada["hoy"].as_str().unwrap()).unwrap();
    let cita = json!({"servicio": p.servicio, "barbero": null,
                      "fecha": hoy.mas_dias(8).to_string(), "hora": "10:00",
                      "nombre": "Mateo", "apellido": "Rojas", "celular": "300 000 0001",
                      "autoriza": true, "turnstile": "ok", "volver": true});
    let clave = Uuid::new_v4().to_string();
    let (estado, creada) = pedir(
        &p.app,
        Method::POST,
        "/v1/publico/barberias/el-corte/citas",
        &[("idempotency-key", &clave)],
        Some(cita),
    )
    .await;
    assert!(estado.is_success(), "{creada}");
    let codigo = [("x-codigo-cita", creada["codigo"].as_str().unwrap())];
    let (_, respuesta) = pedir(&p.app, Method::GET, VOLVER, &codigo, None).await;
    assert_eq!(respuesta["activo"], true);
    assert_eq!(p.fuera.volver.lock().unwrap().len(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn volver_rechaza_y_tiene_limite(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let (estado, error) = volver(&p, json!({"activo": true, "semanas": 9})).await;
    assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY, "{error}");
    let (estado, _) = pedir(
        &p.app,
        Method::GET,
        VOLVER,
        &[("x-codigo-cita", "otro")],
        None,
    )
    .await;
    assert_eq!(estado, StatusCode::NOT_FOUND);
    for _ in 0..9 {
        volver(&p, json!({"activo": false})).await;
    }
    let (estado, _) = volver(&p, json!({"activo": false})).await;
    assert_eq!(estado, StatusCode::TOO_MANY_REQUESTS);
}
