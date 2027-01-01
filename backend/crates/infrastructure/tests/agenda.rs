//! Adaptador de la agenda contra PostgreSQL real, con el rol de la API.

use application::*;
use domain::{EstadoCita, EstadoPermiso, Fecha, PermisosBarbero, QuienCancela, Rol};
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
    servicio: Uuid,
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
                    "INSERT INTO barbero_servicio (barberia_id, barbero_id, servicio_id)
                     VALUES ('{barberia}', '{ficha}', '{servicio}')"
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
            servicio,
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
        hace_min: 0,
        ocupa: None,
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
    // Para decir por qué una hora queda por fuera.
    assert_eq!(columnas[0].permisos, [(720, 780)]);
    assert_eq!(columnas[0].descanso, None);
    assert!(columnas[1].permisos.is_empty());
    ejecutar(
        &base.dueno,
        "UPDATE jornada SET descanso_desde = 840, descanso_hasta = 900".into(),
    )
    .await;
    ejecutar(
        &base.dueno,
        format!(
            "INSERT INTO permiso (barberia_id, desde, hasta, motivo, estado, solicitado_por)
             VALUES ('{}', '{DIA}', '{DIA}', 'x', 'aprobado', '{}')",
            base.ana.barberia_id, base.ana.usuario_id
        ),
    )
    .await;
    let cerradas = base.repo.columnas(&base.ana, dia).await.unwrap();
    assert_eq!(cerradas[1].descanso, Some((840, 900)));
    assert_eq!(cerradas[1].permisos, [(0, 1440)]);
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
    assert_eq!(cita.cancelada_por, Some(QuienCancela::Barbero));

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
async fn atendida_libera_el_resto_y_deshacer_lo_recupera(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = Base::nueva(opciones).await;
    ejecutar(&base.dueno, "UPDATE cita SET estado = 'confirmada'".into()).await;
    // La de Santiago va de 10:00 a 10:30 y termina a las 10:15.
    let atendida = OrdenCambio {
        ocupa: Some(15),
        ..orden(base.cita, EstadoCita::Confirmada, EstadoCita::Completada)
    };
    base.repo
        .cambiar_estado(&base.ana, &atendida)
        .await
        .unwrap();
    let cita = base.repo.cita(&base.ana, base.cita).await.unwrap().unwrap();
    assert_eq!((cita.duracion_min, cita.ocupa_min), (30, 15));

    // En el hueco cabe un servicio de 15.
    let mut corta = base.nueva_cita(base.ficha, 615, None);
    corta.duracion_min = 15;
    corta.servicios[0].duracion_min = 15;
    let alta = base.repo.agendar(&base.ana, &corta).await.unwrap();
    assert!(matches!(alta, AltaPanel::Creada(_)));

    let deshacer = orden(base.cita, EstadoCita::Completada, EstadoCita::Confirmada);
    assert_eq!(
        base.repo
            .cambiar_estado(&base.ana, &deshacer)
            .await
            .unwrap(),
        Resultado::FranjaOcupada
    );
    ejecutar(
        &base.dueno,
        format!(
            "UPDATE cita SET estado = 'cancelada' WHERE id = '{}'",
            creada(alta)
        ),
    )
    .await;
    assert_eq!(
        base.repo
            .cambiar_estado(&base.ana, &deshacer)
            .await
            .unwrap(),
        Resultado::Hecho
    );
    let cita = base.repo.cita(&base.ana, base.cita).await.unwrap().unwrap();
    assert_eq!(cita.ocupa_min, 30);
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

impl Base {
    fn nueva_cita(&self, barbero: Uuid, minuto: u16, celular: Option<&str>) -> NuevaCitaPanel {
        NuevaCitaPanel {
            clave: Uuid::new_v4(),
            barbero,
            servicios: vec![LineaServicio {
                servicio: self.servicio,
                duracion_min: 30,
                precio: 20_000,
            }],
            fecha: self.ana.hoy,
            minuto,
            duracion_min: 30,
            precio: 20_000,
            nombre: "Julián".into(),
            apellido: String::new(),
            celular: celular.map(str::to_owned),
            nota: "Trae foto".into(),
        }
    }

    /// Mueve la cita de Santiago, que está a las 10:00.
    fn movida(&self, minuto: u16) -> Movida {
        Movida {
            clave: Uuid::new_v4(),
            cita: self.cita,
            barbero: self.ficha,
            servicios: None,
            fecha: self.ana.hoy,
            minuto,
            duracion_min: 30,
            precio: 20_000,
            visto: Visto {
                estado: EstadoCita::Reservada,
                barbero: self.ficha,
                fecha: self.ana.hoy,
                minuto: 600,
            },
        }
    }
}

fn creada(alta: AltaPanel) -> Uuid {
    match alta {
        AltaPanel::Creada(id) => id,
        AltaPanel::FranjaOcupada => panic!("franja ocupada"),
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn la_oferta_sale_del_catalogo_activo(_: PgPoolOptions, opciones: PgConnectOptions) {
    let base = Base::nueva(opciones).await;
    let pedidos = [base.servicio];
    let oferta = || base.repo.oferta(&base.santi, base.ficha, &pedidos);
    let linea = LineaServicio {
        servicio: base.servicio,
        duracion_min: 30,
        precio: 20_000,
    };
    assert_eq!(oferta().await.unwrap(), Some(vec![linea]));
    // Si le falta uno de los pedidos, no vale ninguno.
    let con_ajeno = [base.servicio, Uuid::new_v4()];
    let dos = base.repo.oferta(&base.santi, base.ficha, &con_ajeno).await;
    assert_eq!(dos.unwrap(), None);
    ejecutar(&base.dueno, "UPDATE servicio SET activo = false".into()).await;
    assert_eq!(oferta().await.unwrap(), None);
}

#[sqlx::test(migrations = "../../migrations")]
async fn un_alta_nace_confirmada_y_queda_auditada(_: PgPoolOptions, opciones: PgConnectOptions) {
    let base = Base::nueva(opciones).await;
    let nueva = base.nueva_cita(base.ficha, 720, None);
    let id = creada(base.repo.agendar(&base.ana, &nueva).await.unwrap());
    let cita = base.repo.cita(&base.ana, id).await.unwrap().unwrap();
    assert_eq!((cita.minuto, cita.estado), (720, EstadoCita::Confirmada));
    assert_eq!(cita.servicio_id, base.servicio);
    assert_eq!((cita.apellido.as_str(), cita.celular), ("", None));
    assert_eq!(base.contar("cliente").await, 2, "sin celular no hay ficha");
    assert_eq!(
        base.contar("cita WHERE autorizada_en IS NULL AND autorizada_por IS NULL")
            .await,
        1
    );
    assert_eq!(
        base.contar("auditoria WHERE accion = 'cita_creada'").await,
        1
    );
    assert_eq!(
        base.contar("auditoria WHERE detalle::text ~ 'Juli|foto'")
            .await,
        0
    );
    let guardada = base.repo.por_clave(&base.ana, nueva.clave).await.unwrap();
    assert_eq!(guardada.unwrap().id, id);
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_barbero_agenda_a_quien_ya_es_cliente_de_otro(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = Base::nueva(opciones).await;
    // El celular de la clienta de Mateo.
    let nueva = base.nueva_cita(base.ficha, 720, Some("+573000000001"));
    let id = creada(base.repo.agendar(&base.santi, &nueva).await.unwrap());
    let cita = base.repo.cita(&base.santi, id).await.unwrap().unwrap();
    assert_eq!(cita.celular.as_deref(), Some("+573000000001"));
    assert_eq!(base.contar("cliente").await, 2);
    assert_eq!(base.contar("cliente WHERE nombre = 'Julián'").await, 0);
    assert_eq!(
        base.contar(&format!(
            "cita WHERE autorizada_por = '{}' AND autorizacion_version = 'panel-1'",
            base.santi.usuario_id
        ))
        .await,
        1
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn de_dos_altas_a_la_misma_hora_entra_una(_: PgPoolOptions, opciones: PgConnectOptions) {
    let base = Base::nueva(opciones).await;
    let una = base.nueva_cita(base.ficha, 720, None);
    let otra = base.nueva_cita(base.ficha, 720, Some("+573000000009"));
    let (a, b) = tokio::join!(
        base.repo.agendar(&base.ana, &una),
        base.repo.agendar(&base.ana, &otra)
    );
    let ocupadas = [a.unwrap(), b.unwrap()]
        .iter()
        .filter(|r| **r == AltaPanel::FranjaOcupada)
        .count();
    assert_eq!(ocupadas, 1);
    assert_eq!(base.contar("cita").await, 3);
}

#[sqlx::test(migrations = "../../migrations")]
async fn la_misma_clave_no_crea_dos_citas(_: PgPoolOptions, opciones: PgConnectOptions) {
    let base = Base::nueva(opciones).await;
    let nueva = base.nueva_cita(base.ficha, 720, None);
    let (a, b) = tokio::join!(
        base.repo.agendar(&base.ana, &nueva),
        base.repo.agendar(&base.ana, &nueva)
    );
    assert_eq!(a.unwrap(), b.unwrap());
    let otra_vez = base.repo.agendar(&base.ana, &nueva).await.unwrap();
    assert!(matches!(otra_vez, AltaPanel::Creada(_)));
    assert_eq!(base.contar("cita").await, 3);
}

#[sqlx::test(migrations = "../../migrations")]
async fn mover_cambia_la_hora_una_sola_vez(_: PgPoolOptions, opciones: PgConnectOptions) {
    let base = Base::nueva(opciones).await;
    let movida = Movida {
        barbero: base.otra_ficha,
        duracion_min: 45,
        precio: 30_000,
        ..base.movida(900)
    };
    let resultado = base.repo.mover(&base.ana, &movida).await.unwrap();
    assert_eq!(resultado, Resultado::Hecho);
    let cita = base.repo.cita(&base.ana, base.cita).await.unwrap().unwrap();
    assert_eq!((cita.barbero_id, cita.minuto), (base.otra_ficha, 900));
    assert_eq!((cita.duracion_min, cita.precio), (45, 30_000));
    assert_eq!(cita.estado, EstadoCita::Reservada);
    assert_eq!(
        base.repo.mover(&base.ana, &movida).await.unwrap(),
        Resultado::Repetido
    );
    assert_eq!(
        base.contar("auditoria WHERE accion = 'cita_movida'").await,
        1
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn mover_con_lo_visto_viejo_o_a_una_hora_ocupada_no_cambia_nada(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = Base::nueva(opciones).await;
    let mut vieja = base.movida(900);
    vieja.visto.minuto = 630;
    assert_eq!(
        base.repo.mover(&base.ana, &vieja).await.unwrap(),
        Resultado::CambioAntes
    );
    // Encima de la de Mateo, a las 11:00.
    let ocupada = Movida {
        barbero: base.otra_ficha,
        ..base.movida(660)
    };
    assert_eq!(
        base.repo.mover(&base.ana, &ocupada).await.unwrap(),
        Resultado::FranjaOcupada
    );
    assert_eq!(base.contar("operacion").await, 0, "la clave queda libre");
}

#[sqlx::test(migrations = "../../migrations")]
async fn un_permiso_y_las_citas_de_sus_dias(_: PgPoolOptions, opciones: PgConnectOptions) {
    let base = Base::nueva(opciones).await;
    let permiso = id(
        &base.dueno,
        format!(
            "INSERT INTO permiso (barberia_id, barbero_id, desde, hasta, hora_desde, hora_hasta,
                 motivo, estado, solicitado_por)
             VALUES ('{}', '{}', '{DIA}', '{DIA}', 720, 780, 'x', 'aprobado', '{}') RETURNING id",
            base.ana.barberia_id, base.ficha, base.ana.usuario_id
        ),
    )
    .await;
    let dia = base.ana.hoy;

    let (barbero, periodo, estado) = base
        .repo
        .permiso(&base.ana, permiso)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(barbero, Some(base.ficha));
    assert_eq!(
        (periodo.desde, periodo.hasta, periodo.horas),
        (dia, dia, Some((720, 780)))
    );
    assert_eq!(estado, EstadoPermiso::Aprobado);
    assert!(
        base.repo
            .permiso(&base.ana, Uuid::new_v4())
            .await
            .unwrap()
            .is_none()
    );

    let entre = |desde, hasta| base.repo.citas_entre(&base.ana, desde, hasta);
    let del_dia = entre(dia.mas_dias(-1), dia.mas_dias(1)).await.unwrap();
    assert_eq!(
        del_dia.iter().map(|c| c.id).collect::<Vec<_>>(),
        [base.cita, base.ajena]
    );
    assert_eq!(entre(dia, dia).await.unwrap().len(), 2);
    assert!(
        entre(dia.mas_dias(1), dia.mas_dias(3))
            .await
            .unwrap()
            .is_empty()
    );
}
