//! Horarios y permisos con PostgreSQL real y el rol de la API.

use application::*;
use domain::{EstadoPermiso, Fecha, Jornada, Periodo, Rol};
use infrastructure::postgres::RepositorioPostgres;
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use uuid::Uuid;

struct Base {
    dueno: PgPool,
    repo: RepositorioPostgres,
    ana: Miembro,
}

impl Base {
    async fn nueva(opciones: PgConnectOptions) -> Self {
        let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
        let ana = sembrar(&dueno, "el-corte", "ana@b.co").await;
        let api = PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
            .await
            .unwrap();
        Self {
            dueno,
            repo: RepositorioPostgres::new(api),
            ana,
        }
    }

    async fn contar(&self, consulta: &str) -> i64 {
        sqlx::query_scalar(AssertSqlSafe(format!("SELECT count(*) FROM {consulta}")))
            .fetch_one(&self.dueno)
            .await
            .unwrap()
    }

    async fn barbero(&self, m: &Miembro, nombre: &str, soy_yo: bool) -> Uuid {
        match self
            .repo
            .crear_barbero(m, &ficha(nombre, vec![]), soy_yo)
            .await
            .unwrap()
        {
            Guardado::Hecho(id) => id,
            otro => panic!("{otro:?}"),
        }
    }

    async fn ver(&self, m: &Miembro, id: Uuid) -> Barbero {
        let lista = self.repo.barberos(m).await.unwrap();
        lista.into_iter().find(|b| b.id == id).unwrap()
    }
}

async fn sembrar(dueno: &PgPool, slug: &str, correo: &str) -> Miembro {
    let barberia: Uuid = sqlx::query_scalar(
        "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
         VALUES ($1, $1, 'America/Bogota', 'COP', current_date) RETURNING id",
    )
    .bind(slug)
    .fetch_one(dueno)
    .await
    .unwrap();
    sqlx::query("INSERT INTO sede (barberia_id, nombre) VALUES ($1, 'Principal')")
        .bind(barberia)
        .execute(dueno)
        .await
        .unwrap();
    let usuario: Uuid = sqlx::query_scalar("INSERT INTO usuario (correo) VALUES ($1) RETURNING id")
        .bind(correo)
        .fetch_one(dueno)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO membresia (barberia_id, correo, usuario_id, rol) VALUES ($1, $2, $3, 'dueno')",
    )
    .bind(barberia)
    .bind(correo)
    .bind(usuario)
    .execute(dueno)
    .await
    .unwrap();
    Miembro {
        usuario_id: usuario,
        barberia_id: barberia,
        rol: Rol::Dueno,
        hoy: domain::Fecha::desde_dias(20_000),
        minuto: 0,
    }
}

fn ficha(nombre: &str, servicios: Vec<Uuid>) -> DatosBarbero {
    DatosBarbero {
        nombre: nombre.into(),
        color: 3,
        servicios,
        activo: true,
    }
}

fn jornada(dia: u8, descanso: Option<(u16, u16)>) -> Jornada {
    Jornada {
        dia,
        entrada: 540,
        salida: 1140,
        descanso,
    }
}

fn datos(barbero: Option<Uuid>, horas: Option<(u16, u16)>) -> DatosPermiso {
    let dia = Fecha::desde_iso("2027-01-08").unwrap();
    DatosPermiso {
        barbero,
        periodo: Periodo {
            desde: dia,
            hasta: dia,
            horas,
        },
        motivo: "Viaje".into(),
    }
}

impl Base {
    async fn permiso(&self, m: &Miembro, id: Uuid) -> Permiso {
        let lista = self.repo.permisos(m).await.unwrap();
        lista.into_iter().find(|p| p.id == id).unwrap()
    }

