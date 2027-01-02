//! La cuenta del cliente de punta a punta, con PostgreSQL real y los roles de la API.

use std::sync::Arc;

use application::{
    Clientes, CorteDeCita, Cuentas, Enlaces, IdentidadExterna, Identidades, Reservas,
    TokenInvalido, VerificadorHumano, VerificadorIdentidad,
};
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use domain::Fecha;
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

/// Aprueba solo el comprobante `ok`.
struct Humano;

#[async_trait]
impl VerificadorHumano for Humano {
    async fn verificar(&self, comprobante: &str, _: &str) -> bool {
        comprobante == "ok"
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

async fn enviar(app: &Router, peticion: Request<Body>) -> (StatusCode, Value) {
    let respuesta = app.clone().oneshot(peticion).await.unwrap();
    let estado = respuesta.status();
    let cuerpo = respuesta.into_body().collect().await.unwrap().to_bytes();
    (
        estado,
        serde_json::from_slice(&cuerpo).unwrap_or(Value::Null),
    )
}

/// El token es el uid. El correo sin verificar basta para la cuenta.
struct Sesiones;

#[async_trait]
impl VerificadorIdentidad for Sesiones {
    async fn verificar(&self, token: &str) -> Result<IdentidadExterna, TokenInvalido> {
        if token == "nulo" {
            return Err(TokenInvalido);
        }
        Ok(IdentidadExterna {
            uid: token.into(),
            correo: format!("{token}@b.co"),
            nombre: String::new(),
            correo_verificado: token.starts_with("verificada"),
        })
    }
}

struct Prueba {
    app: Router,
    dueno: PgPool,
    servicio: Uuid,
}

async fn preparar(opciones: PgConnectOptions) -> Prueba {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let servicio = sembrar(&dueno, "el-corte").await;
    let rol = |usuario: &str| {
        opciones
            .clone()
            .username(usuario)
            .password(&format!("{usuario}_local"))
    };
    let publico = Arc::new(RepositorioPublico::new(
        PgPool::connect_with(rol("parce_publico")).await.unwrap(),
    ));
    let de_la_api = PgPool::connect_with(rol("parce_app")).await.unwrap();
    let casos = Arc::new(Reservas::new(
        publico.clone(),
        Arc::new(Humano),
        Arc::new(RelojSistema),
    ));
    let enlaces = Arc::new(
        Enlaces::new(
            publico.clone(),
            Arc::new(FirmaHmac::new("secreto-de-prueba-de-32-caracteres!!").unwrap()),
            Arc::new(RelojSistema),
        )
        .con_fidelidad(publico.clone()),
    );
    let privadas = Arc::new(AlmacenEnDisco::privado(
        std::env::temp_dir().join("parce-cuentas"),
    ));
    let cuentas = Arc::new(Cuentas::new(
        Arc::new(Sesiones),
        publico,
        enlaces.clone(),
        privadas.clone(),
    ));
    let identidades = Arc::new(Identidades::new(
        Arc::new(Sesiones),
        Arc::new(RepositorioPostgres::new(de_la_api.clone())),
        Arc::new(RelojSistema),
    ));
    let corte = Arc::new(CorteDeCita::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(de_la_api.clone())),
        privadas,
    ));
    let clientes = Arc::new(Clientes::new(
        identidades,
        Arc::new(RepositorioPostgres::new(de_la_api)),
        Arc::new(AlmacenEnDisco::new(
            std::env::temp_dir().join("parce-cuentas"),
        )),
    ));
    let app = api::publico(casos, enlaces, None)
        .merge(api::cuentas(cuentas, None))
        .merge(api::clientes(clientes))
        .merge(api::corte(corte));
    Prueba {
        app,
        dueno,
        servicio,
    }
}

