//! Caja (spec 22): las comisiones las calcula la base.

use application::{
    AjustesCaja, FiltroMovimientos, Miembro, NuevaSalida, NuevoPago, OrdenCambio, Porcentaje,
    RepositorioAgenda, RepositorioCaja, Resultado, ResultadoCaja, TipoMovimiento, TipoSalida,
};
use domain::{BaseComision, EstadoCita, Fecha, Medio, Rol};
use infrastructure::postgres::RepositorioPostgres;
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
    corte: Uuid,
    cejas: Uuid,
}

/// Una sola conexión: el contexto de la sesión se fija una vez y se queda.
async fn local(opciones: PgConnectOptions, activa: bool) -> Local {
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
    let mut ids = Vec::new();
    for (nombre, precio) in [("Corte", 20000), ("Cejas", 5555)] {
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
            "INSERT INTO caja (barberia_id, activa) VALUES ('{barberia}', {activa});
             INSERT INTO caja_porcentaje VALUES ('{barberia}', '{barbero}', NULL, 50);
             INSERT INTO caja_porcentaje VALUES ('{barberia}', '{barbero}', '{}', 30);
             SELECT set_config('app.barberia_id', '{barberia}', false);
             SELECT set_config('app.dueno', 'si', false);",
            ids[1]
        ),
    )
    .await;
    Local {
        pool,
        barberia,
        barbero,
        corte: ids[0],
        cejas: ids[1],
    }
}