    /// Da acceso a la ficha y devuelve a esa persona como miembro.
    async fn con_acceso(&self, ficha: Uuid) -> Miembro {
        self.repo
            .dar_acceso(&self.ana, ficha, "s@b.co")
            .await
            .unwrap();
        let usuario: Uuid =
            sqlx::query_scalar("INSERT INTO usuario (correo) VALUES ('s@b.co') RETURNING id")
                .fetch_one(&self.dueno)
                .await
                .unwrap();
        sqlx::query("UPDATE membresia SET usuario_id = $1 WHERE correo = 's@b.co'")
            .bind(usuario)
            .execute(&self.dueno)
            .await
            .unwrap();
        Miembro {
            usuario_id: usuario,
            rol: Rol::Barbero,
            ..self.ana
        }
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn la_semana_se_reemplaza_completa(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let base = Base::nueva(opciones).await;
    let ficha = base.barbero(&base.ana, "Santiago", false).await;
    let primera = [jornada(0, Some((780, 840))), jornada(1, None)];
    assert!(
        base.repo
            .cambiar_horario(&base.ana, ficha, &primera)
            .await
            .unwrap()
    );
    assert_eq!(base.ver(&base.ana, ficha).await.horario, primera);

    let segunda = [jornada(5, None)];
    base.repo
        .cambiar_horario(&base.ana, ficha, &segunda)
        .await
        .unwrap();
    assert_eq!(base.ver(&base.ana, ficha).await.horario, segunda);
    assert!(
        !base
            .repo
            .cambiar_horario(&base.ana, Uuid::new_v4(), &segunda)
            .await
            .unwrap()
    );
    assert_eq!(
        base.contar("auditoria WHERE accion = 'horario_cambiado'")
            .await,
        2
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn un_permiso_se_pide_se_responde_una_vez_y_se_anula(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = Base::nueva(opciones).await;
    let ficha = base.barbero(&base.ana, "Santiago", false).await;
    let santi = base.con_acceso(ficha).await;
    assert_eq!(base.repo.ficha_propia(&santi).await.unwrap(), Some(ficha));
    assert_eq!(base.repo.ficha_propia(&base.ana).await.unwrap(), None);

    let perdido = datos(Some(Uuid::new_v4()), None);
    let ajeno = base
        .repo
        .crear_permiso(&base.ana, &perdido, EstadoPermiso::Aprobado)
        .await
        .unwrap();
    assert_eq!(ajeno, None);
    let de_todos = base
        .repo
        .crear_permiso(&base.ana, &datos(None, None), EstadoPermiso::Aprobado)
        .await
        .unwrap()
        .unwrap();
    let pedido = base
        .repo
        .crear_permiso(
            &santi,
            &datos(Some(ficha), Some((840, 960))),
            EstadoPermiso::Pendiente,
        )
        .await
        .unwrap()
        .unwrap();

    let visto = base.permiso(&santi, pedido).await;
    assert_eq!(visto.barbero, Some((ficha, "Santiago".into())));
    assert_eq!(visto.periodo, datos(None, Some((840, 960))).periodo);
    assert!(visto.es_mio && !visto.pedido_por_dueno);
    assert!(visto.solicitado_en.ends_with('Z') && visto.respondido_en.is_none());
    let todos = base.permiso(&santi, de_todos).await;
    assert!(!todos.es_mio && todos.pedido_por_dueno && todos.barbero.is_none());

    let responder = |hacia: EstadoPermiso, texto: &'static str| {
        base.repo
            .responder_permiso(&base.ana, pedido, EstadoPermiso::Pendiente, hacia, texto)
    };
    let (una, otra) = tokio::join!(
        responder(EstadoPermiso::Aprobado, "Vale"),
        responder(EstadoPermiso::Rechazado, "No")
    );
    assert!(una.unwrap() ^ otra.unwrap());
    let respondido = base.permiso(&base.ana, pedido).await;
    assert!(respondido.respondido_en.is_some() && !respondido.respuesta.is_empty());

    base.repo
        .responder_permiso(
            &base.ana,
            pedido,
            respondido.estado,
            EstadoPermiso::Anulado,
            "",
        )
        .await
        .unwrap();
    let anulado = base.permiso(&base.ana, pedido).await;
    assert_eq!(anulado.estado, EstadoPermiso::Anulado);
    assert_eq!(anulado.respondido_en, respondido.respondido_en);
    assert_eq!(anulado.respuesta, respondido.respuesta);
    assert!(anulado.anulado_en.is_some());

    let otro = base
        .repo
        .crear_permiso(&santi, &datos(Some(ficha), None), EstadoPermiso::Pendiente)
        .await
        .unwrap()
        .unwrap();
    assert!(
        base.repo
            .responder_permiso(
                &santi,
                otro,
                EstadoPermiso::Pendiente,
                EstadoPermiso::Anulado,
                ""
            )
            .await
            .unwrap()
    );
    assert_eq!(
        base.contar("auditoria WHERE accion LIKE 'permiso_%'").await,
        6
    );
    assert_eq!(
        base.contar("auditoria WHERE detalle::text LIKE '%Viaje%' OR detalle::text LIKE '%Vale%'")
            .await,
        0
    );
}
