//! Adaptador de la agenda contra PostgreSQL real, con el rol de la API.

use application::*;
use domain::{EstadoCita, Fecha, PermisosBarbero, Rol};
use infrastructure::postgres::RepositorioPostgres;
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use uuid::Uuid;

/// Lunes.
const DIA: &str = "2026-12-28";

struct Base {
    dueno: PgPool,
    repo: RepositorioPostgres,
    ana: Miembro,
    santi: Miembro,
    ficha: Uuid,
    otra_ficha: Uuid,
    cita: Uuid,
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
    /// Santiago (con cuenta) y Mateo, de 9 a 19 los lunes, con una cita cada uno.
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
        let mut usuarios = Vec::new();
        let mut cuentas = Vec::new();
        for (nombre, rol) in [("ana", "dueno"), ("santi", "barbero")] {
            let usuario = id(
                &dueno,
                format!("INSERT INTO usuario (correo) VALUES ('{nombre}@b.co') RETURNING id"),
            )
            .await;
            cuentas.push(
                id(
                    &dueno,
                    format!(
                        "INSERT INTO membresia (barberia_id, correo, usuario_id, rol)
                         VALUES ('{barberia}', '{nombre}@b.co', '{usuario}', '{rol}') RETURNING id"
                    ),
                )
                .await,
            );
            usuarios.push(usuario);
        }
        let mut fichas = Vec::new();
        let mut citas = Vec::new();
        for (i, (nombre, cuenta, hora)) in [
            ("Santiago", format!("'{}'", cuentas[1]), 10),
            ("Mateo", "NULL".to_owned(), 11),
        ]
        .into_iter()
        .enumerate()
        {
            let ficha = id(
                &dueno,
                format!(
                    "INSERT INTO barbero (barberia_id, sede_id, membresia_id, nombre, color)
                     VALUES ('{barberia}', '{sede}', {cuenta}, '{nombre}', {i}) RETURNING id"
                ),
            )
            .await;
            ejecutar(
                &dueno,
                format!(
                    "INSERT INTO jornada (barberia_id, barbero_id, dia, entrada, salida)
                     VALUES ('{barberia}', '{ficha}', 0, 540, 1140)"
                ),
            )
            .await;
            let cliente = id(
                &dueno,
                format!(
                    "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
                     VALUES ('{barberia}', 'Camila', 'Rojas', '+57300000000{i}') RETURNING id"
                ),
            )
            .await;
            citas.push(
                id(
                    &dueno,
                    format!(
                        "INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id,
                             periodo, estado, precio, duracion_min, nombre, apellido, nota,
                             clave, autorizacion_version)
                         VALUES ('{barberia}', '{ficha}', '{servicio}', '{cliente}',
                             tstzrange('{DIA} {hora}:00-05', '{DIA} {hora}:30-05'), 'reservada',
                             20000, 30, 'Camila', 'Rojas', 'Sin máquina', gen_random_uuid(), 'v')
                         RETURNING id"
                    ),
                )
                .await,
            );
            fichas.push(ficha);
        }
        let ana = Miembro {
            usuario_id: usuarios[0],
            barberia_id: barberia,
            rol: Rol::Dueno,
            hoy: Fecha::desde_iso(DIA).unwrap(),
            minuto: 0,
        };
        let api = PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
            .await
            .unwrap();
        Self {
            dueno,
            repo: RepositorioPostgres::new(api),
            santi: Miembro {
                usuario_id: usuarios[1],
                rol: Rol::Barbero,
                ..ana
            },
            ana,
            ficha: fichas[0],
            otra_ficha: fichas[1],
            cita: citas[0],
            ajena: citas[1],
        }
    }

    async fn contar(&self, consulta: &str) -> i64 {
        sqlx::query_scalar(AssertSqlSafe(format!("SELECT count(*) FROM {consulta}")))
            .fetch_one(&self.dueno)
            .await
            .unwrap()
    }
}

