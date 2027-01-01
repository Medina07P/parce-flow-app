use std::sync::{Arc, Mutex};

use application::*;
use async_trait::async_trait;
use domain::{AccionPermiso, EstadoPermiso, Fecha, Periodo, Rol};
use uuid::Uuid;

const MI_FICHA: Uuid = Uuid::from_u128(1);
const OTRA_FICHA: Uuid = Uuid::from_u128(2);
const MIO: Uuid = Uuid::from_u128(20);
const DE_TODOS: Uuid = Uuid::from_u128(21);
const AJENO: Uuid = Uuid::from_u128(22);
const HOY: i32 = 20_000;

struct Verificador;

#[async_trait]
impl VerificadorIdentidad for Verificador {
    async fn verificar(&self, _: &str) -> Result<IdentidadExterna, TokenInvalido> {
        Ok(IdentidadExterna {
            uid: "u".into(),
            correo: "ana@b.co".into(),
            nombre: String::new(),
            correo_verificado: true,
        })
    }
}

struct RelojFijo;

impl Reloj for RelojFijo {
    fn ahora(&self, zona_horaria: &str, _: i32) -> (Fecha, u16) {
        (self.hoy(zona_horaria), 0)
    }
    fn hoy(&self, _: &str) -> Fecha {
        Fecha::desde_dias(20_000)
    }
}

struct Accesos {
    rol: Option<Rol>,
    suspendida: bool,
}

#[async_trait]
impl RepositorioIdentidad for Accesos {
    async fn conocido(&self, _: &str) -> Result<bool, ErrorRepositorio> {
        Ok(true)
    }
    async fn registrar(&self, i: &IdentidadExterna) -> Result<Usuario, ErrorRepositorio> {
        Ok(Usuario {
            id: Uuid::from_u128(99),
            correo: i.correo.clone(),
            nombre: String::new(),
            es_superadmin: false,
        })
    }
    async fn membresias(&self, _: Uuid) -> Result<Vec<Membresia>, ErrorRepositorio> {
        Ok(vec![])
    }
    async fn barberia_de(
        &self,
        _: Uuid,
        barberia: Uuid,
    ) -> Result<Option<BarberiaDeUsuario>, ErrorRepositorio> {
        Ok(self.rol.map(|rol| BarberiaDeUsuario {
            id: barberia,
            slug: "el-corte".into(),
            nombre: "El Corte".into(),
            zona_horaria: "America/Bogota".into(),
            moneda: "COP".into(),
            paga_hasta: Fecha::desde_dias(20_000),
            suspendida: self.suspendida,
            en_prueba: false,
            pidio_premium: false,
            rol,
        }))
    }
}

#[derive(Default)]
struct Repo {
    escrituras: Mutex<Vec<String>>,
    sin_ficha: bool,
    /// Estado en que están los permisos.
    estado: Option<EstadoPermiso>,
    /// Otra respuesta llegó antes.
    se_adelantaron: bool,
}

fn dia(desde_hoy: i32) -> Fecha {
    Fecha::desde_dias(HOY + desde_hoy)
}

fn permiso(id: Uuid, barbero: Option<Uuid>, es_mio: bool, estado: EstadoPermiso) -> Permiso {
    Permiso {
        id,
        barbero: barbero.map(|b| (b, "Santiago".into())),
        periodo: Periodo {
            desde: dia(1),
            hasta: dia(1),
            horas: None,
        },
        motivo: String::new(),
        estado,
        respuesta: String::new(),
        es_mio,
        pedido_por_dueno: false,
        solicitado_en: "2026-12-26T15:00:00Z".into(),
        respondido_en: None,
        anulado_en: None,
    }
}

