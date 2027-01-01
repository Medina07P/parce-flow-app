//! Repositorio público con PostgreSQL real y el rol `parce_publico`.

use application::*;
use domain::Fecha;
use infrastructure::postgres::RepositorioPublico;
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use uuid::Uuid;

struct Base {
    dueno: PgPool,
    repo: RepositorioPublico,
    local: Local,
    barbero: Uuid,
    servicio: Uuid,
    usuario: Uuid,
}

async fn id(dueno: &PgPool, sentencia: String) -> Uuid {
    sqlx::query_scalar(AssertSqlSafe(sentencia))
        .fetch_one(dueno)
        .await
        .unwrap()
}

async fn ejecutar(dueno: &PgPool, sentencia: String) {
    sqlx::raw_sql(AssertSqlSafe(sentencia))
        .execute(dueno)
        .await
        .unwrap();
}

/// Lejos en el futuro, para que las citas cuenten como futuras.
fn lunes() -> Fecha {
    Fecha::desde_iso("2030-01-07").unwrap()
}

impl Base {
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
        let barbero = id(
            &dueno,
            format!(
                "INSERT INTO barbero (barberia_id, sede_id, nombre, color)
                 VALUES ('{barberia}', '{sede}', 'Santi', 0) RETURNING id"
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
            "INSERT INTO usuario (correo) VALUES ('ana@b.co') RETURNING id".into(),
        )
        .await;
        ejecutar(
            &dueno,
            format!(
                "INSERT INTO barbero_servicio VALUES ('{barberia}', '{barbero}', '{servicio}');
                 INSERT INTO jornada (barberia_id, barbero_id, dia, entrada, salida)
                 VALUES ('{barberia}', '{barbero}', 0, 540, 1080);"
            ),
        )
        .await;
        let publico = PgPool::connect_with(
            opciones
                .username("parce_publico")
                .password("parce_publico_local"),
        )
        .await
        .unwrap();
        let repo = RepositorioPublico::new(publico);
        let local = repo.local("el-corte").await.unwrap().unwrap();
        Self {
            dueno,
            repo,
            local,
            barbero,
            servicio,
            usuario,
        }
    }

    fn cita(&self, inicio: u16, celular: &str) -> NuevaCita {
        NuevaCita {
            clave: Uuid::new_v4(),
            barbero: self.barbero,
            servicios: vec![LineaServicio {
                servicio: self.servicio,
                duracion_min: 30,
                precio: 20_000,
            }],
            fecha: lunes(),
            inicio,
            duracion_min: 30,
            precio: 20_000,
            confirmada: true,
            nombre: "Camila".into(),
            apellido: "Rojas".into(),
            celular: celular.into(),
            nota: "puerta azul".into(),
            autorizacion: "v1",
            cumple: None,
            volver: false,
        }
    }

    async fn crear(&self, nueva: &NuevaCita) -> AltaDeCita {
        self.repo.crear(&self.local, nueva).await.unwrap()
    }

    async fn contar(&self, consulta: &str) -> i64 {
        sqlx::query_scalar(AssertSqlSafe(format!("SELECT count(*) FROM {consulta}")))
            .fetch_one(&self.dueno)
            .await
            .unwrap()
    }

    async fn ocupacion(&self) -> Ocupacion {
        self.repo
            .ocupacion(self.local.id, self.barbero, lunes(), "America/Bogota", None)
            .await
            .unwrap()
    }
}