fn orden(cita: Uuid, visto: EstadoCita, hacia: EstadoCita) -> OrdenCambio {
    OrdenCambio {
        cita,
        visto,
        hacia,
        clave: Uuid::new_v4(),
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_dia_trae_citas_y_turnos_en_la_hora_local(_: PgPoolOptions, opciones: PgConnectOptions) {
    let base = Base::nueva(opciones).await;
    ejecutar(
        &base.dueno,
        format!(
            "INSERT INTO permiso (barberia_id, barbero_id, desde, hasta, hora_desde, hora_hasta,
                 motivo, estado, solicitado_por)
             VALUES ('{}', '{}', '{DIA}', '{DIA}', 720, 780, 'x', 'aprobado', '{}')",
            base.ana.barberia_id, base.ficha, base.ana.usuario_id
        ),
    )
    .await;
    let dia = base.ana.hoy;

    let citas = base.repo.citas(&base.ana, dia).await.unwrap();
    assert_eq!(
        citas.iter().map(|c| (c.id, c.minuto)).collect::<Vec<_>>(),
        [(base.cita, 600), (base.ajena, 660)]
    );
    let primera = &citas[0];
    assert_eq!((primera.fecha, primera.duracion_min), (dia, 30));
    assert_eq!(primera.servicio, "Corte");
    assert_eq!(primera.nota, "Sin máquina");
    assert_eq!(primera.celular.as_deref(), Some("+573000000000"));
    assert!(
        base.repo
            .citas(&base.ana, dia.mas_dias(1))
            .await
            .unwrap()
            .is_empty()
    );

    let columnas = base.repo.columnas(&base.ana, dia).await.unwrap();
    assert_eq!(columnas.len(), 2);
    assert_eq!(columnas[0].nombre, "Santiago");
    assert_eq!(columnas[0].turnos, [(540, 720), (780, 1140)]);
    assert_eq!(columnas[1].turnos, [(540, 1140)]);
    // El barbero solo alcanza sus citas, aunque el caso de uso no filtrara.
    let suyas = base.repo.citas(&base.santi, dia).await.unwrap();
    assert_eq!(suyas.len(), 1);
    assert!(
        base.repo
            .cita(&base.santi, base.ajena)
            .await
            .unwrap()
            .is_none()
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn un_cambio_se_aplica_una_vez_y_queda_auditado(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = Base::nueva(opciones).await;
    let cancelar = orden(base.cita, EstadoCita::Reservada, EstadoCita::Cancelada);
    let resultado = base
        .repo
        .cambiar_estado(&base.santi, &cancelar)
        .await
        .unwrap();
    assert_eq!(resultado, Resultado::Hecho);
    let cita = base.repo.cita(&base.ana, base.cita).await.unwrap().unwrap();
    assert_eq!(cita.estado, EstadoCita::Cancelada);
    assert_eq!(cita.cancelada_por, Some(Rol::Barbero));

    let otra_vez = base
        .repo
        .cambiar_estado(&base.santi, &cancelar)
        .await
        .unwrap();
    assert_eq!(otra_vez, Resultado::Repetido);
    let vieja = orden(base.cita, EstadoCita::Reservada, EstadoCita::Confirmada);
    assert_eq!(
        base.repo.cambiar_estado(&base.ana, &vieja).await.unwrap(),
        Resultado::CambioAntes
    );
    // La que no se aplicó se puede volver a intentar.
    assert_eq!(base.contar("operacion").await, 1);
    assert_eq!(
        base.contar("auditoria WHERE accion = 'cita_cancelada'")
            .await,
        1
    );
    assert_eq!(
        base.contar("auditoria WHERE detalle::text LIKE '%Camila%'")
            .await,
        0
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn de_dos_cambios_a_la_vez_gana_uno(_: PgPoolOptions, opciones: PgConnectOptions) {
    let base = Base::nueva(opciones).await;
    let confirmar = orden(base.cita, EstadoCita::Reservada, EstadoCita::Confirmada);
    let cancelar = orden(base.cita, EstadoCita::Reservada, EstadoCita::Cancelada);
    let (a, b) = tokio::join!(
        base.repo.cambiar_estado(&base.ana, &confirmar),
        base.repo.cambiar_estado(&base.ana, &cancelar)
    );
    let mut resultados = [a.unwrap(), b.unwrap()];
    resultados.sort_by_key(|r| *r != Resultado::Hecho);
    assert_eq!(resultados, [Resultado::Hecho, Resultado::CambioAntes]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn reactivar_choca_si_otro_tomo_la_hora(_: PgPoolOptions, opciones: PgConnectOptions) {
    let base = Base::nueva(opciones).await;
    ejecutar(
        &base.dueno,
        format!(
            "UPDATE cita SET estado = 'cancelada' WHERE id = '{}'",
            base.cita
        ),
    )
    .await;
    ejecutar(
        &base.dueno,
        format!(
            "UPDATE cita SET barbero_id = '{}', periodo = tstzrange('{DIA} 10:00-05',
                 '{DIA} 10:30-05') WHERE id = '{}'",
            base.ficha, base.ajena
        ),
    )
    .await;
    let reactivar = orden(base.cita, EstadoCita::Cancelada, EstadoCita::Confirmada);
    assert_eq!(
        base.repo
            .cambiar_estado(&base.ana, &reactivar)
            .await
            .unwrap(),
        Resultado::FranjaOcupada
    );
    assert_eq!(base.contar("operacion").await, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn permisos_solicitudes_y_senal(_: PgPoolOptions, opciones: PgConnectOptions) {
    let base = Base::nueva(opciones).await;
    let todo = PermisosBarbero {
        confirmar: true,
        ver_celular: true,
        agendar: true,
    };
    assert_eq!(
        base.repo.yo(&base.santi).await.unwrap(),
        Some((base.ficha, PermisosBarbero::default()))
    );
    assert!(
        base.repo
            .guardar_permisos(&base.ana, base.ficha, todo)
            .await
            .unwrap()
    );
    assert_eq!(
        base.repo.permisos_de(&base.ana, base.ficha).await.unwrap(),
        Some(todo)
    );
    assert_eq!(
        base.repo.yo(&base.santi).await.unwrap(),
        Some((base.ficha, todo))
    );
    // Mateo no tiene cuenta.
    assert!(
        !base
            .repo
            .guardar_permisos(&base.ana, base.otra_ficha, todo)
            .await
            .unwrap()
    );
    assert_eq!(
        base.contar("auditoria WHERE accion = 'permisos_barbero'")
            .await,
        1
    );

    assert_eq!(base.repo.solicitudes(&base.ana).await.unwrap().len(), 2);
    let manana = Miembro {
        hoy: base.ana.hoy.mas_dias(1),
        ..base.ana
    };
    assert!(base.repo.solicitudes(&manana).await.unwrap().is_empty());

    let senal = base.repo.senal(&base.santi).await.unwrap();
    assert_eq!(senal, base.repo.senal(&base.ana).await.unwrap());
}
