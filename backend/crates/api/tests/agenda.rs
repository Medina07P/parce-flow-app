//! La agenda de punta a punta: una reserva pública llega al panel. PostgreSQL real.

use std::sync::Arc;

use application::{
    Administracion, Agenda, Catalogo, Enlaces, Fidelidad, IdentidadExterna, Identidades, Permisos,
    Reservas, TokenInvalido, VerificadorHumano, VerificadorIdentidad,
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
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use tower::ServiceExt;
use uuid::Uuid;

const ANA: &str = "ana@b.co";
const LUIS: &str = "luis@b.co";
const SANTI: &str = "santi@b.co";

struct Humano;

#[async_trait]
impl VerificadorHumano for Humano {
    async fn verificar(&self, _: &str, _: &str) -> bool {
        true
    }
}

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
    let publico = PgPool::connect_with(
        opciones
            .clone()
            .username("parce_publico")
            .password("parce_publico_local"),
    )
    .await
    .unwrap();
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
    let firma = Arc::new(FirmaHmac::new("secreto-de-prueba-de-32-caracteres!!").unwrap());
    let fidelidad = Fidelidad::new(
        identidades.clone(),
        Arc::new(RepositorioPostgres::new(api.clone())),
    );
    let agenda = Agenda::new(identidades.clone(), Arc::new(RepositorioPostgres::new(api)))
        .con_enlaces(firma.clone());
    let repositorio = Arc::new(RepositorioPublico::new(publico));
    let enlaces = Enlaces::new(repositorio.clone(), firma, Arc::new(RelojSistema))
        .con_fidelidad(repositorio.clone());
    let reservas = Reservas::new(
        repositorio.clone(),
        Arc::new(Humano),
        Arc::new(RelojSistema),
    )
    .con_fidelidad(repositorio);
    let app = api::app(
        identidades,
        Arc::new(administracion),
        Arc::new(catalogo),
        Arc::new(permisos),
        Arc::new(agenda),
    )
    .merge(api::publico(Arc::new(reservas), Arc::new(enlaces), None))
    .merge(api::fidelidad(Arc::new(fidelidad)));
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

async fn crear(app: &Router, ruta: &str, cuerpo: Value) -> Value {
    let (estado, creado) = pedir(app, Method::POST, ruta, ANA, cuerpo).await;
    assert_eq!(estado, StatusCode::CREATED, "{creado}");
    creado
}

/// Santiago, con cuenta, atiende un corte todos los días; hay una reserva para dentro de una
/// semana. Devuelve (ficha, fecha).
async fn con_reserva(app: &Router, mia: &str) -> (String, String) {
    let corte = json!({"nombre": "Corte", "duracion_min": 30, "precio": 20000,
                       "visible": true, "activo": true});
    let servicio = crear(app, &format!("{mia}/servicios"), corte).await;
    let santiago = json!({"nombre": "Santiago", "color": 0, "servicios": [servicio["id"]],
                          "activo": true, "soy_yo": false});
    let ficha = crear(app, &format!("{mia}/barberos"), santiago).await;
    let ficha = ficha["id"].as_str().unwrap().to_owned();
    let semana: Vec<Value> = (0..7)
        .map(|dia| json!({"dia": dia, "entrada": "09:00", "salida": "18:00"}))
        .collect();
    let horario = format!("{mia}/barberos/{ficha}/horario");
    let (estado, _) = pedir(app, Method::PUT, &horario, ANA, json!({"jornadas": semana})).await;
    assert_eq!(estado, StatusCode::OK);
    let acceso = format!("{mia}/barberos/{ficha}/acceso");
    let (estado, _) = pedir(app, Method::PUT, &acceso, ANA, json!({"correo": SANTI})).await;
    assert_eq!(estado, StatusCode::OK);

    let publico = "/v1/publico/barberias/la-mia";
    let (_, portada) = pedir(app, Method::GET, publico, ANA, Value::Null).await;
    let hoy = Fecha::desde_iso(portada["hoy"].as_str().unwrap()).unwrap();
    let fecha = hoy.mas_dias(7).to_string();
    let reserva = json!({"servicio": servicio["id"], "barbero": ficha, "fecha": fecha,
        "hora": "09:00", "nombre": "Camila", "apellido": "Rojas", "celular": "300 000 0000",
        "nota": "puerta azul", "autoriza": true, "turnstile": "ok"});
    let ruta = format!("{publico}/citas");
    let (estado, cita) = con_clave(app, &ruta, ANA, Uuid::new_v4(), reserva).await;
    assert_eq!(estado, StatusCode::CREATED, "{cita}");
    (ficha, fecha)
}

async fn con_clave(
    app: &Router,
    ruta: &str,
    token: &str,
    clave: Uuid,
    cuerpo: Value,
) -> (StatusCode, Value) {
    con_clave_como(app, Method::POST, ruta, token, clave, cuerpo).await
}

async fn con_clave_como(
    app: &Router,
    metodo: Method,
    ruta: &str,
    token: &str,
    clave: Uuid,
    cuerpo: Value,
) -> (StatusCode, Value) {
    let peticion = Request::builder()
        .method(metodo)
        .uri(ruta)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .header("idempotency-key", clave.to_string())
        .body(Body::from(cuerpo.to_string()))
        .unwrap();
    let respuesta = app.clone().oneshot(peticion).await.unwrap();
    let estado = respuesta.status();
    let cuerpo = respuesta.into_body().collect().await.unwrap().to_bytes();
    (
        estado,
        serde_json::from_slice(&cuerpo).unwrap_or(Value::Null),
    )
}

async fn ver(app: &Router, ruta: &str, token: &str) -> (StatusCode, Value) {
    pedir(app, Method::GET, ruta, token, Value::Null).await
}

#[sqlx::test(migrations = "../../migrations")]
async fn una_reserva_publica_llega_a_la_agenda(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let Prueba { app, mia, ajena } = preparar(opciones).await;
    let (ficha, fecha) = con_reserva(&app, &mia).await;
    let agenda = format!("{mia}/agenda?fecha={fecha}");

    let (estado, dia) = ver(&app, &agenda, ANA).await;
    assert_eq!(estado, StatusCode::OK, "{dia}");
    assert_eq!(dia["fecha"], fecha);
    assert_eq!(dia["rol"], "dueno");
    assert_eq!(
        dia["barberos"][0]["turnos"][0],
        json!({"desde": "09:00", "hasta": "18:00"})
    );
    let cita = &dia["citas"][0];
    assert_eq!(cita["hora"], "09:00");
    assert_eq!(cita["barbero_id"], ficha);
    assert_eq!(cita["estado"], "confirmada");
    assert_eq!(cita["celular"], "+573000000000");
    assert_eq!(cita["nota"], "puerta azul");
    assert_eq!(dia["resumen"]["citas"], 1);
    assert_eq!(dia["resumen"]["ingresos"], 0);

    let (estado, hoy) = ver(&app, &format!("{mia}/agenda"), ANA).await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(hoy["fecha"], hoy["hoy"]);
    let (estado, mala) = ver(&app, &format!("{mia}/agenda?fecha=ayer"), ANA).await;
    assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(mala["campo"], "fecha");
    let (estado, _) = ver(&app, &format!("{ajena}/agenda"), ANA).await;
    assert_eq!(estado, StatusCode::NOT_FOUND);

    // El barbero, sin permisos: ni celular ni ingresos.
    let (_, suya) = ver(&app, &agenda, SANTI).await;
    assert_eq!(suya["citas"].as_array().unwrap().len(), 1);
    assert!(!suya.to_string().contains("+57"), "{suya}");
    assert!(suya["resumen"].get("ingresos").is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn estados_y_permisos(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let Prueba { app, mia, .. } = preparar(opciones).await;
    let (ficha, fecha) = con_reserva(&app, &mia).await;
    let (_, dia) = ver(&app, &format!("{mia}/agenda?fecha={fecha}"), ANA).await;
    let cambio = format!(
        "{mia}/citas/{}/estado",
        dia["citas"][0]["id"].as_str().unwrap()
    );
    let cancelar = json!({"estado": "cancelada", "estado_visto": "confirmada"});

    let (estado, no) = con_clave(&app, &cambio, SANTI, Uuid::new_v4(), cancelar.clone()).await;
    assert_eq!(estado, StatusCode::FORBIDDEN, "{no}");
    let solicitudes = format!("{mia}/solicitudes");
    assert_eq!(
        ver(&app, &solicitudes, SANTI).await.0,
        StatusCode::FORBIDDEN
    );

    let permisos = format!("{mia}/barberos/{ficha}/permisos");
    let dar = json!({"confirmar": true, "ver_celular": false, "agendar": true});
    let (estado, _) = pedir(&app, Method::PUT, &permisos, SANTI, dar.clone()).await;
    assert_eq!(estado, StatusCode::FORBIDDEN);
    let (estado, dados) = pedir(&app, Method::PUT, &permisos, ANA, dar.clone()).await;
    assert_eq!((estado, &dados), (StatusCode::OK, &dar));
    assert_eq!(ver(&app, &permisos, ANA).await.1, dar);
    assert_eq!(
        ver(&app, &solicitudes, SANTI).await,
        (StatusCode::OK, json!([]))
    );

    let clave = Uuid::new_v4();
    let (estado, cita) = con_clave(&app, &cambio, SANTI, clave, cancelar.clone()).await;
    assert_eq!(estado, StatusCode::OK, "{cita}");
    assert_eq!(cita["estado"], "cancelada");
    assert_eq!(cita["cancelada_por"], "barbero");
    assert!(cita.get("celular").is_none());
    let (estado, repetida) = con_clave(&app, &cambio, SANTI, clave, cancelar.clone()).await;
    assert_eq!((estado, &repetida), (StatusCode::OK, &cita));
    let (estado, vieja) = con_clave(&app, &cambio, ANA, Uuid::new_v4(), cancelar.clone()).await;
    assert_eq!(estado, StatusCode::CONFLICT);
    assert_eq!(vieja["codigo"], "cita_cambio");
    let (estado, sin) = pedir(&app, Method::POST, &cambio, ANA, cancelar).await;
    assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(sin["campo"], "idempotency_key");

    let senal = format!("{mia}/senal");
    let (estado, mia_senal) = ver(&app, &senal, SANTI).await;
    assert_eq!(estado, StatusCode::OK);
    assert!(Uuid::parse_str(mia_senal["senal"].as_str().unwrap()).is_ok());
}

#[sqlx::test(migrations = "../../migrations")]
async fn agendar_y_reprogramar(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let Prueba { app, mia, .. } = preparar(opciones).await;
    let (ficha, fecha) = con_reserva(&app, &mia).await;
    let (_, servicios) = ver(&app, &format!("{mia}/servicios"), ANA).await;
    let servicio = servicios[0]["id"].clone();
    let semana: Vec<Value> = (0..7)
        .map(|dia| {
            json!({"dia": dia, "entrada": "09:00", "salida": "18:00",
                   "descanso_desde": "12:00", "descanso_hasta": "13:00"})
        })
        .collect();
    let horario = format!("{mia}/barberos/{ficha}/horario");
    let (estado, _) = pedir(
        &app,
        Method::PUT,
        &horario,
        ANA,
        json!({"jornadas": semana}),
    )
    .await;
    assert_eq!(estado, StatusCode::OK);
    let agenda = format!("{mia}/agenda?fecha={fecha}");
    let citas = format!("{mia}/citas");
    let alta = |hora: &str| {
        json!({"barbero_id": ficha, "servicio_id": servicio, "fecha": fecha, "hora": hora,
               "nombre": "Julián"})
    };
    let pedir_alta =
        |token: &'static str, cuerpo: Value| con_clave(&app, &citas, token, Uuid::new_v4(), cuerpo);

    let clave = Uuid::new_v4();
    let (estado, cita) = con_clave(&app, &citas, ANA, clave, alta("10:00")).await;
    assert_eq!(estado, StatusCode::OK, "{cita}");
    assert_eq!(cita["estado"], "confirmada");
    assert_eq!(cita["servicio_id"], servicio);
    assert_eq!((&cita["apellido"], cita.get("celular")), (&json!(""), None));
    let (estado, repetida) = con_clave(&app, &citas, ANA, clave, alta("10:00")).await;
    assert_eq!((estado, &repetida), (StatusCode::OK, &cita));
    let (_, dia) = ver(&app, &agenda, ANA).await;
    assert_eq!(dia["citas"].as_array().unwrap().len(), 2);
    let columna = &dia["barberos"][0];
    assert_eq!(
        columna["descanso"],
        json!({"desde": "12:00", "hasta": "13:00"})
    );
    assert_eq!(columna["permisos"], json!([]));

    let (estado, fuera) = pedir_alta(ANA, alta("12:00")).await;
    assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(fuera["codigo"], "fuera_de_horario");
    let mut aceptada = alta("12:00");
    aceptada["fuera_de_horario"] = json!(true);
    assert_eq!(pedir_alta(ANA, aceptada).await.0, StatusCode::OK);
    let (estado, cruzada) = pedir_alta(ANA, alta("09:00")).await;
    assert_eq!(estado, StatusCode::CONFLICT);
    assert_eq!(cruzada["codigo"], "franja_ocupada");
    for (campo, valor) in [("fecha", "26/12/2026"), ("hora", "9")] {
        let mut mala = alta("14:00");
        mala[campo] = json!(valor);
        let (estado, error) = pedir_alta(ANA, mala).await;
        assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(error["campo"], campo);
    }
    let (estado, sin) = pedir(&app, Method::POST, &citas, ANA, alta("14:00")).await;
    assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(sin["campo"], "idempotency_key");

    let ruta = format!("{citas}/{}", cita["id"].as_str().unwrap());
    let mover = |hora: &str, visto: &str| {
        let mut cuerpo = alta(hora);
        cuerpo["visto"] = json!({"estado": "confirmada", "barbero_id": ficha, "fecha": fecha,
                                 "hora": visto});
        cuerpo
    };
    let mandar = |token: &'static str, cuerpo: Value| {
        con_clave_como(&app, Method::PUT, &ruta, token, Uuid::new_v4(), cuerpo)
    };
    let (estado, movida) = mandar(ANA, mover("15:00", "10:00")).await;
    assert_eq!(estado, StatusCode::OK, "{movida}");
    assert_eq!(movida["hora"], "15:00");
    assert_eq!(movida["nombre"], "Julián");
    let (estado, vieja) = mandar(ANA, mover("16:00", "10:00")).await;
    assert_eq!(estado, StatusCode::CONFLICT);
    assert_eq!(vieja["codigo"], "cita_cambio");

    // El barbero: sin permiso no, con permiso sí y sin ver el número.
    let (estado, no) = pedir_alta(SANTI, alta("16:00")).await;
    assert_eq!(estado, StatusCode::FORBIDDEN, "{no}");
    assert_eq!(
        mandar(SANTI, mover("16:00", "15:00")).await.0,
        StatusCode::FORBIDDEN
    );
    let permisos = format!("{mia}/barberos/{ficha}/permisos");
    let dar = json!({"confirmar": false, "ver_celular": false, "agendar": true});
    let (estado, _) = pedir(&app, Method::PUT, &permisos, ANA, dar).await;
    assert_eq!(estado, StatusCode::OK);
    let mut con_celular = alta("16:00");
    con_celular["celular"] = json!("300 111 1111");
    con_celular["autoriza"] = json!(true);
    let (estado, suya) = pedir_alta(SANTI, con_celular).await;
    assert_eq!(estado, StatusCode::OK, "{suya}");
    assert!(!suya.to_string().contains("+57"), "{suya}");
    assert_eq!(
        mandar(SANTI, mover("17:00", "15:00")).await.0,
        StatusCode::OK
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn un_permiso_marca_las_citas_que_quedan_dentro(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let Prueba { app, mia, .. } = preparar(opciones).await;
    let (ficha, fecha) = con_reserva(&app, &mia).await;
    let agenda = format!("{mia}/agenda?fecha={fecha}");
    let (_, antes) = ver(&app, &agenda, ANA).await;
    assert_eq!(antes["citas"][0]["en_permiso"], false);

    let libre =
        json!({"barbero_id": ficha, "desde": fecha, "hasta": fecha, "motivo": "Cita médica"});
    crear(&app, &format!("{mia}/permisos"), libre).await;

    let (_, dia) = ver(&app, &agenda, ANA).await;
    assert_eq!(dia["citas"][0]["en_permiso"], true);
    assert_eq!(dia["citas"][0]["estado"], "confirmada", "no cancela nada");
}

#[sqlx::test(migrations = "../../migrations")]
async fn las_citas_de_un_permiso_solo_las_ve_el_dueno(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let Prueba { app, mia, ajena } = preparar(opciones).await;
    let (ficha, fecha) = con_reserva(&app, &mia).await;
    let libre =
        json!({"barbero_id": ficha, "desde": fecha, "hasta": fecha, "motivo": "Cita médica"});
    let permiso = crear(&app, &format!("{mia}/permisos"), libre).await;
    let permiso = permiso["id"].as_str().unwrap();
    let ruta = format!("{mia}/permisos/{permiso}/citas");

    let (estado, citas) = ver(&app, &ruta, ANA).await;
    assert_eq!(estado, StatusCode::OK, "{citas}");
    assert_eq!(citas.as_array().unwrap().len(), 1);
    assert_eq!(citas[0]["hora"], "09:00");
    assert_eq!(citas[0]["en_permiso"], true);

    // Aunque el permiso sea suyo.
    assert_eq!(ver(&app, &ruta, SANTI).await.0, StatusCode::FORBIDDEN);
    let de_otra = format!("{ajena}/permisos/{permiso}/citas");
    assert_eq!(ver(&app, &de_otra, LUIS).await.0, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../../migrations")]
async fn la_agenda_lee_lo_que_hizo_el_cliente(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones.clone()).await;
    let (_, fecha) = con_reserva(&p.app, &p.mia).await;
    let ruta = format!("{}/agenda?fecha={fecha}", p.mia);
    let dueno = PgPool::connect_with(opciones).await.unwrap();

    sqlx::query("UPDATE cita SET asistencia_en = now()")
        .execute(&dueno)
        .await
        .unwrap();
    let (_, dia) = pedir(&p.app, Method::GET, &ruta, ANA, Value::Null).await;
    assert_eq!(dia["citas"][0]["asiste"], true, "{dia}");
    assert_eq!(dia["citas"][0]["codigo"].as_str().unwrap().len(), 86);
    let (_, suyo) = pedir(&p.app, Method::GET, &ruta, SANTI, Value::Null).await;
    assert!(suyo["citas"][0].get("codigo").is_none(), "{suyo}");
    assert!(suyo["citas"][0].get("estrellas").is_none());

    sqlx::raw_sql(
        "UPDATE cita SET estado = 'completada';
         INSERT INTO calificacion (cita_id, barberia_id, barbero_id, estrellas, nombre)
         SELECT id, barberia_id, barbero_id, 4, 'Ana' FROM cita",
    )
    .execute(&dueno)
    .await
    .unwrap();
    let (_, suyo) = pedir(&p.app, Method::GET, &ruta, SANTI, Value::Null).await;
    assert_eq!(suyo["citas"][0]["estrellas"], 4, "{suyo}");

    sqlx::query("UPDATE cita SET estado = 'cancelada', cancelada_por = 'cliente'")
        .execute(&dueno)
        .await
        .unwrap();
    let (_, dia) = pedir(&p.app, Method::GET, &ruta, ANA, Value::Null).await;
    assert_eq!(dia["citas"][0]["cancelada_por"], "cliente");
    assert_eq!(dia["citas"][0]["asiste"], false);
}

#[sqlx::test(migrations = "../../migrations")]
async fn las_faltas_se_cuentan_en_la_barberia_y_solo_llega_el_numero(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones.clone()).await;
    let (_, fecha) = con_reserva(&p.app, &p.mia).await;
    let dueno = PgPool::connect_with(opciones).await.unwrap();

    // La falta es con otro barbero: Santiago no ve esa cita.
    let (_, servicios) = ver(&p.app, &format!("{}/servicios", p.mia), ANA).await;
    let servicio = servicios[0]["id"].clone();
    let nico = json!({"nombre": "Nico", "color": 1, "servicios": [servicio], "activo": true,
                      "soy_yo": false});
    let nico = crear(&p.app, &format!("{}/barberos", p.mia), nico).await;
    let alta = json!({"barbero_id": nico["id"], "servicio_id": servicio, "fecha": fecha,
        "hora": "10:00", "fuera_de_horario": true, "nombre": "Camila",
        "celular": "300 000 0000", "autoriza": true});
    let citas = format!("{}/citas", p.mia);
    let (estado, falta) = con_clave(&p.app, &citas, ANA, Uuid::new_v4(), alta).await;
    assert_eq!(estado, StatusCode::OK, "{falta}");
    sqlx::query("UPDATE cita SET estado = 'no_asistio' WHERE id = $1")
        .bind(Uuid::parse_str(falta["id"].as_str().unwrap()).unwrap())
        .execute(&dueno)
        .await
        .unwrap();

    let agenda = format!("{}/agenda?fecha={fecha}", p.mia);
    let (_, suyo) = ver(&p.app, &agenda, SANTI).await;
    assert_eq!(suyo["citas"].as_array().unwrap().len(), 1, "{suyo}");
    assert_eq!(suyo["citas"][0]["inasistencias"], 1);

    let ruta = format!("{}/clientes/inasistencias", p.mia);
    let de = |celular: &str| json!({"celular": celular});
    let (estado, r) = pedir(&p.app, Method::POST, &ruta, ANA, de("300 000 0000")).await;
    assert_eq!((estado, r), (StatusCode::OK, json!({"inasistencias": 1})));
    let (_, r) = pedir(&p.app, Method::POST, &ruta, ANA, de("300 999 9999")).await;
    assert_eq!(r, json!({"inasistencias": 0}));
    let (estado, _) = pedir(&p.app, Method::POST, &ruta, SANTI, de("300 000 0000")).await;
    assert_eq!(estado, StatusCode::FORBIDDEN);
    let (estado, r) = pedir(&p.app, Method::POST, &ruta, ANA, de("12")).await;
    assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r["campo"], "celular");

    // Otra barbería no ve las faltas de esta.
    let de_otra = format!("{}/clientes/inasistencias", p.ajena);
    let (_, r) = pedir(&p.app, Method::POST, &de_otra, LUIS, de("300 000 0000")).await;
    assert_eq!(r, json!({"inasistencias": 0}));
    let (estado, _) = pedir(&p.app, Method::POST, &de_otra, ANA, de("300 000 0000")).await;
    assert_eq!(estado, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "../../migrations")]
async fn una_cita_con_varios_servicios(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let Prueba { app, mia, .. } = preparar(opciones).await;
    let (ficha, fecha) = con_reserva(&app, &mia).await;
    let (_, servicios) = ver(&app, &format!("{mia}/servicios"), ANA).await;
    let corte = servicios[0]["id"].clone();
    let barba = crear(
        &app,
        &format!("{mia}/servicios"),
        json!({"nombre": "Barba", "duracion_min": 15, "precio": 10000, "visible": true,
               "activo": true}),
    )
    .await;
    let barba = barba["id"].clone();
    let citas = format!("{mia}/citas");
    let alta = |hora: &str, elegidos: Value| {
        json!({"barbero_id": ficha, "servicios": elegidos, "fecha": fecha, "hora": hora,
               "nombre": "Julián", "fuera_de_horario": true})
    };
    let cuerpo = alta("14:00", json!([corte, barba]));
    let (_, barberos) = ver(&app, &format!("{mia}/barberos"), ANA).await;
    let suyo = &barberos[0];
    let ruta = format!("{mia}/barberos/{ficha}");
    let hace = |elegidos: Value| {
        let cambio = json!({"nombre": suyo["nombre"], "color": suyo["color"], "activo": true,
                            "servicios": elegidos});
        pedir(&app, Method::PATCH, &ruta, ANA, cambio)
    };
    // Si no hace barba, la combinación no se puede.
    assert_eq!(hace(json!([corte])).await.0, StatusCode::OK);
    let (estado, no) = con_clave(&app, &citas, ANA, Uuid::new_v4(), cuerpo.clone()).await;
    assert_eq!(
        (estado, &no["campo"]),
        (StatusCode::UNPROCESSABLE_ENTITY, &json!("servicio"))
    );
    assert_eq!(hace(json!([corte, barba])).await.0, StatusCode::OK);

    let (estado, cita) = con_clave(&app, &citas, ANA, Uuid::new_v4(), cuerpo).await;
    assert_eq!(estado, StatusCode::OK, "{cita}");
    assert_eq!(cita["servicio"], "Corte + Barba");
    assert_eq!(cita["servicio_id"], corte);
    let uno: i64 = cita["servicios"][0]["precio"].as_i64().unwrap();
    assert_eq!(cita["precio"].as_i64().unwrap(), uno + 10_000);
    assert_eq!(cita["servicios"][1]["nombre"], "Barba");

    // Quitar uno al reprogramar.
    let ruta = format!("{citas}/{}", cita["id"].as_str().unwrap());
    let mut mover = alta("14:00", json!([barba]));
    mover["visto"] = json!({"estado": "confirmada", "barbero_id": ficha, "fecha": fecha,
                            "hora": "14:00"});
    let (estado, movida) =
        con_clave_como(&app, Method::PUT, &ruta, ANA, Uuid::new_v4(), mover).await;
    assert_eq!(estado, StatusCode::OK, "{movida}");
    assert_eq!(
        (&movida["servicio"], &movida["precio"]),
        (&json!("Barba"), &json!(10000))
    );
    assert_eq!(
        (&movida["duracion_min"], &movida["servicio_id"]),
        (&json!(15), &barba)
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_premio_se_gana_se_aplica_y_se_quita(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones.clone()).await;
    let (barbero, fecha) = con_reserva(&p.app, &p.mia).await;
    let dueno = PgPool::connect_with(opciones).await.unwrap();
    let (_, servicios) = ver(&p.app, &format!("{}/servicios", p.mia), ANA).await;
    let servicio = servicios[0]["id"].clone();

    let ruta = format!("{}/fidelidad", p.mia);
    let programa = json!({"activo": true, "cortes": 2, "descuento": 100,
                          "reinicio_meses": null, "servicios": [servicio], "cumple": null});
    let (estado, _) = pedir(&p.app, Method::PUT, &ruta, SANTI, programa.clone()).await;
    assert_eq!(estado, StatusCode::FORBIDDEN);
    let mut malo = programa.clone();
    malo["cortes"] = json!(1);
    let (estado, r) = pedir(&p.app, Method::PUT, &ruta, ANA, malo).await;
    assert_eq!(
        (estado, r["campo"].as_str()),
        (StatusCode::UNPROCESSABLE_ENTITY, Some("cortes"))
    );
    let (estado, guardado) = pedir(&p.app, Method::PUT, &ruta, ANA, programa.clone()).await;
    assert_eq!((estado, &guardado), (StatusCode::OK, &programa));

    let primera: String = sqlx::query_scalar("SELECT id::text FROM cita")
        .fetch_one(&dueno)
        .await
        .unwrap();
    let otra = |dias: i32| {
        let dia = Fecha::desde_iso(&fecha).unwrap().mas_dias(dias).to_string();
        json!({"barbero_id": barbero, "servicio_id": servicio, "fecha": dia, "hora": "10:00",
               "fuera_de_horario": true, "nombre": "Camila", "celular": "300 000 0000",
               "autoriza": true})
    };
    let citas = format!("{}/citas", p.mia);
    let (_, segunda) = con_clave(&p.app, &citas, ANA, Uuid::new_v4(), otra(1)).await;
    let (_, tercera) = con_clave(&p.app, &citas, ANA, Uuid::new_v4(), otra(2)).await;
    for id in [primera.as_str(), segunda["id"].as_str().unwrap()] {
        sqlx::query("UPDATE cita SET estado = 'completada' WHERE id = $1")
            .bind(Uuid::parse_str(id).unwrap())
            .execute(&dueno)
            .await
            .unwrap();
    }

    let cita = tercera["id"].as_str().unwrap();
    let (_, r) = ver(&p.app, &format!("{citas}/{cita}/fidelidad"), SANTI).await;
    assert_eq!(
        (r["premio"].clone(), r["sellos"].clone()),
        (json!(100), json!(0)),
        "{r}"
    );
    let premio = format!("{citas}/{cita}/premio");
    let (estado, r) = pedir(&p.app, Method::POST, &premio, SANTI, Value::Null).await;
    assert_eq!(
        (estado, r["aplicado"]["valor"].clone()),
        (StatusCode::OK, json!(20000)),
        "{r}"
    );

    let ficha: String = sqlx::query_scalar("SELECT id::text FROM cliente")
        .fetch_one(&dueno)
        .await
        .unwrap();
    let de_cliente = format!("{}/clientes/{ficha}/fidelidad", p.mia);
    let (_, r) = ver(&p.app, &de_cliente, ANA).await;
    assert_eq!(r["premios"].as_array().unwrap().len(), 1, "{r}");
    let (estado, _) = ver(&p.app, &de_cliente, SANTI).await;
    assert_eq!(estado, StatusCode::FORBIDDEN);

    let (_, r) = pedir(&p.app, Method::DELETE, &premio, ANA, Value::Null).await;
    assert_eq!(
        (r["aplicado"].clone(), r["premio"].clone()),
        (Value::Null, json!(100)),
        "{r}"
    );
    // Otra barbería no alcanza esta cita.
    let ajena = format!("{}/citas/{cita}/premio", p.ajena);
    let (estado, _) = pedir(&p.app, Method::POST, &ajena, LUIS, Value::Null).await;
    assert_eq!(estado, StatusCode::NOT_FOUND);

    // El cliente lo ve en la portada y en el enlace de una cita atendida.
    let (_, portada) = ver(&p.app, "/v1/publico/barberias/la-mia", ANA).await;
    assert_eq!(
        portada["fidelidad"],
        json!({"cortes": 2, "descuento": 100}),
        "{portada}"
    );
    let codigo: (Uuid, Uuid) =
        sqlx::query_as("SELECT barberia_id, id FROM cita WHERE estado = 'completada' LIMIT 1")
            .fetch_one(&dueno)
            .await
            .unwrap();
    let firma = FirmaHmac::new("secreto-de-prueba-de-32-caracteres!!").unwrap();
    let peticion = Request::builder()
        .uri("/v1/publico/cita")
        .header(
            "x-codigo-cita",
            application::FirmaDeEnlaces::codigo(&firma, codigo.0, codigo.1),
        )
        .body(Body::empty())
        .unwrap();
    let respuesta = p.app.clone().oneshot(peticion).await.unwrap();
    let bytes = respuesta.into_body().collect().await.unwrap().to_bytes();
    let enlace: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(enlace["fidelidad"]["premio"], json!(100), "{enlace}");
    assert_eq!(enlace["anuncia_premios"], json!(true));
}

#[sqlx::test(migrations = "../../migrations")]
async fn cada_quien_ve_la_espera_que_le_toca(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let p = preparar(opciones).await;
    let (santiago, fecha) = con_reserva(&p.app, &p.mia).await;
    let otro = json!({"nombre": "Otro", "color": 1, "servicios": [], "activo": true,
                      "soy_yo": false});
    let otro = crear(&p.app, &format!("{}/barberos", p.mia), otro).await;
    for (nombre, celular, barbero) in [
        ("Primera", "+573000000001", Some(santiago.as_str())),
        ("Segundo", "+573000000002", otro["id"].as_str()),
        ("Tercera", "+573000000003", None),
    ] {
        sqlx::query(
            "INSERT INTO espera (barberia_id, fecha, nombre, celular, barbero_id, servicios,
                 autorizacion_version)
             SELECT barberia_id, $1::text::date, $2, $3, $4::text::uuid, ARRAY[id], 'v'
             FROM servicio",
        )
        .bind(&fecha)
        .bind(nombre)
        .bind(celular)
        .bind(barbero)
        .execute(&dueno)
        .await
        .unwrap();
    }
    let ruta = format!("{}/espera?fecha={fecha}", p.mia);
    let nombres = |lista: &Value| -> Vec<String> {
        lista
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["nombre"].as_str().unwrap().to_owned())
            .collect()
    };

    let (_, todos) = ver(&p.app, &ruta, ANA).await;
    assert_eq!(nombres(&todos), ["Primera", "Segundo", "Tercera"]);
    assert_eq!(todos[0]["servicio"], "Corte");
    assert_eq!(todos[0]["barbero"], "Santiago");
    assert_eq!(todos[2]["barbero"], Value::Null);
    let (_, suyos) = ver(&p.app, &ruta, SANTI).await;
    assert_eq!(nombres(&suyos), ["Primera", "Tercera"]);

    let permisos = format!("{}/barberos/{santiago}/permisos", p.mia);
    let sin_celular = json!({"confirmar": true, "ver_celular": false, "agendar": false});
    pedir(&p.app, Method::PUT, &permisos, ANA, sin_celular).await;
    let (_, suyos) = ver(&p.app, &ruta, SANTI).await;
    assert_eq!(suyos[0]["celular"], Value::Null);

    // Ni la de otro barbero ni desde otra barbería.
    let segundo = todos[1]["id"].as_str().unwrap();
    for (quien, barberia) in [(SANTI, &p.mia), (LUIS, &p.ajena)] {
        let quitar = format!("{barberia}/espera/{segundo}");
        let (estado, _) = pedir(&p.app, Method::DELETE, &quitar, quien, Value::Null).await;
        assert_eq!(estado, StatusCode::NOT_FOUND, "{quien}");
    }
    let quitar = format!("{}/espera/{segundo}", p.mia);
    let (estado, _) = pedir(&p.app, Method::DELETE, &quitar, ANA, Value::Null).await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(
        nombres(&ver(&p.app, &ruta, ANA).await.1),
        ["Primera", "Tercera"]
    );

    // Anonimizar se lleva la entrada.
    let cliente: Uuid = sqlx::query_scalar(
        "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
         SELECT barberia_id, 'Tercera', '', '+573000000003' FROM espera LIMIT 1 RETURNING id",
    )
    .fetch_one(&dueno)
    .await
    .unwrap();
    sqlx::query("DELETE FROM cliente WHERE id = $1")
        .bind(cliente)
        .execute(&dueno)
        .await
        .unwrap();
    assert_eq!(nombres(&ver(&p.app, &ruta, ANA).await.1), ["Primera"]);
}