impl Local {
    async fn cita(&self, hora: u8, servicios: &[Uuid]) -> Uuid {
        let (b, barbero) = (self.barberia, self.barbero);
        let primero = servicios[0];
        let id: Uuid = valor(
            &self.pool,
            format!(
                "INSERT INTO cita (barberia_id, barbero_id, servicio_id, periodo, estado,
                                   precio, duracion_min, nombre, apellido, clave)
                 VALUES ('{b}', '{barbero}', '{primero}',
                   tstzrange('2026-03-02 {hora}:00-05', '2026-03-02 {hora}:30-05'),
                   'reservada', 0, 30, 'Mateo', 'Gómez', gen_random_uuid()) RETURNING id"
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

    async fn comision(&self, cita: Uuid) -> i64 {
        valor(
            &self.pool,
            format!(
                "SELECT coalesce(sum(comision), 0)::int8 FROM cita_servicio WHERE cita_id = '{cita}'"
            ),
        )
        .await
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn calcula_por_servicio_y_borra_al_desmarcar(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let l = local(opciones, true).await;
    let cita = l.cita(9, &[l.corte, l.cejas]).await;
    assert_eq!(l.comision(cita).await, 0);
    l.estado(cita, "completada").await;
    // 50 % de 20000 y 30 % de 5555 (1666,5 hacia abajo).
    assert_eq!(l.comision(cita).await, 11666);
    hacer(
        &l.pool,
        format!("UPDATE cita SET medio_pago = 'nequi' WHERE id = '{cita}'"),
    )
    .await;
    l.estado(cita, "confirmada").await;
    assert_eq!(l.comision(cita).await, 0);
    let limpio: bool = valor(
        &l.pool,
        format!("SELECT medio_pago IS NULL AND NOT en_caja FROM cita WHERE id = '{cita}'"),
    )
    .await;
    assert!(limpio);
}

#[sqlx::test(migrations = "../../migrations")]
async fn apagada_no_cuenta_aunque_se_encienda_despues(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let l = local(opciones, false).await;
    let cita = l.cita(9, &[l.corte]).await;
    l.estado(cita, "completada").await;
    hacer(&l.pool, "UPDATE caja SET activa = true".into()).await;
    hacer(&l.pool, "SELECT recalcular_comisiones()".into()).await;
    assert_eq!(l.comision(cita).await, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn la_base_puede_ser_lo_cobrado_y_se_recalcula_a_pedido(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let l = local(opciones, true).await;
    let cita = l.cita(9, &[l.corte]).await;
    hacer(
        &l.pool,
        format!("UPDATE cita_servicio SET descuento = 20000 WHERE cita_id = '{cita}'"),
    )
    .await;
    l.estado(cita, "completada").await;
    assert_eq!(
        l.comision(cita).await,
        10000,
        "gratis, sobre el precio completo"
    );
    hacer(&l.pool, "UPDATE caja SET base = 'cobrado'".into()).await;
    assert_eq!(
        l.comision(cita).await,
        10000,
        "cambiar la base no toca lo hecho"
    );
    hacer(&l.pool, "SELECT recalcular_comisiones()".into()).await;
    assert_eq!(l.comision(cita).await, 0);
}

/// La conexión con el rol de la API, para que valgan sus permisos.
async fn como_api(opciones: PgConnectOptions) -> PgPool {
    PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_barbero_solo_ve_sus_porcentajes(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let l = local(opciones.clone(), true).await;
    let api = como_api(opciones).await;
    let mut tx = api.begin().await.unwrap();
    sqlx::query(
        "SELECT set_config('app.barberia_id', $1, true), set_config('app.usuario_id', $2, true)",
    )
    .bind(l.barberia.to_string())
    .bind(Uuid::new_v4().to_string())
    .execute(&mut *tx)
    .await
    .unwrap();
    let vistos: i64 = sqlx::query_scalar("SELECT count(*) FROM caja_porcentaje")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(vistos, 0);
    let activa: bool = sqlx::query_scalar("SELECT activa FROM caja")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert!(activa, "todo el equipo sabe si está encendida");
}

#[sqlx::test(migrations = "../../migrations")]
async fn guarda_los_ajustes_y_lista_los_cobros_del_dia(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let l = local(opciones.clone(), false).await;
    let usuario: Uuid = valor(
        &l.pool,
        "INSERT INTO usuario (correo) VALUES ('ana@b.co') RETURNING id".into(),
    )
    .await;
    hacer(
        &l.pool,
        format!(
            "INSERT INTO membresia (barberia_id, correo, usuario_id, rol)
             VALUES ('{}', 'ana@b.co', '{usuario}', 'dueno')",
            l.barberia
        ),
    )
    .await;
    let repo = RepositorioPostgres::new(como_api(opciones).await);
    let dia = Fecha::desde_iso("2026-03-02").unwrap();
    let m = Miembro {
        usuario_id: usuario,
        barberia_id: l.barberia,
        rol: Rol::Dueno,
        hoy: dia,
        minuto: 0,
    };
    let mut ajustes = AjustesCaja {
        activa: true,
        base: BaseComision::Cobrado,
        porcentajes: vec![Porcentaje {
            barbero: l.barbero,
            servicio: None,
            porcentaje: 40,
        }],
    };
    assert!(repo.guardar_caja(&m, &ajustes, false).await.unwrap());
    let leidos = repo.ajustes_de_caja(&m).await.unwrap();
    assert_eq!((leidos.activa, leidos.porcentajes.len()), (true, 1));

    let cita = l.cita(9, &[l.corte]).await;
    l.estado(cita, "completada").await;
    let cobros = repo.cobros(&m, dia).await.unwrap();
    assert_eq!(cobros.len(), 1);
    assert_eq!((cobros[0].precio, cobros[0].comision), (20000, 8000));

    ajustes.porcentajes[0].servicio = Some(Uuid::new_v4());
    assert!(!repo.guardar_caja(&m, &ajustes, false).await.unwrap());
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_medio_se_anota_solo_en_lo_atendido_en_caja(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let l = local(opciones.clone(), true).await;
    let usuario: Uuid = valor(
        &l.pool,
        "INSERT INTO usuario (correo) VALUES ('ana@b.co') RETURNING id".into(),
    )
    .await;
    let repo = RepositorioPostgres::new(como_api(opciones).await);
    let m = Miembro {
        usuario_id: usuario,
        barberia_id: l.barberia,
        rol: Rol::Dueno,
        hoy: Fecha::desde_iso("2026-03-02").unwrap(),
        minuto: 0,
    };
    hacer(
        &l.pool,
        format!(
            "INSERT INTO membresia (barberia_id, correo, usuario_id, rol)
             VALUES ('{}', 'ana@b.co', '{usuario}', 'dueno')",
            l.barberia
        ),
    )
    .await;
    assert!(repo.caja_activa(&m).await.unwrap());
    let cita = l.cita(9, &[l.corte]).await;
    let antes = repo.anotar_pago(&m, cita, Medio::Nequi).await.unwrap();
    assert_eq!(antes, Resultado::CambioAntes);
    l.estado(cita, "completada").await;
    let hecho = repo.anotar_pago(&m, cita, Medio::Nequi).await.unwrap();
    assert_eq!(hecho, Resultado::Hecho);
    let leida = repo.cita(&m, cita).await.unwrap().unwrap();
    assert!(leida.en_caja);
    assert_eq!(leida.medio_pago, Some(Medio::Nequi));
}

impl Local {
    async fn vale(&self, valor: i64) {
        hacer(
            &self.pool,
            format!(
                "INSERT INTO caja_salida (barberia_id, tipo, barbero_id, valor, medio, clave)
                 VALUES ('{}', 'vale', '{}', {valor}, 'efectivo', gen_random_uuid())",
                self.barberia, self.barbero
            ),
        )
        .await;
    }

    async fn pagar(&self, comision: i64, vales: i64, clave: Uuid) -> String {
        valor(
            &self.pool,
            format!(
                "SELECT pagar_barbero('{}', {comision}, {vales}, 'efectivo', '{clave}')",
                self.barbero
            ),
        )
        .await
    }

    async fn anular(&self, clave: Uuid) -> String {
        let pago: Uuid = valor(
            &self.pool,
            format!("SELECT id FROM caja_pago WHERE clave = '{clave}'"),
        )
        .await;
        valor(&self.pool, format!("SELECT anular_pago('{pago}')")).await
    }

    /// El código SQL con el que falla la sentencia.
    async fn rechazo(&self, sentencia: String) -> Option<String> {
        sqlx::raw_sql(AssertSqlSafe(sentencia))
            .execute(&self.pool)
            .await
            .err()
            .and_then(|e| {
                e.as_database_error()
                    .and_then(|d| d.code())
                    .map(|c| c.into_owned())
            })
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn un_pago_junta_lo_pendiente_y_lo_deja_quieto(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let l = local(opciones, true).await;
    let cita = l.cita(9, &[l.corte]).await;
    l.estado(cita, "completada").await;
    l.vale(3000).await;
    let clave = Uuid::new_v4();
    assert_eq!(l.pagar(10000, 3000, clave).await, "hecho");
    assert_eq!(l.pagar(10000, 3000, clave).await, "repetido");
    let pagado: i64 = valor(&l.pool, "SELECT sum(valor)::int8 FROM caja_pago".into()).await;
    assert_eq!(pagado, 7000);

    let pagada = Some("PF001".to_owned());
    for sentencia in [
        format!("UPDATE cita SET estado = 'confirmada' WHERE id = '{cita}'"),
        format!("UPDATE cita SET precio = 1 WHERE id = '{cita}'"),
        format!("UPDATE cita_servicio SET descuento = 100 WHERE cita_id = '{cita}'"),
        format!("DELETE FROM cita_servicio WHERE cita_id = '{cita}'"),
    ] {
        assert_eq!(l.rechazo(sentencia.clone()).await, pagada, "{sentencia}");
    }
    hacer(
        &l.pool,
        format!("UPDATE cita SET medio_pago = 'nequi' WHERE id = '{cita}'"),
    )
    .await;
    hacer(
        &l.pool,
        "UPDATE caja_porcentaje SET porcentaje = 80; SELECT recalcular_comisiones()".into(),
    )
    .await;
    assert_eq!(l.comision(cita).await, 10000);
}

#[sqlx::test(migrations = "../../migrations")]
async fn no_paga_si_el_saldo_cambio_o_los_vales_superan(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let l = local(opciones, true).await;
    let cita = l.cita(9, &[l.corte]).await;
    l.estado(cita, "completada").await;
    l.vale(3000).await;
    assert_eq!(l.pagar(10000, 0, Uuid::new_v4()).await, "cambio");
    l.vale(8000).await;
    assert_eq!(l.pagar(10000, 11000, Uuid::new_v4()).await, "cambio");
    let hechos: i64 = valor(&l.pool, "SELECT count(*) FROM caja_pago".into()).await;
    assert_eq!(hechos, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn solo_se_anula_el_ultimo_pago(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let l = local(opciones, true).await;
    let (primero, segundo) = (Uuid::new_v4(), Uuid::new_v4());
    let uno = l.cita(9, &[l.corte]).await;
    l.estado(uno, "completada").await;
    assert_eq!(l.pagar(10000, 0, primero).await, "hecho");
    let dos = l.cita(10, &[l.corte]).await;
    l.estado(dos, "completada").await;
    assert_eq!(l.pagar(10000, 0, segundo).await, "hecho");

    assert_eq!(l.anular(primero).await, "cambio");
    assert_eq!(l.anular(segundo).await, "hecho");
    assert_eq!(l.anular(primero).await, "hecho");
    l.estado(uno, "confirmada").await;
    assert_eq!(l.pagar(10000, 0, Uuid::new_v4()).await, "hecho");
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_barbero_solo_lee_sus_vales_y_pagos(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let l = local(opciones.clone(), true).await;
    let cita = l.cita(9, &[l.corte]).await;
    l.estado(cita, "completada").await;
    l.vale(3000).await;
    assert_eq!(l.pagar(10000, 3000, Uuid::new_v4()).await, "hecho");
    hacer(
        &l.pool,
        format!(
            "INSERT INTO caja_salida (barberia_id, tipo, valor, medio, clave)
             VALUES ('{}', 'gasto', 500, 'efectivo', gen_random_uuid())",
            l.barberia
        ),
    )
    .await;
    let usuario: Uuid = valor(
        &l.pool,
        "INSERT INTO usuario (correo) VALUES ('julian@b.co') RETURNING id".into(),
    )
    .await;
    let membresia: Uuid = valor(
        &l.pool,
        format!(
            "INSERT INTO membresia (barberia_id, correo, usuario_id, rol)
             VALUES ('{}', 'julian@b.co', '{usuario}', 'barbero') RETURNING id",
            l.barberia
        ),
    )
    .await;
    hacer(
        &l.pool,
        format!(
            "UPDATE barbero SET membresia_id = '{membresia}' WHERE id = '{}'",
            l.barbero
        ),
    )
    .await;

    let repo = RepositorioPostgres::new(como_api(opciones.clone()).await);
    let barbero = Miembro {
        usuario_id: usuario,
        barberia_id: l.barberia,
        rol: Rol::Barbero,
        hoy: Fecha::desde_iso("2026-03-02").unwrap(),
        minuto: 0,
    };
    assert_eq!(repo.mi_ficha(&barbero).await.unwrap(), Some(l.barbero));
    let mio = &repo.pendientes(&barbero, Some(l.barbero)).await.unwrap()[0];
    assert_eq!((mio.comision, mio.vales), (0, 0), "ya se le pagó");
    let pagos = repo
        .movimientos(&barbero, FiltroMovimientos::UltimosPagos(l.barbero))
        .await
        .unwrap();
    assert_eq!((pagos.len(), pagos[0].valor), (1, 7000));

    let api = como_api(opciones).await;
    let mut tx = api.begin().await.unwrap();
    sqlx::query(
        "SELECT set_config('app.barberia_id', $1, true), set_config('app.usuario_id', $2, true)",
    )
    .bind(l.barberia.to_string())
    .bind(usuario.to_string())
    .execute(&mut *tx)
    .await
    .unwrap();
    let vistos: (i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM caja_salida), (SELECT count(*) FROM caja_pago)",
    )
    .fetch_one(&mut *tx)
    .await
    .unwrap();
    assert_eq!(vistos, (1, 1), "su vale y su pago, no el gasto");
    let pagar: String =
        sqlx::query_scalar("SELECT pagar_barbero($1, 1, 0, 'efectivo', gen_random_uuid())")
            .bind(l.barbero)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
    assert_eq!(pagar, "no_existe");
    let gasto = sqlx::query(
        "INSERT INTO caja_salida (barberia_id, tipo, valor, medio, clave)
         VALUES (ctx_barberia(), 'gasto', 1, 'efectivo', gen_random_uuid())",
    )
    .execute(&mut *tx)
    .await;
    assert!(gasto.is_err());
}

#[sqlx::test(migrations = "../../migrations")]
async fn desmarcar_una_cita_pagada_responde_pagada(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let l = local(opciones.clone(), true).await;
    let cita = l.cita(9, &[l.corte]).await;
    l.estado(cita, "completada").await;
    assert_eq!(l.pagar(10000, 0, Uuid::new_v4()).await, "hecho");
    let repo = RepositorioPostgres::new(como_api(opciones).await);
    let m = Miembro {
        usuario_id: Uuid::new_v4(),
        barberia_id: l.barberia,
        rol: Rol::Dueno,
        hoy: Fecha::desde_iso("2026-03-02").unwrap(),
        minuto: 600,
    };
    let orden = OrdenCambio {
        cita,
        visto: EstadoCita::Completada,
        hacia: EstadoCita::Confirmada,
        clave: Uuid::new_v4(),
        hace_min: 0,
        ocupa: None,
    };
    let resultado = repo.cambiar_estado(&m, &orden).await.unwrap();
    assert_eq!(resultado, Resultado::Pagada);
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_repositorio_anota_paga_y_anula(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let l = local(opciones.clone(), true).await;
    let usuario: Uuid = valor(
        &l.pool,
        "INSERT INTO usuario (correo) VALUES ('ana@b.co') RETURNING id".into(),
    )
    .await;
    hacer(
        &l.pool,
        format!(
            "INSERT INTO membresia (barberia_id, correo, usuario_id, rol)
             VALUES ('{}', 'ana@b.co', '{usuario}', 'dueno')",
            l.barberia
        ),
    )
    .await;
    let hoy: String = valor(
        &l.pool,
        "SELECT (now() AT TIME ZONE 'America/Bogota')::date::text".into(),
    )
    .await;
    let hoy = Fecha::desde_iso(&hoy).unwrap();
    let repo = RepositorioPostgres::new(como_api(opciones).await);
    let m = Miembro {
        usuario_id: usuario,
        barberia_id: l.barberia,
        rol: Rol::Dueno,
        hoy,
        minuto: 0,
    };
    let cita = l.cita(9, &[l.corte]).await;
    l.estado(cita, "completada").await;

    let mut vale = NuevaSalida {
        clave: Uuid::new_v4(),
        tipo: TipoSalida::Vale,
        barbero: Some(l.barbero),
        valor: 3000,
        medio: Medio::Efectivo,
        nota: Some("Adelanto".into()),
    };
    assert!(repo.anotar_salida(&m, &vale).await.unwrap());
    assert!(repo.anotar_salida(&m, &vale).await.unwrap(), "reenvío");
    let pendiente = &repo.pendientes(&m, None).await.unwrap()[0];
    assert_eq!((pendiente.comision, pendiente.vales), (10000, 3000));

    let pago = NuevoPago {
        clave: Uuid::new_v4(),
        barbero: l.barbero,
        comision: 10000,
        vales: 3000,
        medio: Medio::Nequi,
    };
    assert_eq!(repo.pagar(&m, &pago).await.unwrap(), ResultadoCaja::Hecho);
    assert_eq!(repo.pagar(&m, &pago).await.unwrap(), ResultadoCaja::Hecho);

    let del_dia = repo
        .movimientos(&m, FiltroMovimientos::Dia(hoy))
        .await
        .unwrap();
    assert_eq!(del_dia.len(), 2);
    let el_pago = del_dia
        .iter()
        .find(|x| x.tipo == TipoMovimiento::Pago)
        .unwrap();
    assert_eq!((el_pago.valor, el_pago.borrable), (7000, true));
    let el_vale = del_dia
        .iter()
        .find(|x| x.tipo == TipoMovimiento::Vale)
        .unwrap();
    assert!(!el_vale.borrable);
    assert_eq!(
        repo.borrar_salida(&m, el_vale.id).await.unwrap(),
        ResultadoCaja::Cambio
    );
    assert_eq!(
        repo.anular_pago(&m, el_pago.id).await.unwrap(),
        ResultadoCaja::Hecho
    );
    assert_eq!(
        repo.borrar_salida(&m, el_vale.id).await.unwrap(),
        ResultadoCaja::Hecho
    );

    vale.clave = Uuid::new_v4();
    vale.barbero = Some(Uuid::new_v4());
    assert!(!repo.anotar_salida(&m, &vale).await.unwrap());
}
