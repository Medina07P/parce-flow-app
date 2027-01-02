//! Reserva de punta a punta, con PostgreSQL real y el rol público.

use std::sync::Arc;

use application::{Enlaces, Reservas, VerificadorHumano};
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

/// Aprueba solo el comprobante `ok`.
struct Humano;

#[async_trait]
impl VerificadorHumano for Humano {
    async fn verificar(&self, comprobante: &str, _: &str) -> bool {
        comprobante == "ok"
    }
}

struct Prueba {
    app: Router,
    /// La misma, detrás de un proxy que pone `x-real-ip`.
    tras_proxy: Router,
    dueno: PgPool,
    servicio: Uuid,
    ajeno: Uuid,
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

async fn preparar(opciones: PgConnectOptions) -> Prueba {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let servicio = sembrar(&dueno, "el-corte").await;
    let ajeno = sembrar(&dueno, "otra").await;
    let publico = PgPool::connect_with(
        opciones
            .username("parce_publico")
            .password("parce_publico_local"),
    )
    .await
    .unwrap();
    let repositorio = Arc::new(RepositorioPublico::new(publico));
    let casos = Arc::new(Reservas::new(
        repositorio.clone(),
        Arc::new(Humano),
        Arc::new(RelojSistema),
    ));
    let enlaces = Arc::new(Enlaces::new(
        repositorio,
        Arc::new(FirmaHmac::new("secreto-de-prueba-de-32-caracteres!!").unwrap()),
        Arc::new(RelojSistema),
    ));
    Prueba {
        app: api::publico(casos.clone(), enlaces.clone(), None),
        tras_proxy: api::publico(casos, enlaces, Some("x-real-ip".into())),
        dueno,
        servicio,
        ajeno,
    }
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

async fn ver(app: &Router, ruta: &str) -> (StatusCode, Value) {
    let peticion = Request::get(format!("/v1/publico/barberias/{ruta}"))
        .body(Body::empty())
        .unwrap();
    enviar(app, peticion).await
}

async fn reservar(
    app: &Router,
    slug: &str,
    clave: Option<Uuid>,
    cuerpo: &Value,
    cabecera: Option<(&str, &str)>,
) -> (StatusCode, Value) {
    let mut peticion = Request::builder()
        .method(Method::POST)
        .uri(format!("/v1/publico/barberias/{slug}/citas"))
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(clave) = clave {
        peticion = peticion.header("idempotency-key", clave.to_string());
    }
    if let Some((nombre, valor)) = cabecera {
        peticion = peticion.header(nombre, valor);
    }
    enviar(app, peticion.body(Body::from(cuerpo.to_string())).unwrap()).await
}

/// Dentro de una semana: no depende de la hora a la que corra la prueba.
async fn fecha_futura(app: &Router) -> String {
    let (_, portada) = ver(app, "el-corte").await;
    let hoy = Fecha::desde_iso(portada["hoy"].as_str().unwrap()).unwrap();
    hoy.mas_dias(7).to_string()
}

fn solicitud(servicio: Uuid, fecha: &str) -> Value {
    json!({"servicio": servicio, "barbero": null, "fecha": fecha, "hora": "09:00",
           "nombre": "Camila", "apellido": "Rojas", "celular": "300 000 0000",
           "nota": "puerta azul", "autoriza": true, "turnstile": "ok"})
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_cliente_ve_la_marca_de_la_barberia(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let (_, portada) = ver(&p.app, "el-corte").await;
    assert_eq!(portada["paleta"], "chiva");
    assert_eq!(portada["descripcion"], "");
    assert_eq!(portada["logo"], Value::Null);
    assert_eq!(portada["fondo"], Value::Null);

    sqlx::query(
        "UPDATE barberia SET logo = 'l.jpg', portada = 'p.jpg', descripcion = 'Sin afán.',
                direccion = 'Calle 5', mapa = 'https://waze.com/ul', paleta = 'mora',
                fondo = '#102030', instagram = 'https://instagram.com/c' WHERE slug = 'el-corte'",
    )
    .execute(&p.dueno)
    .await
    .unwrap();
    let (_, portada) = ver(&p.app, "el-corte").await;
    for (campo, valor) in [
        ("logo", "l.jpg"),
        ("portada", "p.jpg"),
        ("descripcion", "Sin afán."),
        ("direccion", "Calle 5"),
        ("mapa", "https://waze.com/ul"),
        ("paleta", "mora"),
        ("fondo", "#102030"),
        ("instagram", "https://instagram.com/c"),
    ] {
        assert_eq!(portada[campo], valor, "{campo}");
    }

    // Suspendida conserva con qué reconocerla y nada más.
    sqlx::query("UPDATE barberia SET suspendida_en = now() WHERE slug = 'el-corte'")
        .execute(&p.dueno)
        .await
        .unwrap();
    let (_, portada) = ver(&p.app, "el-corte").await;
    assert_eq!(portada["logo"], "l.jpg");
    assert_eq!(portada["paleta"], "mora");
    assert_eq!(portada["fondo"], "#102030");
    assert_eq!(portada["descripcion"], "");
    assert_eq!(portada["direccion"], "");
    for campo in ["portada", "mapa", "instagram"] {
        assert_eq!(portada[campo], Value::Null, "{campo}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn un_cliente_reserva(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let (estado, portada) = ver(&p.app, "el-corte").await;
    assert_eq!(estado, StatusCode::OK, "{portada}");
    assert_eq!(portada["recibe_reservas"], true);
    assert_eq!(portada["servicios"][0]["precio"], 20000);
    assert_eq!(portada["barberos"][0]["nombre"], "Santi");
    assert_eq!(portada["barberos"][0]["identificador"], "santi");
    assert_eq!(
        portada["barberos"][0]["especialidades"],
        serde_json::json!([])
    );

    let fecha = fecha_futura(&p.app).await;
    let horas = format!(
        "el-corte/disponibilidad?servicio={}&fecha={fecha}",
        p.servicio
    );
    let (_, antes) = ver(&p.app, &horas).await;
    assert_eq!(antes["horas"][0], "09:00", "{antes}");

    let clave = Uuid::new_v4();
    let pedido = solicitud(p.servicio, &fecha);
    let (estado, cita) = reservar(&p.app, "el-corte", Some(clave), &pedido, None).await;
    assert_eq!(estado, StatusCode::CREATED, "{cita}");
    assert_eq!(cita["barbero"], "Santi");
    assert_eq!(cita["hora"], "09:00");
    assert_eq!(cita["confirmada"], true);
    let (estado, repetida) = reservar(&p.app, "el-corte", Some(clave), &pedido, None).await;
    assert_eq!((estado, &repetida), (StatusCode::CREATED, &cita));

    let (_, despues) = ver(&p.app, &horas).await;
    assert_eq!(despues["horas"][0], "09:30", "{despues}");
    let (estado, ocupada) = reservar(&p.app, "el-corte", Some(Uuid::new_v4()), &pedido, None).await;
    assert_eq!(estado, StatusCode::CONFLICT);
    assert_eq!(ocupada["codigo"], "franja_ocupada");

    let todo = format!("{portada}{cita}{antes}{despues}{ocupada}");
    for dato in ["Camila", "Rojas", "3000000000", "puerta"] {
        assert!(!todo.contains(dato), "{dato}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn rechaza_lo_que_no_sirve(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let fecha = fecha_futura(&p.app).await;
    let pedido = solicitud(p.servicio, &fecha);
    let (estado, cuerpo) = reservar(&p.app, "el-corte", None, &pedido, None).await;
    assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(cuerpo["campo"], "idempotency_key", "{cuerpo}");

    let mut bot = pedido.clone();
    bot["turnstile"] = json!("malo");
    let (estado, cuerpo) = reservar(&p.app, "el-corte", Some(Uuid::new_v4()), &bot, None).await;
    assert_eq!(estado, StatusCode::FORBIDDEN);
    assert_eq!(cuerpo["codigo"], "verificacion_fallida");

    let de_otra = solicitud(p.ajeno, &fecha);
    let (estado, cuerpo) = reservar(&p.app, "el-corte", Some(Uuid::new_v4()), &de_otra, None).await;
    assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(cuerpo["campo"], "servicio", "{cuerpo}");

    assert_eq!(ver(&p.app, "no-existe").await.0, StatusCode::NOT_FOUND);

    sqlx::query("UPDATE barberia SET suspendida_en = now() WHERE slug = 'el-corte'")
        .execute(&p.dueno)
        .await
        .unwrap();
    let (estado, portada) = ver(&p.app, "el-corte").await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(portada["recibe_reservas"], false);
    assert_eq!(portada["servicios"], json!([]));
    let horas = format!(
        "el-corte/disponibilidad?servicio={}&fecha={fecha}",
        p.servicio
    );
    let (estado, cuerpo) = ver(&p.app, &horas).await;
    assert_eq!(estado, StatusCode::CONFLICT);
    assert_eq!(cuerpo["codigo"], "no_recibe_reservas");
}

#[sqlx::test(migrations = "../../migrations")]
async fn limita_por_ip_sin_creer_al_cliente(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let mut pedido = solicitud(p.servicio, "2000-01-01");
    pedido["autoriza"] = json!(false);
    // Sin proxy de confianza, inventar la cabecera no sirve de nada.
    for i in 0..10 {
        let ip = format!("10.0.0.{i}");
        let (estado, _) = reservar(
            &p.app,
            "el-corte",
            Some(Uuid::new_v4()),
            &pedido,
            Some(("x-forwarded-for", &ip)),
        )
        .await;
        assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);
    }
    let (estado, cuerpo) = reservar(
        &p.app,
        "el-corte",
        Some(Uuid::new_v4()),
        &pedido,
        Some(("x-forwarded-for", "10.0.0.99")),
    )
    .await;
    assert_eq!(estado, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(cuerpo["codigo"], "demasiadas_peticiones");

    // Detrás del proxy, cada IP cuenta aparte; vale la última, que es la que él agrega.
    let desde = |ip: &'static str| {
        let (app, pedido) = (&p.tras_proxy, &pedido);
        async move {
            reservar(
                app,
                "el-corte",
                Some(Uuid::new_v4()),
                pedido,
                Some(("x-real-ip", ip)),
            )
            .await
            .0
        }
    };
    for _ in 0..10 {
        assert_eq!(desde("1.1.1.1").await, StatusCode::UNPROCESSABLE_ENTITY);
    }
    assert_eq!(
        desde("9.9.9.9, 1.1.1.1").await,
        StatusCode::TOO_MANY_REQUESTS
    );
    assert_eq!(desde("2.2.2.2").await, StatusCode::UNPROCESSABLE_ENTITY);
}

async fn enlace(
    app: &Router,
    que: &str,
    codigo: &str,
    visto: Option<&Value>,
) -> (StatusCode, Value) {
    let metodo = if visto.is_some() {
        Method::POST
    } else {
        Method::GET
    };
    let peticion = Request::builder()
        .method(metodo)
        .uri(format!("/v1/publico/cita{que}"))
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-codigo-cita", codigo);
    let cuerpo = visto.map(Value::to_string).unwrap_or_default();
    enviar(app, peticion.body(Body::from(cuerpo)).unwrap()).await
}

/// Reserva a las 09:00 dentro de una semana y devuelve (código, fecha).
async fn con_enlace(p: &Prueba) -> (String, String) {
    let fecha = fecha_futura(&p.app).await;
    let pedido = solicitud(p.servicio, &fecha);
    let (estado, cita) = reservar(&p.app, "el-corte", Some(Uuid::new_v4()), &pedido, None).await;
    assert_eq!(estado, StatusCode::CREATED, "{cita}");
    (cita["codigo"].as_str().unwrap().to_owned(), fecha)
}

#[sqlx::test(migrations = "../../migrations")]
async fn desde_el_enlace_se_confirma_y_se_cancela(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    let (codigo, fecha) = con_enlace(&p).await;

    let (estado, vista) = enlace(&p.app, "", &codigo, None).await;
    assert_eq!(estado, StatusCode::OK, "{vista}");
    assert_eq!(vista["nombre"], "Camila");
    assert_eq!(vista["barbero"], "Santi");
    assert_eq!(vista["hora"], "09:00");
    assert_eq!(vista["estado"], "confirmada");
    assert_eq!(vista["asiste"], false);
    assert_eq!(vista["en_plazo"], true);
    for dato in ["Rojas", "3000000000", "puerta"] {
        assert!(!vista.to_string().contains(dato), "{dato}");
    }

    let visto = json!({"visto": vista["inicio_utc"]});
    for _ in 0..2 {
        let (estado, vista) = enlace(&p.app, "/asistencia", &codigo, Some(&visto)).await;
        assert_eq!((estado, &vista["asiste"]), (StatusCode::OK, &json!(true)));
    }
    let vieja = json!({"visto": "2000-01-01T00:00:00Z"});
    let (estado, error) = enlace(&p.app, "/cancelacion", &codigo, Some(&vieja)).await;
    assert_eq!(estado, StatusCode::CONFLICT);
    assert_eq!(error["codigo"], "cita_cambio");
    for _ in 0..2 {
        let (estado, vista) = enlace(&p.app, "/cancelacion", &codigo, Some(&visto)).await;
        assert_eq!(estado, StatusCode::OK, "{vista}");
        assert_eq!(vista["estado"], "cancelada");
        assert_eq!(vista["cancelada_por"], "cliente");
    }
    let horas = format!(
        "el-corte/disponibilidad?servicio={}&fecha={fecha}",
        p.servicio
    );
    let (_, libres) = ver(&p.app, &horas).await;
    assert_eq!(libres["horas"][0], "09:00", "{libres}");
    let auditadas: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM auditoria
         WHERE accion IN ('cita_cancelada', 'asistencia_confirmada') AND usuario_id IS NULL",
    )
    .fetch_one(&p.dueno)
    .await
    .unwrap();
    assert_eq!(auditadas, 2);

    let alterado = format!(
        "{}{}",
        &codigo[..85],
        if codigo.ends_with('A') { "Q" } else { "A" }
    );
    for malo in [alterado.as_str(), "", "cualquiera"] {
        let (estado, error) = enlace(&p.app, "", malo, None).await;
        assert_eq!(estado, StatusCode::NOT_FOUND, "{malo}");
        assert_eq!(error["codigo"], "cita_no_encontrada");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn fuera_de_plazo_no_se_cancela_y_suspendida_sigue_abriendo(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    let (codigo, _) = con_enlace(&p).await;
    sqlx::raw_sql(
        "UPDATE cita SET periodo = tstzrange(now() + interval '1 hour',
                                             now() + interval '90 minutes');
         UPDATE barberia SET suspendida_en = now();",
    )
    .execute(&p.dueno)
    .await
    .unwrap();
    let (estado, vista) = enlace(&p.app, "", &codigo, None).await;
    assert_eq!(estado, StatusCode::OK, "{vista}");
    assert_eq!(vista["en_plazo"], false);
    assert_eq!(vista["movida"], true);
    let visto = json!({"visto": vista["inicio_utc"]});
    let (estado, error) = enlace(&p.app, "/cancelacion", &codigo, Some(&visto)).await;
    assert_eq!(estado, StatusCode::CONFLICT);
    assert_eq!(error["codigo"], "plazo_vencido");
    let (estado, vista) = enlace(&p.app, "/asistencia", &codigo, Some(&visto)).await;
    assert_eq!((estado, &vista["asiste"]), (StatusCode::OK, &json!(true)));
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_enlace_de_un_cliente_anonimizado_no_abre(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    let (codigo, _) = con_enlace(&p).await;
    // Ya cancelada: con citas por venir no se anonimiza.
    sqlx::raw_sql(
        "UPDATE cita SET estado = 'cancelada', cancelada_por = 'dueno';
         SELECT set_config('app.barberia_id', barberia_id::text, false),
                set_config('app.dueno', 'si', false),
                anonimizar_cliente(id)
         FROM cliente;",
    )
    .execute(&p.dueno)
    .await
    .unwrap();

    let (estado, error) = enlace(&p.app, "", &codigo, None).await;

    assert_eq!(estado, StatusCode::NOT_FOUND, "{error}");
    assert_eq!(error["codigo"], "cita_no_encontrada");
}

#[sqlx::test(migrations = "../../migrations")]
async fn desde_el_enlace_se_califica_la_cita_atendida(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    let (codigo, _) = con_enlace(&p).await;
    let pedido = json!({"estrellas": 4, "comentario": "Muy bien"});
    let ruta = "/calificacion";

    let (estado, error) = enlace(&p.app, ruta, &codigo, Some(&pedido)).await;
    assert_eq!(estado, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["codigo"], "cita_no_calificable");

    // Atendida hoy: el plazo se cuenta desde la fecha de la cita.
    sqlx::query(
        "UPDATE cita SET estado = 'completada',
                periodo = tstzrange(now() - interval '1 hour', now())",
    )
    .execute(&p.dueno)
    .await
    .unwrap();
    let (_, vista) = enlace(&p.app, "", &codigo, None).await;
    assert_eq!(vista["calificable"], "disponible");
    assert_eq!(vista["calificacion"], Value::Null);

    let (estado, vista) = enlace(&p.app, ruta, &codigo, Some(&pedido)).await;
    assert_eq!(estado, StatusCode::OK, "{vista}");
    assert_eq!(vista["calificable"], "hecha");
    assert_eq!(vista["calificacion"]["estrellas"], 4);
    let (estado, _) = enlace(&p.app, ruta, &codigo, Some(&pedido)).await;
    assert_eq!(estado, StatusCode::OK);
    let fila: (i64, String) = sqlx::query_as("SELECT count(*), min(nombre) FROM calificacion")
        .fetch_one(&p.dueno)
        .await
        .unwrap();
    assert_eq!(fila, (1, "Camila".to_owned()));
    let anotadas: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM auditoria WHERE accion = 'cita_calificada' AND usuario_id IS NULL",
    )
    .fetch_one(&p.dueno)
    .await
    .unwrap();
    assert_eq!(anotadas, 1);
    let (estado, _) = enlace(&p.app, ruta, &format!("{codigo}x"), Some(&pedido)).await;
    assert_eq!(estado, StatusCode::NOT_FOUND);
}

/// Una cita atendida de ese barbero, ya calificada. `orden` separa los horarios.
async fn calificada(p: &Prueba, orden: i32, estrellas: i16, comentario: &str) {
    sqlx::query(
        "WITH c AS (
             INSERT INTO cita (barberia_id, barbero_id, servicio_id, periodo, estado, precio,
                               duracion_min, nombre, apellido, clave)
             SELECT b.barberia_id, b.id, s.id,
                    tstzrange(now() - make_interval(hours => $1), now() - make_interval(hours => $1, mins => -30)),
                    'completada', 1000, 30, 'Ana', 'Secreta', gen_random_uuid()
             FROM barbero b JOIN servicio s ON s.barberia_id = b.barberia_id LIMIT 1
             RETURNING id, barberia_id, barbero_id)
         INSERT INTO calificacion (cita_id, barberia_id, barbero_id, estrellas, nombre, comentario,
                                   creada_en)
         SELECT id, barberia_id, barbero_id, $2, 'Ana', $3, now() - make_interval(hours => $1)
         FROM c",
    )
    .bind(orden)
    .bind(estrellas)
    .bind(comentario)
    .execute(&p.dueno)
    .await
    .unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_publico_ve_promedio_y_comentarios(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let (_, portada) = ver(&p.app, "el-corte").await;
    let barbero = &portada["barberos"][0];
    assert_eq!(barbero["promedio"], Value::Null);
    assert_eq!(barbero["calificaciones"], 0);
    let ruta = format!(
        "el-corte/barberos/{}/calificaciones",
        barbero["identificador"].as_str().unwrap()
    );

    calificada(&p, 1, 5, "Excelente").await;
    calificada(&p, 2, 4, "Oculto").await;
    calificada(&p, 3, 4, "").await;
    sqlx::query("UPDATE calificacion SET oculta_en = now() WHERE comentario = 'Oculto'")
        .execute(&p.dueno)
        .await
        .unwrap();
    let (_, portada) = ver(&p.app, "el-corte").await;
    assert_eq!(portada["barberos"][0]["promedio"], 4.3);
    assert_eq!(portada["barberos"][0]["calificaciones"], 3);

    let (estado, lista) = ver(&p.app, &ruta).await;
    assert_eq!(estado, StatusCode::OK, "{lista}");
    assert_eq!(lista["total"], 3);
    assert_eq!(lista["promedio"], 4.3);
    assert_eq!(lista["hay_mas"], false);
    assert_eq!(lista["lista"][0]["comentario"], "Excelente");
    assert_eq!(lista["lista"][1]["comentario"], "");
    assert_eq!(lista["lista"][0]["mes"].as_str().unwrap().len(), 7);
    let texto = lista.to_string();
    assert!(
        !texto.contains("Oculto") && !texto.contains("Secreta"),
        "{texto}"
    );

    // Una cita que deja de estar atendida no cuenta ni se ve.
    sqlx::query(
        "UPDATE cita SET estado = 'confirmada'
         WHERE id IN (SELECT cita_id FROM calificacion WHERE comentario = 'Excelente')",
    )
    .execute(&p.dueno)
    .await
    .unwrap();
    let (_, lista) = ver(&p.app, &ruta).await;
    assert_eq!(lista["total"], 2);
    assert_eq!(lista["promedio"], 4.0);

    for orden in 4..13 {
        calificada(&p, orden, 5, "").await;
    }
    let (_, primera) = ver(&p.app, &ruta).await;
    assert_eq!(primera["lista"].as_array().unwrap().len(), 10);
    assert_eq!(primera["hay_mas"], true);
    let (_, segunda) = ver(&p.app, &format!("{ruta}?pagina=1")).await;
    assert_eq!(segunda["lista"].as_array().unwrap().len(), 1);
    assert_eq!(segunda["hay_mas"], false);

    let (estado, _) = ver(&p.app, "el-corte/barberos/nadie/calificaciones").await;
    assert_eq!(estado, StatusCode::NOT_FOUND);
}

async fn horas_de_cita(app: &Router, codigo: &str, consulta: &str) -> (StatusCode, Value) {
    let peticion = Request::get(format!("/v1/publico/cita/disponibilidad?{consulta}"))
        .header("x-codigo-cita", codigo)
        .body(Body::empty())
        .unwrap();
    enviar(app, peticion).await
}

#[sqlx::test(migrations = "../../migrations")]
async fn las_horas_para_cambiar_no_cuentan_la_propia_cita(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    sqlx::query("UPDATE servicio SET duracion_min = 60")
        .execute(&p.dueno)
        .await
        .unwrap();
    let (codigo, fecha) = con_enlace(&p).await;
    let (_, vista) = enlace(&p.app, "", &codigo, None).await;
    assert_eq!(vista["servicio_id"], json!(p.servicio));
    assert_eq!(vista["recibe_reservas"], true);

    // Sin la cita propia, 09:00 y 09:30 siguen libres.
    let (estado, r) = horas_de_cita(&p.app, &codigo, &format!("fecha={fecha}")).await;
    assert_eq!(estado, StatusCode::OK, "{r}");
    assert_eq!(
        (&r["horas"][0], &r["horas"][1]),
        (&json!("09:00"), &json!("09:30"))
    );

    let ajeno: Uuid = sqlx::query_scalar(
        "SELECT b.id FROM barbero b JOIN barberia n ON n.id = b.barberia_id WHERE n.slug = 'otra'",
    )
    .fetch_one(&p.dueno)
    .await
    .unwrap();
    let consulta = format!("barbero={ajeno}&fecha={fecha}");
    let (estado, r) = horas_de_cita(&p.app, &codigo, &consulta).await;
    assert_eq!(
        (estado, &r["campo"]),
        (StatusCode::UNPROCESSABLE_ENTITY, &json!("barbero"))
    );
    let (estado, _) = horas_de_cita(&p.app, "cualquiera", &format!("fecha={fecha}")).await;
    assert_eq!(estado, StatusCode::NOT_FOUND);
    sqlx::query("UPDATE barberia SET suspendida_en = now()")
        .execute(&p.dueno)
        .await
        .unwrap();
    let (estado, r) = horas_de_cita(&p.app, &codigo, &format!("fecha={fecha}")).await;
    assert_eq!(
        (estado, &r["codigo"]),
        (StatusCode::CONFLICT, &json!("no_recibe_reservas"))
    );
}

async fn cambiar(app: &Router, codigo: &str, vista: &Value, hora: &str) -> (StatusCode, Value) {
    let cuerpo = json!({"barbero": null, "fecha": vista["fecha"], "hora": hora,
        "visto": {"barbero": vista["barbero_id"], "fecha": vista["fecha"], "hora": vista["hora"]}});
    let peticion = Request::put("/v1/publico/cita/horario")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-codigo-cita", codigo)
        .body(Body::from(cuerpo.to_string()))
        .unwrap();
    enviar(app, peticion).await
}

#[sqlx::test(migrations = "../../migrations")]
async fn desde_el_enlace_se_cambia_la_hora(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    sqlx::query("UPDATE servicio SET duracion_min = 60")
        .execute(&p.dueno)
        .await
        .unwrap();
    let (codigo, _) = con_enlace(&p).await;
    let (_, antes) = enlace(&p.app, "", &codigo, None).await;
    let visto = json!({"visto": antes["inicio_utc"]});
    enlace(&p.app, "/asistencia", &codigo, Some(&visto)).await;
    // El catálogo cambió y la barbería ya no confirma sola.
    sqlx::raw_sql(
        "UPDATE servicio SET precio = 99000, duracion_min = 30;
         UPDATE barberia SET confirma_sola = false;",
    )
    .execute(&p.dueno)
    .await
    .unwrap();

    // Media hora después: se cruza con la propia cita y aun así entra.
    for _ in 0..2 {
        let (estado, vista) = cambiar(&p.app, &codigo, &antes, "09:30").await;
        assert_eq!(estado, StatusCode::OK, "{vista}");
        assert_eq!(vista["hora"], "09:30");
        assert_eq!(vista["estado"], "reservada");
        assert_eq!(vista["asiste"], false);
        assert_eq!(vista["movida"], false);
        assert_eq!(
            (&vista["precio"], &vista["duracion_min"]),
            (&json!(20000), &json!(60))
        );
    }
    let (estado, error) = cambiar(&p.app, &codigo, &antes, "11:00").await;
    assert_eq!(
        (estado, &error["codigo"]),
        (StatusCode::CONFLICT, &json!("cita_cambio"))
    );
    let auditadas: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM auditoria
         WHERE accion = 'cita_hora_cambiada' AND usuario_id IS NULL",
    )
    .fetch_one(&p.dueno)
    .await
    .unwrap();
    assert_eq!(auditadas, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn de_dos_cambios_a_la_misma_hora_entra_uno(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    let (uno, fecha) = con_enlace(&p).await;
    let mut otra = solicitud(p.servicio, &fecha);
    otra["hora"] = json!("10:00");
    otra["celular"] = json!("300 000 0001");
    let (_, creada) = reservar(&p.app, "el-corte", Some(Uuid::new_v4()), &otra, None).await;
    let dos = creada["codigo"].as_str().unwrap().to_owned();
    let (_, vista_uno) = enlace(&p.app, "", &uno, None).await;
    let (_, vista_dos) = enlace(&p.app, "", &dos, None).await;

    let (a, b) = tokio::join!(
        cambiar(&p.app, &uno, &vista_uno, "12:00"),
        cambiar(&p.app, &dos, &vista_dos, "12:00")
    );

    let (ganada, perdida) = if a.0 == StatusCode::OK {
        (a, b)
    } else {
        (b, a)
    };
    assert_eq!(ganada.0, StatusCode::OK, "{}", ganada.1);
    assert_eq!(perdida.1["codigo"], "franja_ocupada");
    let horas: Vec<String> = sqlx::query_scalar(
        "SELECT to_char(lower(periodo) AT TIME ZONE 'America/Bogota', 'HH24:MI')
         FROM cita WHERE estado = 'confirmada' ORDER BY 1",
    )
    .fetch_all(&p.dueno)
    .await
    .unwrap();
    assert_eq!(horas.len(), 2);
    assert!(horas.contains(&"12:00".to_owned()), "{horas:?}");
    assert!(horas[0] == "09:00" || horas[0] == "10:00", "{horas:?}");
}

/// Un segundo servicio de «el-corte», que su barbero hace o no.
async fn barba(dueno: &PgPool, la_hace: bool) -> Uuid {
    let barba = id(
        dueno,
        "INSERT INTO servicio (barberia_id, nombre, duracion_min, precio)
         SELECT id, 'Barba', 30, 10000 FROM barberia WHERE slug = 'el-corte' RETURNING id"
            .into(),
    )
    .await;
    if la_hace {
        sqlx::query(
            "INSERT INTO barbero_servicio
             SELECT s.barberia_id, b.id, s.id FROM servicio s
             JOIN barbero b ON b.barberia_id = s.barberia_id WHERE s.id = $1",
        )
        .bind(barba)
        .execute(dueno)
        .await
        .unwrap();
    }
    barba
}

#[sqlx::test(migrations = "../../migrations")]
async fn se_reservan_varios_servicios_en_un_bloque(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    let barba = barba(&p.dueno, true).await;
    let fecha = fecha_futura(&p.app).await;
    let mut cuerpo = solicitud(p.servicio, &fecha);
    cuerpo["servicios"] = json!([p.servicio, barba]);
    let clave = Uuid::new_v4();
    let (estado, cita) = reservar(&p.app, "el-corte", Some(clave), &cuerpo, None).await;
    assert_eq!(estado, StatusCode::CREATED, "{cita}");
    assert_eq!(cita["servicio"], "Corte + Barba");
    assert_eq!(
        (&cita["precio"], &cita["duracion_min"]),
        (&json!(30000), &json!(60))
    );
    let (_, repetida) = reservar(&p.app, "el-corte", Some(clave), &cuerpo, None).await;
    assert_eq!(repetida["servicio"], "Corte + Barba");

    // El bloque entero queda ocupado: a las 09:30 ya no cabe nadie.
    let ruta = format!(
        "el-corte/disponibilidad?servicios={},{barba}&fecha={fecha}",
        p.servicio
    );
    let (estado, r) = ver(&p.app, &ruta).await;
    assert_eq!(
        (estado, &r["horas"][0]),
        (StatusCode::OK, &json!("10:00")),
        "{r}"
    );

    // Desde el enlace se ven los dos, y al cambiar la hora se conservan.
    let codigo = cita["codigo"].as_str().unwrap();
    let (_, antes) = enlace(&p.app, "", codigo, None).await;
    assert_eq!(antes["servicios"], json!([p.servicio, barba]));
    let (estado, despues) = cambiar(&p.app, codigo, &antes, "11:00").await;
    assert_eq!(estado, StatusCode::OK, "{despues}");
    assert_eq!(
        (
            &despues["servicio"],
            &despues["precio"],
            &despues["duracion_min"]
        ),
        (&json!("Corte + Barba"), &json!(30000), &json!(60))
    );
    let filas: i64 = sqlx::query_scalar("SELECT count(*) FROM cita_servicio")
        .fetch_one(&p.dueno)
        .await
        .unwrap();
    assert_eq!(filas, 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn no_se_reserva_una_combinacion_que_nadie_hace(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    let barba = barba(&p.dueno, false).await;
    let fecha = fecha_futura(&p.app).await;
    let ruta = format!(
        "el-corte/disponibilidad?servicios={},{barba}&fecha={fecha}",
        p.servicio
    );
    let (estado, r) = ver(&p.app, &ruta).await;
    assert_eq!((estado, &r["horas"]), (StatusCode::OK, &json!([])), "{r}");
    let cinco: Vec<Uuid> = (0..5).map(|_| Uuid::new_v4()).collect();
    for malos in [
        json!([p.servicio, p.servicio]),
        json!(cinco),
        json!([p.ajeno]),
    ] {
        let mut cuerpo = solicitud(p.servicio, &fecha);
        cuerpo["servicios"] = malos.clone();
        let (estado, r) = reservar(&p.app, "el-corte", Some(Uuid::new_v4()), &cuerpo, None).await;
        assert_eq!(
            (estado, &r["campo"]),
            (StatusCode::UNPROCESSABLE_ENTITY, &json!("servicio")),
            "{malos}"
        );
    }
    let mut cuerpo = solicitud(p.servicio, &fecha);
    cuerpo["servicios"] = json!([p.servicio, barba]);
    let (estado, _) = reservar(&p.app, "el-corte", Some(Uuid::new_v4()), &cuerpo, None).await;
    assert_ne!(estado, StatusCode::CREATED);
}

async fn anotarse(app: &Router, cuerpo: &Value) -> (StatusCode, Value) {
    let peticion = Request::post("/v1/publico/barberias/el-corte/espera")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(cuerpo.to_string()))
        .unwrap();
    enviar(app, peticion).await
}

fn espera(servicio: Uuid, fecha: &str, celular: &str) -> Value {
    json!({"servicios": [servicio], "barbero": null, "fecha": fecha, "nombre": " Camila ",
           "celular": celular, "autoriza": true, "turnstile": "ok"})
}

/// Un permiso de todo el día llena el día sin tener que sembrar citas: no sirve, porque
/// entonces no se atiende. Por eso se llena con citas de 9 a 6.
async fn llenar(p: &Prueba, fecha: &str) {
    sqlx::query(
        "INSERT INTO cita (barberia_id, barbero_id, servicio_id, periodo, estado, precio,
             duracion_min, nombre, apellido, nota, clave, autorizacion_version)
         SELECT s.barberia_id, b.id, s.id,
             tstzrange(($2::text::date + time '09:00') AT TIME ZONE 'America/Bogota',
                       ($2::text::date + time '18:00') AT TIME ZONE 'America/Bogota'),
             'confirmada', 0, 480, 'Lleno', 'Lleno', '', gen_random_uuid(), 'v'
         FROM servicio s JOIN barbero b ON b.barberia_id = s.barberia_id WHERE s.id = $1",
    )
    .bind(p.servicio)
    .bind(fecha)
    .execute(&p.dueno)
    .await
    .unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn solo_se_anota_en_un_dia_lleno(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let fecha = fecha_futura(&p.app).await;
    let horas = format!(
        "el-corte/disponibilidad?servicio={}&fecha={fecha}",
        p.servicio
    );
    assert_eq!(ver(&p.app, &horas).await.1["espera"], false);
    let pedido = espera(p.servicio, &fecha, "300 000 0000");
    let (estado, cuerpo) = anotarse(&p.app, &pedido).await;
    assert_eq!(
        (estado, &cuerpo["codigo"]),
        (StatusCode::CONFLICT, &json!("hay_cupo"))
    );

    llenar(&p, &fecha).await;
    let (_, llenas) = ver(&p.app, &horas).await;
    assert_eq!(
        (&llenas["horas"], &llenas["espera"]),
        (&json!([]), &json!(true))
    );
    for _ in 0..2 {
        let (estado, cuerpo) = anotarse(&p.app, &pedido).await;
        assert_eq!(estado, StatusCode::CREATED, "{cuerpo}");
    }
    let filas: Vec<(String, String)> = sqlx::query_as("SELECT nombre, celular FROM espera")
        .fetch_all(&p.dueno)
        .await
        .unwrap();
    assert_eq!(filas, [("Camila".to_owned(), "+573000000000".to_owned())]);

    // Un día sin atención: nadie tiene jornada.
    sqlx::query("DELETE FROM jornada")
        .execute(&p.dueno)
        .await
        .unwrap();
    assert_eq!(ver(&p.app, &horas).await.1["espera"], false);
}

#[sqlx::test(migrations = "../../migrations")]
async fn la_espera_tiene_tope_y_borra_los_dias_pasados(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    let fecha = fecha_futura(&p.app).await;
    sqlx::query(
        "INSERT INTO espera (barberia_id, fecha, nombre, celular, servicios,
             autorizacion_version)
         SELECT barberia_id, current_date + d, 'Camila', '+573000000000', ARRAY[id], 'v'
         FROM servicio, unnest(ARRAY[-2, 20, 21, 22]) d WHERE id = $1",
    )
    .bind(p.servicio)
    .execute(&p.dueno)
    .await
    .unwrap();
    llenar(&p, &fecha).await;

    let pedido = espera(p.servicio, &fecha, "3000000000");
    let (estado, cuerpo) = anotarse(&p.app, &pedido).await;
    assert_eq!(estado, StatusCode::TOO_MANY_REQUESTS, "{cuerpo}");
    assert_eq!(cuerpo["codigo"], "limite_de_espera");
    let quedan: i64 = sqlx::query_scalar("SELECT count(*) FROM espera WHERE fecha < current_date")
        .fetch_one(&p.dueno)
        .await
        .unwrap();
    assert_eq!(quedan, 0, "la limpieza se queda aunque se llegue al tope");
}
