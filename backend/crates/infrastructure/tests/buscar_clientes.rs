//! Buscar un cliente al agendar (spec 24), con el rol de la API. Solo base local o del CI.

use std::time::{Duration, Instant};

use application::*;
use domain::{Fecha, Rol};
use infrastructure::postgres::RepositorioPostgres;
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use uuid::Uuid;

const CLIENTES: i32 = 5_000;

struct Base {
    dueno: PgPool,
    repo: RepositorioPostgres,
    ana: Miembro,
    santi: Miembro,
    servicio: Uuid,
    suya: Uuid,
    ajena: Uuid,
}

async fn id(base: &PgPool, sentencia: String) -> Uuid {
    sqlx::query_scalar(AssertSqlSafe(sentencia))
        .fetch_one(base)
        .await
        .unwrap()
}

async fn ejecutar(base: &PgPool, sentencia: String) {
    sqlx::raw_sql(AssertSqlSafe(sentencia))
        .execute(base)
        .await
        .unwrap();
}

impl Base {
    /// Santiago tiene cuenta; Mateo no.
    async fn nueva(opciones: PgConnectOptions) -> Self {
        let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
        let barberia = id(
            &dueno,
            "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
             VALUES ('el-corte', 'El Corte', 'America/Bogota', 'COP', current_date) RETURNING id"
                .into(),
        )
        .await;
        let sede = id(
            &dueno,
            format!(
                "INSERT INTO sede (barberia_id, nombre) VALUES ('{barberia}', 'P') RETURNING id"
            ),
        )
        .await;
        let servicio = id(
            &dueno,
            format!(
                "INSERT INTO servicio (barberia_id, nombre, duracion_min, precio)
                 VALUES ('{barberia}', 'Corte', 30, 20000) RETURNING id"
            ),
        )
        .await;
        let usuario = id(
            &dueno,
            "INSERT INTO usuario (correo) VALUES ('santi@b.co') RETURNING id".into(),
        )
        .await;
        let cuenta = id(
            &dueno,
            format!(
                "INSERT INTO membresia (barberia_id, correo, usuario_id, rol)
                 VALUES ('{barberia}', 'santi@b.co', '{usuario}', 'barbero') RETURNING id"
            ),
        )
        .await;
        let mut fichas = Vec::new();
        for (i, (nombre, cuenta)) in [
            ("Santiago", format!("'{cuenta}'")),
            ("Mateo", "NULL".into()),
        ]
        .into_iter()
        .enumerate()
        {
            fichas.push(
                id(
                    &dueno,
                    format!(
                        "INSERT INTO barbero (barberia_id, sede_id, membresia_id, nombre, color)
                         VALUES ('{barberia}', '{sede}', {cuenta}, '{nombre}', {i}) RETURNING id"
                    ),
                )
                .await,
            );
        }
        let ana = Miembro {
            usuario_id: Uuid::new_v4(),
            barberia_id: barberia,
            rol: Rol::Dueno,
            hoy: Fecha::desde_iso("2026-12-28").unwrap(),
            minuto: 0,
        };
        let api = PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
            .await
            .unwrap();
        Self {
            dueno,
            repo: RepositorioPostgres::new(api),
            santi: Miembro {
                usuario_id: usuario,
                rol: Rol::Barbero,
                ..ana
            },
            ana,
            servicio,
            suya: fichas[0],
            ajena: fichas[1],
        }
    }

    /// Un cliente con una cita atendida el día `dia` de enero de 2020.
    async fn cliente(&self, nombre: &str, apellido: &str, celular: &str, barbero: Uuid, dia: u8) {
        let barberia = self.ana.barberia_id;
        let cliente = id(
            &self.dueno,
            format!(
                "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
                 VALUES ('{barberia}', '{nombre}', '{apellido}', '{celular}') RETURNING id"
            ),
        )
        .await;
        ejecutar(
            &self.dueno,
            format!(
                "INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo,
                     estado, precio, duracion_min, nombre, apellido, nota, clave,
                     autorizacion_version)
                 VALUES ('{barberia}', '{barbero}', '{0}', '{cliente}',
                     tstzrange('2020-01-{dia:02} 10:00-05', '2020-01-{dia:02} 10:30-05'),
                     'completada', 20000, 30, '{nombre}', '{apellido}', '', gen_random_uuid(), 'v')",
                self.servicio
            ),
        )
        .await;
    }

    async fn nombres(&self, m: &Miembro, texto: &str, digitos: &str) -> Vec<String> {
        self.repo
            .buscar_clientes(m, texto, digitos)
            .await
            .unwrap()
            .into_iter()
            .map(|c| format!("{} {}", c.nombre, c.apellido))
            .collect()
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn encuentra_sin_tildes_ordena_y_cada_quien_ve_lo_suyo(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = Base::nueva(opciones).await;
    base.cliente("Andrés", "Peña", "+573001110001", base.suya, 2)
        .await;
    base.cliente("Leandro", "Ruiz", "+573001110002", base.suya, 9)
        .await;
    base.cliente("Andrea", "Gil", "+573002220003", base.ajena, 5)
        .await;

    // Primero las palabras que empiezan así, la visita más reciente antes; después el resto.
    assert_eq!(
        base.nombres(&base.ana, "AND", "").await,
        ["Andrea Gil", "Andrés Peña", "Leandro Ruiz"]
    );
    assert_eq!(
        base.nombres(&base.ana, "andres pen", "").await,
        ["Andrés Peña"]
    );
    assert_eq!(base.nombres(&base.ana, "", "222").await, ["Andrea Gil"]);
    assert_eq!(
        base.nombres(&base.santi, "and", "").await,
        ["Andrés Peña", "Leandro Ruiz"]
    );
    assert!(base.nombres(&base.santi, "", "222").await.is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn con_miles_de_clientes_responde_rapido(_: PgPoolOptions, opciones: PgConnectOptions) {
    let base = Base::nueva(opciones).await;
    let barberia = base.ana.barberia_id;
    // Una cita por cliente, sin cruces, repartidas entre los dos barberos.
    ejecutar(
        &base.dueno,
        format!(
            "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
             SELECT '{barberia}', 'Cliente', 'Número ' || i, '+5730' || lpad(i::text, 8, '0')
             FROM generate_series(1, {CLIENTES}) i;
             INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo, estado,
                 precio, duracion_min, nombre, apellido, nota, clave, autorizacion_version)
             SELECT '{barberia}',
                 CASE WHEN n % 2 = 0 THEN '{0}'::uuid ELSE '{1}'::uuid END, '{2}', id,
                 tstzrange(timestamptz '2020-01-01' + n * interval '30 min',
                           timestamptz '2020-01-01' + (n + 1) * interval '30 min'),
                 'completada', 20000, 30, nombre, apellido, '', gen_random_uuid(), 'v'
             FROM (SELECT id, nombre, apellido, row_number() OVER ()::int AS n FROM cliente) x;
             ANALYZE;",
            base.suya, base.ajena, base.servicio
        ),
    )
    .await;

    // El peor caso: todos coinciden y hay que ordenarlos.
    for (quien, miembro) in [("dueño", &base.ana), ("barbero", &base.santi)] {
        base.nombres(miembro, "cli", "").await;
        let inicio = Instant::now();
        let hallados = base.nombres(miembro, "cli", "").await;
        let tardo = inicio.elapsed();
        println!("{quien}: {tardo:?}");
        assert_eq!(hallados.len(), 5);
        assert!(tardo < Duration::from_millis(300), "{quien}: {tardo:?}");
    }
}