#[async_trait]
impl RepositorioPermisos for Repo {
    async fn permisos(&self, _: &Miembro) -> Result<Vec<Permiso>, ErrorRepositorio> {
        let estado = self.estado.unwrap_or(EstadoPermiso::Pendiente);
        Ok(vec![
            permiso(MIO, Some(MI_FICHA), true, estado),
            permiso(DE_TODOS, None, false, EstadoPermiso::Aprobado),
            permiso(AJENO, Some(OTRA_FICHA), false, estado),
        ])
    }
    async fn ficha_propia(&self, _: &Miembro) -> Result<Option<Uuid>, ErrorRepositorio> {
        Ok((!self.sin_ficha).then_some(MI_FICHA))
    }
    async fn crear_permiso(
        &self,
        _: &Miembro,
        d: &DatosPermiso,
        estado: EstadoPermiso,
    ) -> Result<Option<Uuid>, ErrorRepositorio> {
        if d.barbero == Some(Uuid::nil()) {
            return Ok(None);
        }
        self.escrituras
            .lock()
            .unwrap()
            .push(format!("crear {} [{}]", estado.codigo(), d.motivo));
        Ok(Some(MIO))
    }
    async fn responder_permiso(
        &self,
        _: &Miembro,
        _: Uuid,
        _: EstadoPermiso,
        hacia: EstadoPermiso,
        respuesta: &str,
    ) -> Result<bool, ErrorRepositorio> {
        self.escrituras
            .lock()
            .unwrap()
            .push(format!("{} [{respuesta}]", hacia.codigo()));
        Ok(!self.se_adelantaron)
    }
}

struct Mundo {
    casos: Permisos,
    repo: Arc<Repo>,
}

fn como(rol: Rol, repo: Repo) -> Mundo {
    let identidades = Arc::new(Identidades::new(
        Arc::new(Verificador),
        Arc::new(Accesos {
            rol: Some(rol),
            suspendida: false,
        }),
        Arc::new(RelojFijo),
    ));
    let repo = Arc::new(repo);
    Mundo {
        casos: Permisos::new(identidades, repo.clone()),
        repo,
    }
}

fn datos(barbero: Option<Uuid>, desde: i32) -> DatosPermiso {
    DatosPermiso {
        barbero,
        periodo: Periodo {
            desde: dia(desde),
            hasta: dia(desde),
            horas: None,
        },
        motivo: " Viaje ".into(),
    }
}

fn campo<T>(resultado: Result<T, ErrorAcceso>) -> &'static str {
    match resultado {
        Err(ErrorAcceso::DatoNoValido(campo)) => campo,
        _ => "sin error de dato",
    }
}

fn negado<T>(resultado: Result<T, ErrorAcceso>) -> bool {
    matches!(resultado, Err(ErrorAcceso::SinPermiso))
}

fn anotado(m: &Mundo) -> Vec<String> {
    m.repo.escrituras.lock().unwrap().clone()
}

#[tokio::test]
async fn el_dueno_registra_aprobado_para_cualquiera_y_en_cualquier_fecha() {
    let m = como(Rol::Dueno, Repo::default());
    let b = Uuid::new_v4();
    m.casos.crear("t", b, datos(None, -30)).await.unwrap();
    m.casos
        .crear("t", b, datos(Some(OTRA_FICHA), 3))
        .await
        .unwrap();
    assert_eq!(
        anotado(&m),
        ["crear aprobado [Viaje]", "crear aprobado [Viaje]"]
    );
    let perdido = m.casos.crear("t", b, datos(Some(Uuid::nil()), 1));
    assert_eq!(campo(perdido.await), "barbero_id");
}

