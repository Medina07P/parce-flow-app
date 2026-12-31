//! Repositorio de administración con PostgreSQL real y el rol de la API.

use application::*;
use domain::{Fecha, MedioPago, Slug};
use infrastructure::postgres::RepositorioPostgres;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use uuid::Uuid;

fn fecha(texto: &str) -> Fecha {
    Fecha::desde_iso(texto).unwrap()
}

struct Base {
    dueno: PgPool,
    repo: RepositorioPostgres,
    jefe: Uuid,
}

impl Base {
    async fn nueva(opciones: PgConnectOptions) -> Self {
        let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
        let jefe: Uuid = sqlx::query_scalar(
            "INSERT INTO usuario (correo, es_superadmin) VALUES ('jefe@b.co', true) RETURNING id",
        )
        .fetch_one(&dueno)
        .await
        .unwrap();
        let api = PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
            .await
            .unwrap();
        Self {
            dueno,
            repo: RepositorioPostgres::new(api),
            jefe,
        }
    }

    async fn contar(&self, tabla: &'static str) -> i64 {
        let consulta = format!("SELECT count(*) FROM {tabla}");
        sqlx::query_scalar(sqlx::AssertSqlSafe(consulta))
            .fetch_one(&self.dueno)
            .await
            .unwrap()
    }

    async fn crear(&self, slug: &str) -> Uuid {
        match self.repo.crear(self.jefe, &alta(slug)).await.unwrap() {
            Alta::Creada(id) => id,
            Alta::EnlaceOcupado => panic!("enlace ocupado"),
        }
    }
}

fn alta(slug: &str) -> NuevaBarberia {
    NuevaBarberia {
        slug: Slug::new(slug).unwrap(),
        nombre: "El Corte".into(),
        zona_horaria: "America/Bogota".into(),
        moneda: "COP".into(),
        correo_dueno: "ana@b.co".into(),
        paga_hasta: fecha("2027-01-02"),
    }
}

fn pago(clave: u128) -> PagoNuevo {
    PagoNuevo {
        clave: Uuid::from_u128(clave),
        fecha: fecha("2026-12-26"),
        valor: 40_000,
        medio: MedioPago::Nequi,
        paga_hasta: fecha("2027-02-02"),
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn crear_deja_todo_y_un_enlace_repetido_no_deja_nada(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = Base::nueva(opciones).await;
    let id = base.crear("el-corte").await;

    let expediente = base.repo.ver(id).await.unwrap().unwrap();
    assert_eq!(expediente.barberia.paga_hasta, fecha("2027-01-02"));
    assert!(!expediente.barberia.suspendida);
    assert_eq!(expediente.duenos.len(), 1);
    assert!(!expediente.duenos[0].activo);
    assert_eq!(base.repo.listar().await.unwrap().len(), 1);

    assert_eq!(
        base.repo.crear(base.jefe, &alta("el-corte")).await.unwrap(),
        Alta::EnlaceOcupado
    );
    for tabla in ["barberia", "sede", "membresia", "auditoria"] {
        assert_eq!(base.contar(tabla).await, 1, "{tabla}");
    }
    assert!(base.repo.ver(Uuid::nil()).await.unwrap().is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn un_pago_repetido_no_se_duplica_ni_quita_la_suspension(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = Base::nueva(opciones).await;
    let id = base.crear("el-corte").await;
    let suspender = Cambios {
        suspendida: Some(true),
        paga_hasta: None,
    };
    assert!(base.repo.cambiar(base.jefe, id, &suspender).await.unwrap());

    let antes = base.repo.ver(id).await.unwrap().unwrap();
    assert!(antes.barberia.en_prueba);
    assert!(
        base.repo
            .registrar_pago(base.jefe, id, &pago(1))
            .await
            .unwrap()
    );
    let mut repetido = pago(1);
    repetido.paga_hasta = fecha("2030-01-01");
    assert!(
        base.repo
            .registrar_pago(base.jefe, id, &repetido)
            .await
            .unwrap()
    );

    let expediente = base.repo.ver(id).await.unwrap().unwrap();
    assert_eq!(expediente.pagos.len(), 1);
    assert_eq!(expediente.pagos[0].moneda, "COP");
    assert_eq!(expediente.barberia.paga_hasta, fecha("2027-02-02"));
    assert!(expediente.barberia.suspendida);
    assert!(!expediente.barberia.en_prueba, "el pago termina la prueba");
    assert!(
        !base
            .repo
            .registrar_pago(base.jefe, Uuid::nil(), &pago(2))
            .await
            .unwrap()
    );
    assert!(
        !base
            .repo
            .cambiar(base.jefe, Uuid::nil(), &suspender)
            .await
            .unwrap()
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn siempre_queda_un_dueno_aunque_se_pidan_a_la_vez(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = Base::nueva(opciones).await;
    let id = base.crear("el-corte").await;
    assert!(
        base.repo
            .agregar_dueno(base.jefe, id, "luis@b.co")
            .await
            .unwrap()
    );
    assert!(
        base.repo
            .agregar_dueno(base.jefe, id, "luis@b.co")
            .await
            .unwrap()
    );
    assert!(
        !base
            .repo
            .agregar_dueno(base.jefe, Uuid::nil(), "luis@b.co")
            .await
            .unwrap()
    );
    let duenos = base.repo.ver(id).await.unwrap().unwrap().duenos;
    assert_eq!(duenos.len(), 2);

    let (a, b) = tokio::join!(
        base.repo.quitar_dueno(base.jefe, id, duenos[0].id),
        base.repo.quitar_dueno(base.jefe, id, duenos[1].id),
    );
    let mut resultados = [a.unwrap(), b.unwrap()];
    resultados.sort_by_key(|r| *r != Retiro::Quitado);
    assert_eq!(resultados, [Retiro::Quitado, Retiro::UltimoDueno]);
    assert_eq!(base.contar("membresia").await, 1);
    assert_eq!(
        base.repo
            .quitar_dueno(base.jefe, id, Uuid::nil())
            .await
            .unwrap(),
        Retiro::NoExiste
    );
}
