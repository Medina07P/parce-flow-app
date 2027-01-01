//! Repositorio de catálogo con PostgreSQL real y el rol de la API.

use application::*;
use domain::Rol;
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

    async fn servicio(&self, m: &Miembro, nombre: &str) -> Uuid {
        let datos = DatosServicio {
            nombre: nombre.into(),
            duracion_min: 30,
            precio: 20_000,
            visible: true,
            activo: true,
        };
        self.repo.crear_servicio(m, &datos).await.unwrap()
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

fn perfil(descripcion: &str) -> DatosPerfil {
    DatosPerfil {
        descripcion: descripcion.into(),
        especialidades: vec![],
        redes: Redes::default(),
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

#[sqlx::test(migrations = "../../migrations")]
async fn guarda_servicios_y_barberos_con_auditoria(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = Base::nueva(opciones).await;
    let ana = base.ana;
    let corte = base.servicio(&ana, "Corte").await;
    let barba = base.servicio(&ana, "Barba").await;
    let cambio = DatosServicio {
        nombre: "Barba larga".into(),
        duracion_min: 45,
        precio: 15_000,
        visible: false,
        activo: false,
    };
    assert!(
        base.repo
            .cambiar_servicio(&ana, barba, &cambio)
            .await
            .unwrap()
    );
    let lista = base.repo.servicios(&ana).await.unwrap();
    assert_eq!(lista.len(), 2);
    let guardado = lista.iter().find(|s| s.id == barba).unwrap();
    assert_eq!(
        (
            guardado.nombre.as_str(),
            guardado.duracion_min,
            guardado.precio
        ),
        ("Barba larga", 45, 15_000)
    );
    assert!(!guardado.visible && !guardado.activo);

    let datos = ficha("Santiago", vec![corte, barba]);
    let Guardado::Hecho(id) = base.repo.crear_barbero(&ana, &datos, false).await.unwrap() else {
        panic!("no se creó");
    };
    assert_eq!(base.ver(&ana, id).await.servicios.len(), 2);
    let datos = ficha("Santi", vec![corte]);
    let guardado = base.repo.cambiar_barbero(&ana, id, &datos).await.unwrap();
    assert_eq!(guardado, Guardado::Hecho(id));
    let santi = base.ver(&ana, id).await;
    assert_eq!((santi.nombre.as_str(), santi.color), ("Santi", 3));
    assert_eq!(santi.servicios, [corte]);
    assert!(santi.acceso.is_none() && !santi.es_mio);

    for accion in [
        "servicio_creado",
        "servicio_cambiado",
        "barbero_creado",
        "barbero_cambiado",
    ] {
        let filas = format!("auditoria WHERE accion = '{accion}'");
        assert!(base.contar(&filas).await >= 1, "{accion}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn lo_de_otra_barberia_no_se_toca(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let base = Base::nueva(opciones).await;
    let ana = base.ana;
    let luis = sembrar(&base.dueno, "la-45", "luis@b.co").await;
    let ajeno = base.servicio(&luis, "Ajeno").await;
    let suyo = base.barbero(&luis, "Pedro", false).await;

    let datos = ficha("Santiago", vec![ajeno]);
    let guardado = base.repo.crear_barbero(&ana, &datos, false).await.unwrap();
    assert_eq!(guardado, Guardado::ServicioAjeno);
    assert_eq!(base.contar("barbero").await, 1);
    let guardado = base.repo.cambiar_barbero(&ana, suyo, &datos).await.unwrap();
    assert_eq!(guardado, Guardado::NoExiste);
    assert!(base.repo.barberos(&ana).await.unwrap().is_empty());
    assert!(base.repo.servicios(&ana).await.unwrap().is_empty());
    let ligado = base.repo.dar_acceso(&ana, suyo, "x@b.co").await.unwrap();
    assert_eq!(ligado, Ligado::NoExiste);
    assert!(!base.repo.quitar_acceso(&ana, suyo).await.unwrap());
    assert!(
        !base
            .repo
            .cambiar_perfil(&ana, suyo, &perfil("x"))
            .await
            .unwrap()
    );
    let foto = base.repo.cambiar_foto(&ana, suyo, Some("f.jpg")).await;
    assert_eq!(foto.unwrap(), None);
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_acceso_se_da_y_se_quita(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let base = Base::nueva(opciones).await;
    let ana = base.ana;
    let santi = base.barbero(&ana, "Santiago", false).await;
    let mateo = base.barbero(&ana, "Mateo", false).await;

    for _ in 0..2 {
        let ligado = base.repo.dar_acceso(&ana, santi, "s@b.co").await.unwrap();
        assert_eq!(ligado, Ligado::Hecho);
    }
    let acceso = base.ver(&ana, santi).await.acceso.unwrap();
    assert_eq!(acceso.correo, "s@b.co");
    assert!(!acceso.activo && !acceso.es_dueno);
    let ligado = base
        .repo
        .dar_acceso(&ana, santi, "otro@b.co")
        .await
        .unwrap();
    assert_eq!(ligado, Ligado::ConAcceso);
    let ligado = base.repo.dar_acceso(&ana, mateo, "s@b.co").await.unwrap();
    assert_eq!(ligado, Ligado::CorreoOcupado);

    // Al entrar, la invitación se activa y el barbero solo edita lo suyo.
    let usuario = base
        .repo
        .registrar(&IdentidadExterna {
            uid: "s".into(),
            correo: "s@b.co".into(),
            nombre: String::new(),
            correo_verificado: true,
        })
        .await
        .unwrap();
    let santiago = Miembro {
        usuario_id: usuario.id,
        barberia_id: ana.barberia_id,
        rol: Rol::Barbero,
        hoy: domain::Fecha::desde_dias(20_000),
        minuto: 0,
    };
    assert!(base.ver(&santiago, santi).await.es_mio);
    assert!(base.ver(&ana, santi).await.acceso.unwrap().activo);
    assert!(
        base.repo
            .cambiar_perfil(&santiago, santi, &perfil("Hola"))
            .await
            .unwrap()
    );
    assert!(
        !base
            .repo
            .cambiar_perfil(&santiago, mateo, &perfil("No"))
            .await
            .unwrap()
    );
    let mut completo = perfil("Hola");
    completo.especialidades = vec!["Barba".into()];
    completo.redes.instagram = Some("https://instagram.com/santi".into());
    base.repo
        .cambiar_perfil(&santiago, santi, &completo)
        .await
        .unwrap();
    let ficha = base.ver(&ana, santi).await;
    assert_eq!(ficha.identificador, "santiago");
    assert_eq!(ficha.especialidades, ["Barba"]);
    assert_eq!(
        ficha.redes.instagram.as_deref(),
        Some("https://instagram.com/santi")
    );
    assert_eq!(ficha.redes.tiktok, None);
    let foto = base
        .repo
        .cambiar_foto(&santiago, santi, Some("a.jpg"))
        .await;
    assert_eq!(foto.unwrap(), Some(None));
    let foto = base.repo.cambiar_foto(&santiago, santi, None).await;
    assert_eq!(foto.unwrap(), Some(Some("a.jpg".into())));

    assert!(base.repo.quitar_acceso(&ana, santi).await.unwrap());
    assert!(base.ver(&ana, santi).await.acceso.is_none());
    assert_eq!(base.contar("membresia WHERE rol = 'barbero'").await, 0);
    for accion in [
        "acceso_dado",
        "acceso_quitado",
        "perfil_cambiado",
        "foto_cambiada",
    ] {
        let filas = format!("auditoria WHERE accion = '{accion}'");
        assert!(base.contar(&filas).await >= 1, "{accion}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_dueno_tiene_una_sola_ficha_y_no_pierde_su_cuenta(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = Base::nueva(opciones).await;
    let ana = base.ana;
    let suya = base.barbero(&ana, "Ana", true).await;
    let ficha_ana = base.ver(&ana, suya).await;
    assert!(ficha_ana.es_mio && ficha_ana.acceso.unwrap().es_dueno);
    let otra = base
        .repo
        .crear_barbero(&ana, &ficha("Ana dos", vec![]), true)
        .await
        .unwrap();
    assert_eq!(otra, Guardado::YaTieneFicha);
    assert_eq!(base.contar("barbero").await, 1);
    assert!(base.repo.quitar_acceso(&ana, suya).await.unwrap());
    assert_eq!(base.contar("membresia WHERE rol = 'dueno'").await, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn guarda_los_ajustes(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let base = Base::nueva(opciones).await;
    let ana = base.ana;
    let inicial = base.repo.ajustes(&ana).await.unwrap();
    assert_eq!(
        (
            inicial.intervalo_min,
            inicial.confirma_sola,
            inicial.plazo_cancelacion_h,
            inicial.anticipacion_min
        ),
        (30, true, 2, 30)
    );
    let nuevos = Ajustes {
        nombre: "El Corte 2".into(),
        whatsapp: Some("3000000000".into()),
        intervalo_min: 20,
        confirma_sola: false,
        plazo_cancelacion_h: 6,
        anticipacion_min: 0,
    };
    base.repo.cambiar_ajustes(&ana, &nuevos).await.unwrap();
    let guardados = base.repo.ajustes(&ana).await.unwrap();
    assert_eq!(guardados.nombre, "El Corte 2");
    assert_eq!(guardados.whatsapp.as_deref(), Some("3000000000"));
    assert_eq!(guardados.intervalo_min, 20);
    assert!(!guardados.confirma_sola);
    assert_eq!(guardados.anticipacion_min, 0);
    let filas = "auditoria WHERE accion = 'ajustes_cambiados'";
    assert_eq!(base.contar(filas).await, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_barbero_unico_recibe_cada_servicio_nuevo(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = Base::nueva(opciones).await;
    let ana = base.ana;
    let santi = base.barbero(&ana, "Santiago", false).await;
    let corte = base.servicio(&ana, "Corte").await;
    assert_eq!(base.ver(&ana, santi).await.servicios, [corte]);

    let mateo = base.barbero(&ana, "Mateo", false).await;
    base.servicio(&ana, "Barba").await;
    assert_eq!(base.ver(&ana, santi).await.servicios, [corte]);
    assert!(base.ver(&ana, mateo).await.servicios.is_empty());
}
