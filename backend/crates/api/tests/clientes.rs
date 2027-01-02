//! Clientes de punta a punta. PostgreSQL real.

use std::sync::Arc;

use application::{Clientes, IdentidadExterna, Identidades, TokenInvalido, VerificadorIdentidad};
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use infrastructure::postgres::RepositorioPostgres;
use infrastructure::reloj::RelojSistema;
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use tower::ServiceExt;
use uuid::Uuid;

const ANA: &str = "ana@b.co";
const SANTI: &str = "santi@b.co";
const LUIS: &str = "luis@b.co";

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

async fn id(base: &PgPool, sentencia: String) -> Uuid {
    sqlx::query_scalar(AssertSqlSafe(sentencia))
        .fetch_one(base)
        .await
        .unwrap()
}

/// Guarda las marcas; la primera vez puede fallar.
#[derive(Default)]
struct Marcas {
    hechas: std::sync::Mutex<Vec<(Uuid, Uuid)>>,
    fallar: std::sync::atomic::AtomicBool,
}

#[async_trait]
impl application::RegistroDeBorrados for Marcas {
    async fn anotar(
        &self,
        barberia: Uuid,
        cliente: Uuid,
    ) -> Result<(), application::ErrorRepositorio> {
        if self.fallar.swap(false, std::sync::atomic::Ordering::SeqCst) {
            return Err(application::ErrorRepositorio("sin R2".into()));
        }
        self.hechas.lock().unwrap().push((barberia, cliente));
        Ok(())
    }
}

struct Prueba {
    app: Router,
    marcas: Arc<Marcas>,
    dueno: PgPool,
    mia: String,
    ajena: String,
    camila: Uuid,
    /// De Santiago, ya atendida.
    cita: Uuid,
    /// De Mateo, de otra persona.
    de_mateo: Uuid,
}

async fn preparar(opciones: PgConnectOptions) -> Prueba {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let mut barberias = Vec::new();
    for (slug, correo) in [("la-mia", ANA), ("la-ajena", LUIS)] {
        let barberia = id(
            &dueno,
            format!(
                "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
             VALUES ('{slug}', '{slug}', 'America/Bogota', 'COP', current_date + 7) RETURNING id"
            ),
        )
        .await;
        id(
            &dueno,
            format!(
                "INSERT INTO membresia (barberia_id, correo, rol)
             VALUES ('{barberia}', '{correo}', 'dueno') RETURNING id"
            ),
        )
        .await;
        barberias.push(barberia);
    }
    let mia = barberias[0];
    let sede = id(
        &dueno,
        format!("INSERT INTO sede (barberia_id, nombre) VALUES ('{mia}', 'P') RETURNING id"),
    )
    .await;
    let servicio = id(
        &dueno,
        format!(
            "INSERT INTO servicio (barberia_id, nombre, duracion_min, precio)
         VALUES ('{mia}', 'Corte', 30, 20000) RETURNING id"
        ),
    )
    .await;
    let cuenta = id(
        &dueno,
        format!(
            "INSERT INTO membresia (barberia_id, correo, rol)
         VALUES ('{mia}', '{SANTI}', 'barbero') RETURNING id"
        ),
    )
    .await;
    let mut citas = Vec::new();
    let mut fichas = Vec::new();
    for (i, (barbero, membresia, nombre)) in [
        ("Santiago", format!("'{cuenta}'"), "Camila"),
        ("Mateo", "NULL".to_owned(), "Julián"),
    ]
    .into_iter()
    .enumerate()
    {
        let ficha = id(
            &dueno,
            format!(
                "INSERT INTO barbero (barberia_id, sede_id, membresia_id, nombre, color)
             VALUES ('{mia}', '{sede}', {membresia}, '{barbero}', {i}) RETURNING id"
            ),
        )
        .await;
        let cliente = id(
            &dueno,
            format!(
                "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
             VALUES ('{mia}', '{nombre}', 'Pérez', '+57300000000{i}') RETURNING id"
            ),
        )
        .await;
        citas.push(
            id(
                &dueno,
                format!(
            "INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo, estado,
                 precio, duracion_min, nombre, apellido, nota, clave, autorizacion_version)
             VALUES ('{mia}', '{ficha}', '{servicio}', '{cliente}',
                 tstzrange('2020-01-06 1{i}:00-05', '2020-01-06 1{i}:30-05'), 'completada',
                 20000, 30, '{nombre}', 'Pérez', 'Sin máquina', gen_random_uuid(), 'v')
             RETURNING id"
        ),
            )
            .await,
        );
        fichas.push(cliente);
    }
    let api = PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
        .await
        .unwrap();
    let identidades = Arc::new(Identidades::new(
        Arc::new(Verificador),
        Arc::new(RepositorioPostgres::new(api.clone())),
        Arc::new(RelojSistema),
    ));
    let marcas = Arc::new(Marcas::default());
    let clientes = Clientes::new(
        identidades,
        Arc::new(RepositorioPostgres::new(api)),
        marcas.clone(),
    );
    Prueba {
        app: api::clientes(Arc::new(clientes)),
        marcas,
        mia: format!("/v1/barberias/{mia}"),
        ajena: format!("/v1/barberias/{}", barberias[1]),
        dueno,
        camila: fichas[0],
        cita: citas[0],
        de_mateo: citas[1],
    }
}

