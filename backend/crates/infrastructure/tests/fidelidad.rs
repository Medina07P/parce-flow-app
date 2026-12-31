//! Sellos y premios (spec 17): las reglas viven en la base.

use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use uuid::Uuid;

async fn valor<T>(pool: &PgPool, sentencia: String) -> T
where
    T: Send + Unpin + for<'r> sqlx::Decode<'r, sqlx::Postgres> + sqlx::Type<sqlx::Postgres>,
{
    sqlx::query_scalar(AssertSqlSafe(sentencia))
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn hacer(pool: &PgPool, sentencia: String) {
    sqlx::raw_sql(AssertSqlSafe(sentencia))
        .execute(pool)
        .await
        .unwrap();
}

struct Local {
    pool: PgPool,
    barberia: Uuid,
    barbero: Uuid,
    cliente: Uuid,
    corte: Uuid,
    cejas: Uuid,
}

/// Una sola conexión: el contexto de la sesión se fija una vez y se queda.
async fn local(opciones: PgConnectOptions, cortes: u8, reinicio: &str) -> Local {
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect_with(opciones)
        .await
        .unwrap();
    let barberia: Uuid = valor(
        &pool,
        "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
         VALUES ('el-corte', 'El Corte', 'America/Bogota', 'COP', current_date) RETURNING id"
            .into(),
    )
    .await;
    let barbero: Uuid = valor(
        &pool,
        format!(
            "WITH s AS (INSERT INTO sede (barberia_id, nombre) VALUES ('{barberia}', 'S') RETURNING id)
             INSERT INTO barbero (barberia_id, sede_id, nombre, color, identificador)
             SELECT '{barberia}', s.id, 'Julián', 0, 'julian' FROM s RETURNING id"
        ),
    )
    .await;
    let cliente: Uuid = valor(
        &pool,
        format!(
            "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
             VALUES ('{barberia}', 'Mateo', 'Gómez', '+573000000001') RETURNING id"
        ),
    )
    .await;
    let mut ids = Vec::new();
    for (nombre, precio) in [("Corte", 20000), ("Cejas", 5000)] {
        ids.push(
            valor::<Uuid>(
                &pool,
                format!(
                    "INSERT INTO servicio (barberia_id, nombre, duracion_min, precio)
                     VALUES ('{barberia}', '{nombre}', 30, {precio}) RETURNING id"
                ),
            )
            .await,
        );
    }
    hacer(
        &pool,
        format!(
            "INSERT INTO programa_fidelidad
               (barberia_id, activo, cortes, descuento, reinicio_meses, activado_en)
             VALUES ('{barberia}', true, {cortes}, 50, {reinicio}, '2026-01-01');
             INSERT INTO fidelidad_servicio VALUES ('{barberia}', '{}');
             SELECT set_config('app.barberia_id', '{barberia}', false);
             SELECT set_config('app.dueno', 'si', false);",
            ids[0]
        ),
    )
    .await;
    Local {
        pool,
        barberia,
        barbero,
        cliente,
        corte: ids[0],
        cejas: ids[1],
    }
}

impl Local {
    /// Una cita reservada ese día con esos servicios; `hora` evita cruces.
    async fn cita(&self, dia: &str, hora: u8, servicios: &[Uuid]) -> Uuid {
        let (b, barbero, cliente) = (self.barberia, self.barbero, self.cliente);
        let primero = servicios[0];
        let id: Uuid = valor(
            &self.pool,
            format!(
                "INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo,
                                   estado, precio, duracion_min, nombre, apellido, clave,
                                   autorizada_en, autorizacion_version)
                 VALUES ('{b}', '{barbero}', '{primero}', '{cliente}',
                   tstzrange('{dia} {hora}:00-05', '{dia} {hora}:30-05'), 'reservada', 0, 30,
                   'Mateo', 'Gómez', gen_random_uuid(), now(), '1') RETURNING id"
            ),
        )
        .await;
        for (orden, servicio) in servicios.iter().enumerate() {
            hacer(
                &self.pool,
                format!(
                    "INSERT INTO cita_servicio
                       (barberia_id, cita_id, servicio_id, orden, precio, duracion_min)
                     SELECT '{b}', '{id}', id, {orden}, precio, duracion_min
                     FROM servicio WHERE id = '{servicio}';
                     UPDATE cita SET precio = (SELECT sum(precio) FROM cita_servicio
                                               WHERE cita_id = '{id}') WHERE id = '{id}';"
                ),
            )
            .await;
        }
        id
    }

    async fn estado(&self, cita: Uuid, estado: &str) {
        hacer(
            &self.pool,
            format!("UPDATE cita SET estado = '{estado}' WHERE id = '{cita}'"),
        )
        .await;
    }

    async fn atendida(&self, dia: &str, hora: u8) -> Uuid {
        let cita = self.cita(dia, hora, &[self.corte]).await;
        self.estado(cita, "completada").await;
        cita
    }

    /// (sellos sueltos, premios sin usar)
    async fn cuenta(&self) -> (i64, i64) {
        let cliente = self.cliente;
        (
            valor(
                &self.pool,
                format!("SELECT count(*) FROM sello WHERE cliente_id = '{cliente}' AND premio_id IS NULL"),
            )
            .await,
            valor(
                &self.pool,
                format!("SELECT count(*) FROM premio WHERE cliente_id = '{cliente}' AND cita_id IS NULL"),
            )
            .await,
        )
    }

    async fn premio(&self, funcion: &str, cita: Uuid) -> String {
        valor(&self.pool, format!("SELECT {funcion}('{cita}')")).await
    }

    async fn precio(&self, cita: Uuid) -> i64 {
        valor(
            &self.pool,
            format!("SELECT precio FROM cita WHERE id = '{cita}'"),
        )
        .await
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn sella_una_vez_al_dia_y_completa_el_premio(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let l = local(opciones, 2, "NULL").await;
    l.atendida("2026-02-01", 9).await;
    l.atendida("2026-02-01", 11).await;
    assert_eq!(l.cuenta().await, (1, 0), "el mismo día cuenta una");
    let cejas = l.cita("2026-02-02", 9, &[l.cejas]).await;
    l.estado(cejas, "completada").await;
    l.atendida("2025-12-30", 9).await;
    assert_eq!(
        l.cuenta().await,
        (1, 0),
        "ni sin participante ni antes de activar"
    );
    l.atendida("2026-02-03", 9).await;
    assert_eq!(l.cuenta().await, (0, 1));
    l.atendida("2026-02-04", 9).await;
    assert_eq!(l.cuenta().await, (1, 1), "sigue sumando para el próximo");
}

#[sqlx::test(migrations = "../../migrations")]
async fn desmarcar_borra_el_sello_y_retira_el_premio_sin_usar(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let l = local(opciones, 2, "NULL").await;
    l.atendida("2026-02-01", 9).await;
    let segunda = l.atendida("2026-02-02", 9).await;
    l.estado(segunda, "no_asistio").await;
    assert_eq!(l.cuenta().await, (1, 0));
}

#[sqlx::test(migrations = "../../migrations")]
async fn aplicar_descuenta_un_servicio_y_los_reversos_lo_devuelven(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let l = local(opciones, 2, "NULL").await;
    l.atendida("2026-02-01", 9).await;
    let segunda = l.atendida("2026-02-02", 9).await;
    assert_eq!(
        l.premio("aplicar_premio", segunda).await,
        "sin_premio",
        "se usa en otra cita"
    );

    let tercera = l.cita("2026-02-03", 9, &[l.cejas, l.corte]).await;
    assert_eq!(l.premio("aplicar_premio", tercera).await, "hecho");
    assert_eq!(
        l.premio("aplicar_premio", tercera).await,
        "hecho",
        "repetir no cambia nada"
    );
    assert_eq!(
        l.precio(tercera).await,
        15000,
        "50 % del corte; las cejas se cobran"
    );
    l.estado(tercera, "completada").await;
    assert_eq!(l.cuenta().await, (0, 0), "la cita premiada no suma");

    assert_eq!(l.premio("quitar_premio", tercera).await, "hecho");
    assert_eq!(l.precio(tercera).await, 25000);
    assert_eq!(l.cuenta().await, (1, 1), "vuelve el premio y la cita suma");

    assert_eq!(l.premio("aplicar_premio", tercera).await, "hecho");
    l.estado(tercera, "cancelada").await;
    assert_eq!((l.precio(tercera).await, l.cuenta().await), (25000, (0, 1)));
}

#[sqlx::test(migrations = "../../migrations")]
async fn cambiar_los_servicios_conserva_o_libera_el_premio(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let l = local(opciones, 2, "NULL").await;
    l.atendida("2026-02-01", 9).await;
    l.atendida("2026-02-02", 9).await;
    let cita = l.cita("2026-02-03", 9, &[l.corte]).await;
    assert_eq!(l.premio("aplicar_premio", cita).await, "hecho");

    // Como al guardar un cambio en la agenda: precio de catálogo y filas nuevas.
    let (b, corte, cejas) = (l.barberia, l.corte, l.cejas);
    let rehacer = |ids: &str, total: i64| {
        format!(
            "BEGIN;
             UPDATE cita SET precio = {total} WHERE id = '{cita}';
             DELETE FROM cita_servicio WHERE cita_id = '{cita}';
             INSERT INTO cita_servicio
               (barberia_id, cita_id, servicio_id, orden, precio, duracion_min)
             SELECT '{b}', '{cita}', id, (row_number() OVER ()) - 1, precio, duracion_min
             FROM servicio WHERE id IN ({ids});
             COMMIT;"
        )
    };
    hacer(&l.pool, rehacer(&format!("'{corte}', '{cejas}'"), 25000)).await;
    assert_eq!((l.precio(cita).await, l.cuenta().await), (15000, (0, 0)));
    hacer(&l.pool, rehacer(&format!("'{cejas}'"), 5000)).await;
    assert_eq!((l.precio(cita).await, l.cuenta().await), (5000, (0, 1)));
}

#[sqlx::test(migrations = "../../migrations")]
async fn pasado_el_plazo_la_tarjeta_se_reinicia(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let l = local(opciones, 3, "2").await;
    l.atendida("2026-02-01", 9).await;
    l.atendida("2026-02-10", 9).await;
    assert_eq!(l.cuenta().await, (2, 0));
    l.atendida("2026-06-01", 9).await;
    assert_eq!(l.cuenta().await, (1, 0));
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_cliente_ve_su_avance_solo_en_una_cita_atendida(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let l = local(opciones.clone(), 2, "NULL").await;
    let primera = l.atendida("2026-02-01", 9).await;
    let por_venir = l.cita("2026-02-05", 9, &[l.corte]).await;
    let publico = PgPoolOptions::new()
        .max_connections(1)
        .connect_with(
            opciones
                .username("parce_publico")
                .password("parce_publico_local"),
        )
        .await
        .unwrap();
    let ver = |cita: Uuid| {
        format!(
            "SELECT set_config('app.barberia_id', '{}', false), set_config('app.cita', '{cita}', false)",
            l.barberia
        )
    };
    let filas = "SELECT count(*) FROM fidelidad_publica()".to_owned();
    hacer(&publico, ver(por_venir)).await;
    assert_eq!(valor::<i64>(&publico, filas.clone()).await, 0);
    hacer(&publico, ver(primera)).await;
    assert_eq!(
        valor::<i32>(&publico, "SELECT sellos FROM fidelidad_publica()".into()).await,
        1
    );
    assert_eq!(
        valor::<i64>(&publico, "SELECT count(*) FROM programa_fidelidad".into()).await,
        1
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_premio_se_avisa_una_vez_a_quien_lo_pidio(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let l = local(opciones, 2, "NULL").await;
    let primera = l.atendida("2026-02-01", 9).await;
    let b = l.barberia;
    hacer(
        &l.pool,
        format!(
            "INSERT INTO suscripcion_aviso (barberia_id, cita_id, token, premios)
             VALUES ('{b}', '{primera}', 'con-premios', true),
                    ('{b}', '{primera}', 'sin-premios', false)"
        ),
    )
    .await;
    let segunda = l.atendida("2026-02-02", 9).await;
    let premio: Uuid = valor(
        &l.pool,
        format!("SELECT premio_de_cita_por_avisar('{segunda}')"),
    )
    .await;
    let destinos = format!("SELECT count(*) FROM avisos_de_premio('{premio}')");
    assert_eq!(valor::<i64>(&l.pool, destinos.clone()).await, 1);
    let ganado: i16 = valor(
        &l.pool,
        format!("SELECT ganado FROM fidelidad_de_cita('{segunda}')"),
    )
    .await;
    assert_eq!(ganado, 50);
    hacer(&l.pool, format!("SELECT premio_avisado('{premio}')")).await;
    assert_eq!(valor::<i64>(&l.pool, destinos).await, 0);
}