fn creada(alta: &AltaDeCita) -> &Cita {
    match alta {
        AltaDeCita::Creada(cita) => cita,
        otra => panic!("{otra:?}"),
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn lee_la_barberia_y_solo_lo_que_se_ofrece(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = Base::nueva(opciones).await;
    assert_eq!(base.local.nombre, "El Corte");
    assert_eq!(base.local.anticipacion_min, 30);
    assert!(base.repo.local("otra").await.unwrap().is_none());
    ejecutar(
        &base.dueno,
        format!(
            "INSERT INTO servicio (barberia_id, nombre, duracion_min, precio, visible)
             VALUES ('{0}', 'Oculto', 30, 0, false);
             INSERT INTO servicio (barberia_id, nombre, duracion_min, precio, activo)
             VALUES ('{0}', 'Viejo', 30, 0, false);
             INSERT INTO barbero (barberia_id, sede_id, nombre, color, activo)
             SELECT barberia_id, sede_id, 'Ido', 1, false FROM barbero;",
            base.local.id
        ),
    )
    .await;
    let oferta = base.repo.oferta(base.local.id).await.unwrap();
    assert_eq!(oferta.servicios.len(), 1);
    assert_eq!(oferta.barberos.len(), 1);
    assert_eq!(oferta.barberos[0].servicios, [base.servicio]);
    assert_eq!(oferta.barberos[0].jornadas.len(), 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn en_linea_una_atendida_antes_sigue_ocupando_lo_acordado(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = Base::nueva(opciones).await;
    base.crear(&base.cita(600, "+573000000001")).await;
    for estado in ["completada", "no_asistio"] {
        ejecutar(
            &base.dueno,
            format!(
                "UPDATE cita SET estado = '{estado}',
                     periodo = tstzrange(lower(periodo), lower(periodo) + interval '15 minutes')"
            ),
        )
        .await;
        assert_eq!(base.ocupacion().await.ocupados, [(600, 630)], "{estado}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn ocupa_en_hora_local_las_citas_y_los_permisos_aprobados(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = Base::nueva(opciones).await;
    base.crear(&base.cita(600, "+573000000001")).await;
    let permiso = |barbero: &str, desde: u16, estado: &str| {
        format!(
            "INSERT INTO permiso (barberia_id, barbero_id, desde, hasta, hora_desde, hora_hasta,
                                  estado, solicitado_por)
             VALUES ('{}', {barbero}, '{1}', '{1}', {desde}, {2}, '{estado}', '{3}')",
            base.local.id,
            lunes(),
            desde + 30,
            base.usuario
        )
    };
    let suyo = format!("'{}'", base.barbero);
    ejecutar(&base.dueno, permiso(&suyo, 660, "aprobado")).await;
    ejecutar(&base.dueno, permiso("NULL", 720, "aprobado")).await;
    ejecutar(&base.dueno, permiso(&suyo, 780, "pendiente")).await;

    let ocupacion = base.ocupacion().await;
    assert_eq!(ocupacion.ocupados, [(600, 630)]);
    assert_eq!(ocupacion.citas, 1);
    let mut horas: Vec<_> = ocupacion
        .permisos
        .iter()
        .map(|p| p.horas.unwrap())
        .collect();
    horas.sort_unstable();
    assert_eq!(horas, [(660, 690), (720, 750)]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn guarda_sin_cambiar_la_ficha_y_sin_datos_en_la_auditoria(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = Base::nueva(opciones).await;
    let alta = base.crear(&base.cita(600, "+573000000001")).await;
    let cita = creada(&alta);
    assert_eq!(
        (cita.barbero.as_str(), cita.servicio.as_str()),
        ("Santi", "Corte")
    );
    assert_eq!((cita.fecha, cita.inicio), (lunes(), 600));
    assert_eq!(cita.inicio_utc, "2030-01-07T15:00:00Z");
    assert!(cita.confirmada);

    let mut otra = base.cita(660, "+573000000001");
    otra.nombre = "Impostor".into();
    otra.confirmada = false;
    assert!(!creada(&base.crear(&otra).await).confirmada);
    assert_eq!(base.contar("cliente").await, 1);
    assert_eq!(base.contar("cliente WHERE nombre = 'Camila'").await, 1);
    assert_eq!(base.contar("cita WHERE nombre = 'Impostor'").await, 1);
    let registros = "auditoria WHERE accion = 'cita_creada' AND usuario_id IS NULL";
    assert_eq!(base.contar(registros).await, 2);
    let con_datos = "auditoria WHERE detalle::text ~ 'Camila|Rojas|3000000001|puerta'";
    assert_eq!(base.contar(con_datos).await, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn de_dos_a_la_misma_hora_entra_una(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let base = Base::nueva(opciones).await;
    let (una, dos) = (
        base.cita(600, "+573000000001"),
        base.cita(615, "+573000000002"),
    );
    let (a, b) = tokio::join!(base.crear(&una), base.crear(&dos));
    let ocupadas = [&a, &b]
        .iter()
        .filter(|r| matches!(r, AltaDeCita::FranjaOcupada))
        .count();
    assert_eq!(ocupadas, 1, "{a:?} {b:?}");
    assert_eq!(base.contar("cita").await, 1);
    // La que no entró tampoco dejó ficha.
    assert_eq!(base.contar("cliente").await, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn un_celular_no_pasa_de_tres_citas_ni_a_la_vez(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = Base::nueva(opciones).await;
    let citas: Vec<NuevaCita> = [600, 660, 720, 780]
        .into_iter()
        .map(|inicio| base.cita(inicio, "+573000000001"))
        .collect();
    let (a, b, c, d) = tokio::join!(
        base.crear(&citas[0]),
        base.crear(&citas[1]),
        base.crear(&citas[2]),
        base.crear(&citas[3])
    );
    let negadas = [&a, &b, &c, &d]
        .iter()
        .filter(|r| matches!(r, AltaDeCita::Limite))
        .count();
    assert_eq!(negadas, 1);
    assert_eq!(base.contar("cita").await, 3);
}

#[sqlx::test(migrations = "../../migrations")]
async fn la_misma_clave_no_crea_otra(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let base = Base::nueva(opciones).await;
    let nueva = base.cita(600, "+573000000001");
    let (a, b) = tokio::join!(base.crear(&nueva), base.crear(&nueva));
    assert_eq!(creada(&a).inicio, 600);
    assert_eq!(creada(&b).inicio, 600);
    assert_eq!(base.contar("cita").await, 1);
    let previa = base
        .repo
        .por_clave(base.local.id, nueva.clave)
        .await
        .unwrap();
    assert_eq!(previa.unwrap().inicio, 600);
    let ajena = base.repo.por_clave(Uuid::new_v4(), nueva.clave).await;
    assert!(ajena.unwrap().is_none());
}