impl Prueba {
    async fn pedir(
        &self,
        metodo: Method,
        quien: &str,
        ruta: &str,
        cuerpo: Value,
    ) -> (StatusCode, Value) {
        let peticion = Request::builder()
            .method(metodo)
            .uri(ruta)
            .header(header::AUTHORIZATION, format!("Bearer {quien}"))
            .header(header::CONTENT_TYPE, "application/json")
            .header("idempotency-key", Uuid::new_v4().to_string())
            .body(Body::from(cuerpo.to_string()))
            .unwrap();
        let respuesta = self.app.clone().oneshot(peticion).await.unwrap();
        let estado = respuesta.status();
        let bytes = respuesta.into_body().collect().await.unwrap().to_bytes();
        (
            estado,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn ver(&self, quien: &str, ruta: &str) -> (StatusCode, Value) {
        self.pedir(Method::GET, quien, ruta, Value::Null).await
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_dueno_busca_y_abre_la_ficha(_: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;

    for buscar in ["camila", "PEREZ", "3000000000"] {
        let (estado, lista) = p
            .ver(ANA, &format!("{}/clientes?buscar={buscar}", p.mia))
            .await;
        assert_eq!(estado, StatusCode::OK);
        assert!(
            !lista["clientes"].as_array().unwrap().is_empty(),
            "{buscar}"
        );
    }
    let (_, ficha) = p
        .ver(ANA, &format!("{}/clientes/{}", p.mia, p.camila))
        .await;
    assert_eq!(ficha["resumen"]["barbero"], "Santiago");
    assert_eq!(ficha["resumen"]["ultima_visita"], "2020-01-06");
    assert_eq!(ficha["citas"][0]["precio"], 20000);
    assert_eq!(ficha["citas"][0]["por_venir"], false);
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_barbero_solo_anota_en_sus_citas(_: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let ficha = format!("{}/clientes/{}", p.mia, p.camila);

    for (metodo, ruta) in [
        (Method::GET, format!("{}/clientes", p.mia)),
        (Method::GET, ficha.clone()),
        (Method::DELETE, ficha),
    ] {
        let (estado, _) = p.pedir(metodo, SANTI, &ruta, Value::Null).await;
        assert_eq!(estado, StatusCode::FORBIDDEN, "{ruta}");
    }
    let ajena = format!("{}/citas/{}/nota", p.mia, p.de_mateo);
    assert_eq!(p.ver(SANTI, &ajena).await.0, StatusCode::NOT_FOUND);

    let mia = format!("{}/citas/{}/nota", p.mia, p.cita);
    let (estado, nota) = p
        .pedir(
            Method::PUT,
            SANTI,
            &mia,
            json!({"vista": "", "nota": " Tijera arriba "}),
        )
        .await;
    assert_eq!(
        (estado, &nota["texto"]),
        (StatusCode::OK, &json!("Tijera arriba"))
    );
    assert_eq!(nota["autor"], "Santiago");

    // Ana escribía sobre la nota vacía.
    let (estado, error) = p
        .pedir(Method::PUT, ANA, &mia, json!({"vista": "", "nota": "Otra"}))
        .await;
    assert_eq!(
        (estado, &error["codigo"]),
        (StatusCode::CONFLICT, &json!("nota_cambio"))
    );
    assert_eq!(p.ver(ANA, &mia).await.1["texto"], "Tijera arriba");

    let (estado, _) = p
        .pedir(
            Method::PUT,
            ANA,
            &mia,
            json!({"vista": "Tijera arriba", "nota": "a".repeat(301)}),
        )
        .await;
    assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = "../../migrations")]
async fn anonimizar_no_deja_datos(_: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let ficha = format!("{}/clientes/{}", p.mia, p.camila);

    // Desde la otra barbería no existe.
    let cruzada = format!("{}/clientes/{}", p.ajena, p.camila);
    assert_eq!(p.ver(LUIS, &cruzada).await.0, StatusCode::NOT_FOUND);
    let (estado, _) = p.pedir(Method::DELETE, LUIS, &cruzada, Value::Null).await;
    assert_eq!(estado, StatusCode::NOT_FOUND);

    let (estado, _) = p.pedir(Method::DELETE, ANA, &ficha, Value::Null).await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(p.ver(ANA, &ficha).await.0, StatusCode::NOT_FOUND);
    let restos: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM (
             SELECT nombre || apellido || nota AS t FROM cita WHERE id = $1
             UNION ALL SELECT detalle::text FROM auditoria) x
         WHERE t ~ 'Camila|Sin máquina|3000000000'",
    )
    .bind(p.cita)
    .fetch_one(&p.dueno)
    .await
    .unwrap();
    assert_eq!(restos, 0);
    let nota = format!("{}/citas/{}/nota", p.mia, p.cita);
    assert_eq!(p.ver(ANA, &nota).await.1["con_ficha"], false);
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_borrado_deja_marca_y_el_reintento_la_repone(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    let clave = Uuid::new_v4().to_string();
    let borrar = || {
        let peticion = Request::builder()
            .method(Method::DELETE)
            .uri(format!("{}/clientes/{}", p.mia, p.camila))
            .header(header::AUTHORIZATION, format!("Bearer {ANA}"))
            .header("idempotency-key", &clave)
            .body(Body::empty())
            .unwrap();
        let app = p.app.clone();
        async move { app.oneshot(peticion).await.unwrap().status() }
    };
    p.marcas
        .fallar
        .store(true, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(borrar().await, StatusCode::SERVICE_UNAVAILABLE);
    assert!(p.marcas.hechas.lock().unwrap().is_empty());
    assert_eq!(borrar().await, StatusCode::OK);
    let hechas = p.marcas.hechas.lock().unwrap().clone();
    assert_eq!(hechas.len(), 1);
    assert_eq!(hechas[0].1, p.camila);
    assert!(p.mia.ends_with(&hechas[0].0.to_string()));
}

#[sqlx::test(migrations = "../../migrations")]
async fn la_lista_cuenta_todas_las_fichas_aunque_se_busque(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;

    let (_, todas) = p.ver(ANA, &format!("{}/clientes", p.mia)).await;
    let cuantas = todas["clientes"].as_array().unwrap().len();
    assert_eq!(todas["total"], cuantas);

    let (_, ninguna) = p
        .ver(ANA, &format!("{}/clientes?buscar=nadie", p.mia))
        .await;
    assert_eq!(ninguna["clientes"].as_array().unwrap().len(), 0);
    assert_eq!(ninguna["total"], cuantas);
}

#[sqlx::test(migrations = "../../migrations")]
async fn editar_corrige_la_ficha_sus_citas_y_calificaciones(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    let ficha = format!("{}/clientes/{}", p.mia, p.camila);
    // El papá que reservó para el hijo desde el mismo celular.
    sqlx::query(
        "INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo, estado,
             precio, duracion_min, nombre, apellido, nota, clave, autorizacion_version)
         SELECT barberia_id, barbero_id, servicio_id, cliente_id,
             tstzrange('2020-01-07 10:00-05', '2020-01-07 10:30-05'), estado, precio,
             duracion_min, 'Tomás', apellido, '', gen_random_uuid(), 'v'
         FROM cita WHERE id = $1",
    )
    .bind(p.cita)
    .execute(&p.dueno)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO calificacion (cita_id, barberia_id, barbero_id, estrellas, nombre)
         SELECT id, barberia_id, barbero_id, 5, 'Camila' FROM cita WHERE id = $1",
    )
    .bind(p.cita)
    .execute(&p.dueno)
    .await
    .unwrap();

    let (estado, cuerpo) = p
        .pedir(
            Method::PUT,
            ANA,
            &ficha,
            json!({"nombre": " María José ", "apellido": "", "celular": "310 999 8877"}),
        )
        .await;
    assert_eq!((estado, &cuerpo["editado"]), (StatusCode::OK, &json!(true)));

    let (_, nueva) = p.ver(ANA, &ficha).await;
    assert_eq!(nueva["nombre"], "María José");
    assert_eq!(nueva["apellido"], "");
    assert_eq!(nueva["celular"], "+573109998877");
    let citas: Vec<(String, String)> = sqlx::query_as(
        "SELECT nombre, apellido FROM cita WHERE cliente_id = $1 ORDER BY lower(periodo)",
    )
    .bind(p.camila)
    .fetch_all(&p.dueno)
    .await
    .unwrap();
    assert_eq!(
        citas,
        [
            ("María José".to_owned(), String::new()),
            ("Tomás".to_owned(), "Pérez".to_owned())
        ]
    );
    let calificada: String = sqlx::query_scalar("SELECT nombre FROM calificacion")
        .fetch_one(&p.dueno)
        .await
        .unwrap();
    assert_eq!(calificada, "María");
    let anotado: String =
        sqlx::query_scalar("SELECT detalle::text FROM auditoria WHERE accion = 'cliente_editado'")
            .fetch_one(&p.dueno)
            .await
            .unwrap();
    assert!(!anotado.contains("María") && !anotado.contains("3109998877"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn un_celular_de_otra_ficha_no_cambia_nada(_: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let ficha = format!("{}/clientes/{}", p.mia, p.camila);

    let (estado, error) = p
        .pedir(
            Method::PUT,
            ANA,
            &ficha,
            json!({"nombre": "Otra", "apellido": "", "celular": "+573000000001"}),
        )
        .await;
    assert_eq!(estado, StatusCode::CONFLICT);
    assert_eq!(error["codigo"], "celular_repetido");
    assert_eq!(error["de"], "Julián Pérez");
    let (_, igual) = p.ver(ANA, &ficha).await;
    assert_eq!(igual["nombre"], "Camila");
    assert_eq!(igual["celular"], "+573000000000");
}

#[sqlx::test(migrations = "../../migrations")]
async fn solo_edita_el_dueno_de_esa_barberia(_: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    let ficha = format!("{}/clientes/{}", p.mia, p.camila);
    let cruzada = format!("{}/clientes/{}", p.ajena, p.camila);
    let bueno = json!({"nombre": "Otra", "apellido": "", "celular": "3109998877"});

    for (quien, ruta, esperado) in [
        (SANTI, &ficha, StatusCode::FORBIDDEN),
        (LUIS, &cruzada, StatusCode::NOT_FOUND),
    ] {
        let (estado, _) = p.pedir(Method::PUT, quien, ruta, bueno.clone()).await;
        assert_eq!(estado, esperado, "{quien}");
    }
    let largo = "a".repeat(81);
    for (campo, cuerpo) in [
        (
            "nombre",
            json!({"nombre": " ", "apellido": "", "celular": "3109998877"}),
        ),
        (
            "apellido",
            json!({"nombre": "A", "apellido": largo, "celular": "3109998877"}),
        ),
        (
            "celular",
            json!({"nombre": "A", "apellido": "", "celular": ""}),
        ),
    ] {
        let (estado, error) = p.pedir(Method::PUT, ANA, &ficha, cuerpo).await;
        assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(error["campo"], campo);
    }
    assert_eq!(p.ver(ANA, &ficha).await.1["nombre"], "Camila");
}

impl Prueba {
    /// El archivo tal como llega, con su tipo.
    async fn descargar(&self, quien: &str, barberia: &str) -> (StatusCode, String, String) {
        let peticion = Request::builder()
            .uri(format!("{barberia}/clientes/exportar"))
            .header(header::AUTHORIZATION, format!("Bearer {quien}"))
            .body(Body::empty())
            .unwrap();
        let respuesta = self.app.clone().oneshot(peticion).await.unwrap();
        let estado = respuesta.status();
        let tipo = respuesta.headers()[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .to_owned();
        let bytes = respuesta.into_body().collect().await.unwrap().to_bytes();
        (estado, tipo, String::from_utf8(bytes.to_vec()).unwrap())
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_dueno_descarga_su_lista(_: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;

    let (estado, tipo, archivo) = p.descargar(ANA, &p.mia).await;
    assert_eq!(
        (estado, tipo.as_str()),
        (StatusCode::OK, "text/csv; charset=utf-8")
    );
    let lineas: Vec<&str> = archivo.lines().collect();
    assert_eq!(lineas.len(), 3);
    assert_eq!(
        lineas[1],
        "\"Camila\";\"Pérez\";\"300 000 0000\";\"2020-01-06\";\"1\""
    );
    assert!(lineas[2].starts_with("\"Julián\""));
    let anotado: String = sqlx::query_scalar(
        "SELECT detalle::text FROM auditoria WHERE accion = 'clientes_exportados'",
    )
    .fetch_one(&p.dueno)
    .await
    .unwrap();
    assert!(!anotado.contains("Camila"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn solo_el_dueno_descarga(_: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;

    assert_eq!(p.descargar(SANTI, &p.mia).await.0, StatusCode::FORBIDDEN);
    // La otra barbería no tiene clientes: solo el encabezado.
    let (estado, _, archivo) = p.descargar(LUIS, &p.ajena).await;
    assert_eq!((estado, archivo.lines().count()), (StatusCode::OK, 1));
}