async fn pedir(
    p: &Prueba,
    metodo: Method,
    ruta: &str,
    token: Option<&str>,
    codigo: Option<&str>,
    cuerpo: Option<Value>,
) -> (StatusCode, Value) {
    let mut peticion = Request::builder().method(metodo).uri(format!("/v1{ruta}"));
    if let Some(token) = token {
        peticion = peticion.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    if let Some(codigo) = codigo {
        peticion = peticion.header("x-codigo-cita", codigo);
    }
    let cuerpo = match cuerpo {
        Some(valor) => {
            peticion = peticion.header(header::CONTENT_TYPE, "application/json");
            Body::from(valor.to_string())
        }
        None => Body::empty(),
    };
    enviar(&p.app, peticion.body(cuerpo).unwrap()).await
}

async fn crear_cuenta(p: &Prueba, token: &str) {
    let datos = json!({"nombre": "Leo", "celular": "", "acepta": true});
    let (estado, cuerpo) =
        pedir(p, Method::PUT, "/mi/cuenta", Some(token), None, Some(datos)).await;
    assert_eq!(estado, StatusCode::OK, "{cuerpo}");
}

/// Reserva dentro de una semana y devuelve el código de la cita.
async fn reservar(p: &Prueba) -> String {
    let (_, portada) = pedir(
        p,
        Method::GET,
        "/publico/barberias/el-corte",
        None,
        None,
        None,
    )
    .await;
    let hoy = Fecha::desde_iso(portada["hoy"].as_str().unwrap()).unwrap();
    let cita = json!({"servicio": p.servicio, "barbero": null, "fecha": hoy.mas_dias(7).to_string(),
        "hora": "09:00", "nombre": "Camila", "apellido": "Rojas", "celular": "300 000 0000",
        "nota": "", "autoriza": true, "turnstile": "ok"});
    let peticion = Request::post("/v1/publico/barberias/el-corte/citas")
        .header(header::CONTENT_TYPE, "application/json")
        .header("idempotency-key", Uuid::new_v4().to_string())
        .body(Body::from(cita.to_string()))
        .unwrap();
    let (estado, cuerpo) = enviar(&p.app, peticion).await;
    assert_eq!(estado, StatusCode::CREATED, "{cuerpo}");
    cuerpo["codigo"].as_str().unwrap().to_owned()
}

async fn guardar(p: &Prueba, token: &str, codigo: &str) -> (StatusCode, Value) {
    pedir(
        p,
        Method::POST,
        "/mi/citas",
        Some(token),
        Some(codigo),
        None,
    )
    .await
}

#[sqlx::test(migrations = "../../migrations")]
async fn sin_sesion_no_hay_cuenta(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let cita = format!("/mi/citas/{}", Uuid::new_v4());
    let datos = json!({"nombre": "Leo", "celular": "", "acepta": true});
    let favorita = format!("/mi/barberias/{}/favorita", Uuid::new_v4());
    for (metodo, ruta, cuerpo) in [
        (Method::GET, "/mi/cuenta", None),
        (Method::PUT, "/mi/cuenta", Some(datos)),
        (Method::DELETE, "/mi/cuenta", None),
        (Method::POST, "/mi/citas", None),
        (Method::GET, "/mi/citas", None),
        (Method::DELETE, cita.as_str(), None),
        (Method::GET, "/mi/barberias", None),
        (Method::GET, "/mi/corte", None),
        (Method::GET, "/mi/cumple", None),
        (Method::PUT, favorita.as_str(), None),
    ] {
        for token in [None, Some("nulo")] {
            let (estado, _) =
                pedir(&p, metodo.clone(), ruta, token, Some("x"), cuerpo.clone()).await;
            assert_eq!(estado, StatusCode::UNAUTHORIZED, "{metodo} {ruta}");
        }
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn guarda_ve_y_quita_sin_cancelar(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let (estado, _) = pedir(&p, Method::GET, "/mi/cuenta", Some("u1"), None, None).await;
    assert_eq!(estado, StatusCode::NOT_FOUND);
    crear_cuenta(&p, "u1").await;
    crear_cuenta(&p, "u2").await;
    let codigo = reservar(&p).await;
    for _ in 0..2 {
        assert_eq!(guardar(&p, "u1", &codigo).await.0, StatusCode::NO_CONTENT);
    }
    let (estado, cuerpo) = guardar(&p, "u2", &codigo).await;
    assert_eq!(estado, StatusCode::CONFLICT);
    assert_eq!(cuerpo["codigo"], "cita_de_otra_cuenta");

    let (_, mias) = pedir(&p, Method::GET, "/mi/citas", Some("u1"), None, None).await;
    assert_eq!(mias["proximas"][0]["codigo"], codigo.as_str());
    assert_eq!(mias["proximas"][0]["barberia"], "el-corte");
    assert_eq!(mias["proximas"][0]["nombre"], "Camila");
    assert_eq!(mias["hay_mas"], false);
    let (_, ajenas) = pedir(&p, Method::GET, "/mi/citas", Some("u2"), None, None).await;
    assert_eq!(ajenas["proximas"], json!([]));

    let cita = mias["proximas"][0]["cita"].as_str().unwrap();
    let ruta = format!("/mi/citas/{cita}");
    pedir(&p, Method::DELETE, &ruta, Some("u2"), None, None).await;
    let (_, mias) = pedir(&p, Method::GET, "/mi/citas", Some("u1"), None, None).await;
    assert_eq!(
        mias["proximas"].as_array().unwrap().len(),
        1,
        "otra no la quita"
    );
    let (estado, _) = pedir(&p, Method::DELETE, &ruta, Some("u1"), None, None).await;
    assert_eq!(estado, StatusCode::NO_CONTENT);
    let (_, mias) = pedir(&p, Method::GET, "/mi/citas", Some("u1"), None, None).await;
    assert_eq!(mias["proximas"], json!([]));
    let (estado, enlace) = pedir(&p, Method::GET, "/publico/cita", None, Some(&codigo), None).await;
    assert_eq!(estado, StatusCode::OK);
    assert_ne!(enlace["estado"], "cancelada");
}

#[sqlx::test(migrations = "../../migrations")]
async fn eliminar_la_cuenta_deja_la_cita(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    crear_cuenta(&p, "u1").await;
    let codigo = reservar(&p).await;
    guardar(&p, "u1", &codigo).await;
    let (estado, _) = pedir(&p, Method::DELETE, "/mi/cuenta", Some("u1"), None, None).await;
    assert_eq!(estado, StatusCode::NO_CONTENT);
    let (estado, _) = pedir(&p, Method::GET, "/mi/cuenta", Some("u1"), None, None).await;
    assert_eq!(estado, StatusCode::NOT_FOUND);
    let citas: i64 = sqlx::query_scalar("SELECT count(*) FROM cita")
        .fetch_one(&p.dueno)
        .await
        .unwrap();
    assert_eq!(citas, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn una_cuenta_de_cliente_no_entra_al_panel(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    crear_cuenta(&p, "verificada").await;
    let barberia: Uuid = sqlx::query_scalar("SELECT id FROM barberia")
        .fetch_one(&p.dueno)
        .await
        .unwrap();
    let ruta = format!("/barberias/{barberia}/clientes");
    let (estado, _) = pedir(&p, Method::GET, &ruta, Some("verificada"), None, None).await;
    assert_eq!(estado, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../../migrations")]
async fn los_cambios_tienen_tope(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    for n in 1..=11 {
        let (estado, _) = guardar(&p, "u1", "x").await;
        let esperado = if n <= 10 {
            // Sin cuenta todavía.
            StatusCode::NOT_FOUND
        } else {
            StatusCode::TOO_MANY_REQUESTS
        };
        assert_eq!(estado, esperado, "petición {n}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn mis_barberias_y_favoritas(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    crear_cuenta(&p, "u1").await;
    crear_cuenta(&p, "u2").await;
    let codigo = reservar(&p).await;
    guardar(&p, "u1", &codigo).await;

    let (estado, lista) = pedir(&p, Method::GET, "/mi/barberias", Some("u1"), None, None).await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(lista[0]["slug"], "el-corte");
    assert_eq!(lista[0]["visitas"], 0);
    assert_eq!(lista[0]["favorita"], false);
    let ruta = format!(
        "/mi/barberias/{}/favorita",
        lista[0]["id"].as_str().unwrap()
    );

    let (estado, _) = pedir(&p, Method::PUT, &ruta, Some("u2"), None, None).await;
    assert_eq!(estado, StatusCode::NOT_FOUND, "sin citas allí");
    let (estado, _) = pedir(&p, Method::PUT, &ruta, Some("u1"), None, None).await;
    assert_eq!(estado, StatusCode::NO_CONTENT);
    let (_, lista) = pedir(&p, Method::GET, "/mi/barberias", Some("u1"), None, None).await;
    assert_eq!(lista[0]["favorita"], true);
    pedir(&p, Method::DELETE, &ruta, Some("u1"), None, None).await;
    let (_, lista) = pedir(&p, Method::GET, "/mi/barberias", Some("u1"), None, None).await;
    assert_eq!(lista[0]["favorita"], false);
}

async fn subir(p: &Prueba, token: &str, tipo: &str, bytes: &'static [u8]) -> (StatusCode, Value) {
    let peticion = Request::post(format!("/v1/mi/fotos/{tipo}"))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "image/jpeg")
        .body(Body::from(bytes))
        .unwrap();
    enviar(&p.app, peticion).await
}

#[sqlx::test(migrations = "../../migrations")]
async fn las_fotos_del_cliente_no_son_publicas(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    crear_cuenta(&p, "u1").await;
    crear_cuenta(&p, "u2").await;
    let (estado, corte) = subir(&p, "u1", "corte", &[0xFF, 0xD8, 0xFF, 0xE0]).await;
    assert_eq!(estado, StatusCode::CREATED, "{corte}");
    let ruta = format!("/mi/fotos/{}", corte["fotos"][0].as_str().unwrap());
    for (token, esperado) in [
        (Some("u1"), StatusCode::OK),
        (Some("u2"), StatusCode::NOT_FOUND),
        (None, StatusCode::UNAUTHORIZED),
    ] {
        let (estado, _) = pedir(&p, Method::GET, &ruta, token, None, None).await;
        assert_eq!(estado, esperado);
    }
    let (estado, cuerpo) = subir(&p, "u1", "corte", b"<svg/>").await;
    assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY, "{cuerpo}");
    assert_eq!(cuerpo["codigo"], "imagen_no_valida");
    let (estado, cuerpo) = subir(&p, "u1", "otra", &[0xFF, 0xD8, 0xFF]).await;
    assert_eq!(cuerpo["codigo"], "dato_no_valido", "{estado}");
    let (estado, cuerpo) = pedir(&p, Method::DELETE, &ruta, Some("u1"), None, None).await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(cuerpo["fotos"], json!([]));
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_cumple_llega_a_la_ficha_de_quien_guarda_su_cita(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    crear_cuenta(&p, "u1").await;
    let codigo = reservar(&p).await;
    assert_eq!(guardar(&p, "u1", &codigo).await.0, StatusCode::NO_CONTENT);
    let (_, sin) = pedir(&p, Method::GET, "/mi/cumple", Some("u1"), None, None).await;
    assert_eq!(sin, json!({"cumple": null, "barberias": []}));

    sqlx::raw_sql(
        "INSERT INTO programa_fidelidad (barberia_id, cumple_activo, cumple_texto)
         SELECT id, true, 'Una bebida' FROM barberia",
    )
    .execute(&p.dueno)
    .await
    .unwrap();
    let datos = json!({"cumple": {"dia": 24, "mes": 3}});
    let (estado, cuerpo) =
        pedir(&p, Method::PUT, "/mi/cumple", Some("u1"), None, Some(datos)).await;
    assert_eq!(estado, StatusCode::NO_CONTENT, "{cuerpo}");
    let (_, con) = pedir(&p, Method::GET, "/mi/cumple", Some("u1"), None, None).await;
    assert_eq!(
        con,
        json!({"cumple": {"dia": 24, "mes": 3},
            "barberias": [{"nombre": "el-corte", "descuento": null, "texto": "Una bebida"}]})
    );
    let dia: Option<i16> = sqlx::query_scalar("SELECT cumple_dia FROM cliente")
        .fetch_one(&p.dueno)
        .await
        .unwrap();
    assert_eq!(dia, Some(24));
}