#[tokio::test]
async fn el_barbero_pide_solo_para_si_y_desde_hoy() {
    let m = como(Rol::Barbero, Repo::default());
    let (c, b) = (&m.casos, Uuid::new_v4());
    assert!(negado(c.crear("t", b, datos(None, 1)).await));
    assert!(negado(c.crear("t", b, datos(Some(OTRA_FICHA), 1)).await));
    assert_eq!(
        campo(c.crear("t", b, datos(Some(MI_FICHA), -1)).await),
        "fechas"
    );
    assert!(anotado(&m).is_empty());
    c.crear("t", b, datos(Some(MI_FICHA), 0)).await.unwrap();
    assert_eq!(anotado(&m), ["crear pendiente [Viaje]"]);

    let sin_ficha = como(
        Rol::Barbero,
        Repo {
            sin_ficha: true,
            ..Default::default()
        },
    );
    assert!(negado(
        sin_ficha
            .casos
            .crear("t", b, datos(Some(MI_FICHA), 1))
            .await
    ));
}

#[tokio::test]
async fn cada_dato_malo_dice_su_campo() {
    let m = como(Rol::Dueno, Repo::default());
    let (c, b) = (&m.casos, Uuid::new_v4());
    let mut al_reves = datos(None, 5);
    al_reves.periodo.hasta = dia(4);
    assert_eq!(campo(c.crear("t", b, al_reves).await), "fechas");
    let mut horas = datos(None, 5);
    horas.periodo.hasta = dia(6);
    horas.periodo.horas = Some((600, 660));
    assert_eq!(campo(c.crear("t", b, horas).await), "horas");
    let mut largo = datos(None, 5);
    largo.motivo = "a".repeat(201);
    assert_eq!(campo(c.crear("t", b, largo).await), "motivo");
    let larga = "a".repeat(201);
    let respuesta = c.responder("t", b, MIO, AccionPermiso::Aprobar, &larga);
    assert_eq!(campo(respuesta.await), "respuesta");
    assert!(anotado(&m).is_empty());
}

#[tokio::test]
async fn cada_quien_ve_y_responde_lo_que_le_toca() {
    let b = Uuid::new_v4();
    let barbero = como(Rol::Barbero, Repo::default());
    let c = &barbero.casos;
    let vistos = c.listar("t", b).await.unwrap();
    assert_eq!(
        vistos.iter().map(|p| p.id).collect::<Vec<_>>(),
        [MIO, DE_TODOS]
    );
    for accion in [
        AccionPermiso::Aprobar,
        AccionPermiso::Rechazar,
        AccionPermiso::Anular,
    ] {
        assert!(negado(c.responder("t", b, MIO, accion, "").await));
    }
    assert!(negado(
        c.responder("t", b, DE_TODOS, AccionPermiso::Retirar, "")
            .await
    ));
    assert!(matches!(
        c.responder("t", b, AJENO, AccionPermiso::Retirar, "").await,
        Err(ErrorAcceso::NoEncontrada)
    ));
    assert!(anotado(&barbero).is_empty());
    // Al retirar no se guarda respuesta.
    c.responder("t", b, MIO, AccionPermiso::Retirar, "x")
        .await
        .unwrap();
    assert_eq!(anotado(&barbero), ["anulado []"]);

    let dueno = como(Rol::Dueno, Repo::default());
    let c = &dueno.casos;
    assert_eq!(c.listar("t", b).await.unwrap().len(), 3);
    assert!(negado(
        c.responder("t", b, AJENO, AccionPermiso::Retirar, "").await
    ));
    c.responder("t", b, AJENO, AccionPermiso::Rechazar, " No ")
        .await
        .unwrap();
    assert_eq!(anotado(&dueno), ["rechazado [No]"]);
}

#[tokio::test]
async fn un_permiso_no_se_responde_dos_veces() {
    let b = Uuid::new_v4();
    for repo in [
        Repo {
            estado: Some(EstadoPermiso::Rechazado),
            ..Default::default()
        },
        Repo {
            se_adelantaron: true,
            ..Default::default()
        },
    ] {
        let m = como(Rol::Dueno, repo);
        let resultado = m
            .casos
            .responder("t", b, MIO, AccionPermiso::Aprobar, "")
            .await;
        assert!(matches!(resultado, Err(ErrorAcceso::PermisoYaRespondido)));
    }
}
