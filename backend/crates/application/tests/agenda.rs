//! Casos de uso de la agenda con repositorios en memoria.

use std::sync::{Arc, Mutex};

use application::*;
use async_trait::async_trait;
use domain::{EstadoCita, Fecha, PermisosBarbero, Rol};
use uuid::Uuid;

const MI_FICHA: Uuid = Uuid::from_u128(1);
const OTRA_FICHA: Uuid = Uuid::from_u128(2);
const MIA: Uuid = Uuid::from_u128(10);
const AJENA: Uuid = Uuid::from_u128(11);
const HOY: i32 = 20_000;
/// Las 11:00.
const AHORA: u16 = 660;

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
        (self.hoy(zona_horaria), AHORA)
    }
    fn hoy(&self, _: &str) -> Fecha {
        Fecha::desde_dias(HOY)
    }
}

struct Accesos(Rol);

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
        Ok(Some(BarberiaDeUsuario {
            id: barberia,
            slug: "el-corte".into(),
            nombre: "El Corte".into(),
            zona_horaria: "America/Bogota".into(),
            moneda: "COP".into(),
            paga_hasta: Fecha::desde_dias(HOY),
            suspendida: false,
            rol: self.0,
        }))
    }
}

fn cita(id: Uuid, barbero: Uuid, minuto: u16, estado: EstadoCita) -> CitaAgenda {
    CitaAgenda {
        id,
        barbero_id: barbero,
        fecha: Fecha::desde_dias(HOY),
        minuto,
        duracion_min: 30,
        nombre: "Camila".into(),
        apellido: "Rojas".into(),
        servicio: "Corte".into(),
        precio: 20_000,
        nota: String::new(),
        estado,
        celular: Some("+573000000000".into()),
        cancelada_por: None,
    }
}

struct Repo {
    permisos: PermisosBarbero,
    citas: Vec<CitaAgenda>,
    resultado: Resultado,
    cambios: Mutex<u32>,
}

impl Default for Repo {
    fn default() -> Self {
        Self {
            permisos: PermisosBarbero::default(),
            citas: vec![
                cita(MIA, MI_FICHA, 720, EstadoCita::Reservada),
                cita(AJENA, OTRA_FICHA, 540, EstadoCita::Completada),
                cita(Uuid::from_u128(12), OTRA_FICHA, 600, EstadoCita::Cancelada),
                cita(Uuid::from_u128(13), OTRA_FICHA, 630, EstadoCita::Reservada),
            ],
            resultado: Resultado::Hecho,
            cambios: Mutex::new(0),
        }
    }
}

#[async_trait]
impl RepositorioAgenda for Repo {
    async fn yo(&self, m: &Miembro) -> Result<Option<(Uuid, PermisosBarbero)>, ErrorRepositorio> {
        Ok((m.rol == Rol::Barbero).then_some((MI_FICHA, self.permisos)))
    }
    async fn columnas(&self, _: &Miembro, _: Fecha) -> Result<Vec<Columna>, ErrorRepositorio> {
        Ok([MI_FICHA, OTRA_FICHA]
            .map(|id| Columna {
                id,
                nombre: "B".into(),
                color: 0,
                turnos: vec![(540, 1140)],
            })
            .to_vec())
    }
    async fn citas(&self, _: &Miembro, _: Fecha) -> Result<Vec<CitaAgenda>, ErrorRepositorio> {
        Ok(self.citas.clone())
    }
    async fn solicitudes(&self, _: &Miembro) -> Result<Vec<CitaAgenda>, ErrorRepositorio> {
        Ok(self
            .citas
            .iter()
            .filter(|c| c.estado == EstadoCita::Reservada)
            .cloned()
            .collect())
    }
    async fn cita(&self, _: &Miembro, id: Uuid) -> Result<Option<CitaAgenda>, ErrorRepositorio> {
        Ok(self.citas.iter().find(|c| c.id == id).cloned())
    }
    async fn cambiar_estado(
        &self,
        _: &Miembro,
        _: &OrdenCambio,
    ) -> Result<Resultado, ErrorRepositorio> {
        *self.cambios.lock().unwrap() += 1;
        Ok(self.resultado)
    }
    async fn permisos_de(
        &self,
        _: &Miembro,
        barbero: Uuid,
    ) -> Result<Option<PermisosBarbero>, ErrorRepositorio> {
        Ok((barbero == MI_FICHA).then_some(self.permisos))
    }
    async fn guardar_permisos(
        &self,
        _: &Miembro,
        barbero: Uuid,
        _: PermisosBarbero,
    ) -> Result<bool, ErrorRepositorio> {
        Ok(barbero == MI_FICHA)
    }
    async fn senal(&self, _: &Miembro) -> Result<Uuid, ErrorRepositorio> {
        Ok(Uuid::from_u128(7))
    }
}

fn casos(rol: Rol, repo: Repo) -> (Agenda, Arc<Repo>) {
    let identidades = Arc::new(Identidades::new(
        Arc::new(Verificador),
        Arc::new(Accesos(rol)),
        Arc::new(RelojFijo),
    ));
    let repo = Arc::new(repo);
    (Agenda::new(identidades, repo.clone()), repo)
}

fn con(permisos: PermisosBarbero) -> Repo {
    Repo {
        permisos,
        ..Repo::default()
    }
}

const CONFIRMAR: PermisosBarbero = PermisosBarbero {
    confirmar: true,
    ver_celular: false,
    agendar: false,
};

fn orden(cita: Uuid, visto: EstadoCita, hacia: EstadoCita) -> OrdenCambio {
    OrdenCambio {
        cita,
        visto,
        hacia,
        clave: Uuid::from_u128(500),
    }
}

const B: Uuid = Uuid::from_u128(100);

#[tokio::test]
async fn el_dueno_ve_todo_con_ingresos_y_celular() {
    let (agenda, _) = casos(Rol::Dueno, Repo::default());
    let dia = agenda.dia("t", B, None).await.unwrap();
    assert_eq!(dia.fecha, Fecha::desde_dias(HOY));
    assert_eq!((dia.barberos.len(), dia.citas.len()), (2, 4));
    assert_eq!(dia.resumen.citas, 3, "la cancelada no cuenta");
    assert_eq!(dia.resumen.por_confirmar, 2);
    assert_eq!(dia.resumen.atendidas, 1);
    assert_eq!(dia.resumen.ingresos, Some(20_000));
    assert!(dia.citas.iter().all(|c| c.celular.is_some()));
}

#[tokio::test]
async fn el_barbero_ve_solo_lo_suyo_sin_ingresos_ni_celular() {
    let (agenda, _) = casos(Rol::Barbero, Repo::default());
    let dia = agenda.dia("t", B, None).await.unwrap();
    assert_eq!((dia.barberos.len(), dia.citas.len()), (1, 1));
    assert_eq!(dia.citas[0].id, MIA);
    assert_eq!(dia.resumen.ingresos, None);
    assert_eq!(dia.citas[0].celular, None);
}

#[tokio::test]
async fn con_el_permiso_ve_el_celular() {
    let ver = PermisosBarbero {
        confirmar: false,
        ver_celular: true,
        agendar: false,
    };
    let (agenda, _) = casos(Rol::Barbero, con(ver));
    let dia = agenda.dia("t", B, None).await.unwrap();
    assert!(dia.citas[0].celular.is_some());
}

#[tokio::test]
async fn el_dueno_agenda_y_el_barbero_segun_lo_guardado() {
    let (dueno, _) = casos(Rol::Dueno, Repo::default());
    assert!(dueno.dia("t", B, None).await.unwrap().permisos.agendar);
    for agendar in [false, true] {
        let permisos = PermisosBarbero {
            agendar,
            ..PermisosBarbero::default()
        };
        let (agenda, _) = casos(Rol::Barbero, con(permisos));
        let dia = agenda.dia("t", B, None).await.unwrap();
        assert_eq!(dia.permisos.agendar, agendar);
    }
}

#[tokio::test]
async fn las_solicitudes_son_las_que_faltan_por_pasar() {
    let (agenda, _) = casos(Rol::Dueno, Repo::default());
    let lista = agenda.solicitudes("t", B).await.unwrap();
    // La de las 10:30 ya pasó.
    assert_eq!(lista.iter().map(|c| c.id).collect::<Vec<_>>(), [MIA]);
}

#[tokio::test]
async fn las_solicitudes_del_barbero_piden_permiso() {
    let (sin, _) = casos(Rol::Barbero, Repo::default());
    assert!(matches!(
        sin.solicitudes("t", B).await,
        Err(ErrorAcceso::SinPermiso)
    ));
    let (agenda, _) = casos(Rol::Barbero, con(CONFIRMAR));
    let lista = agenda.solicitudes("t", B).await.unwrap();
    assert_eq!(lista.len(), 1);
    assert_eq!(lista[0].celular, None);
}

#[tokio::test]
async fn confirmar_pide_permiso_al_barbero() {
    let (agenda, repo) = casos(Rol::Barbero, Repo::default());
    let confirmar = orden(MIA, EstadoCita::Reservada, EstadoCita::Confirmada);
    assert!(matches!(
        agenda.cambiar("t", B, confirmar).await,
        Err(ErrorAcceso::SinPermiso)
    ));
    assert_eq!(*repo.cambios.lock().unwrap(), 0);

    let (agenda, _) = casos(Rol::Barbero, con(CONFIRMAR));
    let cita = agenda.cambiar("t", B, confirmar).await.unwrap();
    assert_eq!(cita.celular, None);
}

#[tokio::test]
async fn una_cita_ajena_no_existe_para_el_barbero() {
    let (agenda, repo) = casos(Rol::Barbero, con(CONFIRMAR));
    let ajena = orden(AJENA, EstadoCita::Completada, EstadoCita::Confirmada);
    assert!(matches!(
        agenda.cambiar("t", B, ajena).await,
        Err(ErrorAcceso::NoEncontrada)
    ));
    assert_eq!(*repo.cambios.lock().unwrap(), 0);
}

#[tokio::test]
async fn antes_de_la_hora_no_se_marca_la_asistencia() {
    let (agenda, _) = casos(Rol::Dueno, Repo::default());
    let temprano = orden(MIA, EstadoCita::Reservada, EstadoCita::Completada);
    assert!(matches!(
        agenda.cambiar("t", B, temprano).await,
        Err(ErrorAcceso::CitaCambio)
    ));
}

#[tokio::test]
async fn el_resultado_del_repositorio_se_traduce() {
    let confirmar = orden(MIA, EstadoCita::Reservada, EstadoCita::Confirmada);
    for (resultado, esperado) in [
        (Resultado::Hecho, None),
        (Resultado::Repetido, None),
        (Resultado::CambioAntes, Some("esa cita ya cambió")),
        (Resultado::FranjaOcupada, Some("alguien tomó esa hora")),
    ] {
        let (agenda, _) = casos(
            Rol::Dueno,
            Repo {
                resultado,
                ..Repo::default()
            },
        );
        let fallo = agenda.cambiar("t", B, confirmar).await.err();
        assert_eq!(
            fallo.map(|e| e.to_string()).as_deref(),
            esperado,
            "{resultado:?}"
        );
    }
}

#[tokio::test]
async fn los_permisos_los_maneja_solo_el_dueno() {
    let (barbero, _) = casos(Rol::Barbero, Repo::default());
    assert!(matches!(
        barbero.guardar_permisos("t", B, MI_FICHA, CONFIRMAR).await,
        Err(ErrorAcceso::SinPermiso)
    ));
    assert!(matches!(
        barbero.permisos("t", B, MI_FICHA).await,
        Err(ErrorAcceso::SinPermiso)
    ));
    let (dueno, _) = casos(Rol::Dueno, Repo::default());
    assert_eq!(
        dueno
            .guardar_permisos("t", B, MI_FICHA, CONFIRMAR)
            .await
            .unwrap(),
        CONFIRMAR
    );
    // Sin acceso no hay a quién dárselos.
    assert!(matches!(
        dueno.guardar_permisos("t", B, OTRA_FICHA, CONFIRMAR).await,
        Err(ErrorAcceso::NoEncontrada)
    ));
}

#[derive(Default)]
struct Avisos(Mutex<Vec<Uuid>>);

#[async_trait]
impl SenalDeCambios for Avisos {
    async fn avisar(&self, senal: Uuid) {
        self.0.lock().unwrap().push(senal);
    }
}

#[tokio::test]
async fn solo_avisa_de_lo_que_quedo_guardado() {
    let confirmar = orden(MIA, EstadoCita::Reservada, EstadoCita::Confirmada);
    for (resultado, avisos) in [
        (Resultado::Hecho, 1),
        (Resultado::Repetido, 1),
        (Resultado::CambioAntes, 0),
        (Resultado::FranjaOcupada, 0),
    ] {
        let (agenda, _) = casos(
            Rol::Dueno,
            Repo {
                resultado,
                ..Repo::default()
            },
        );
        let oidos = Arc::new(Avisos::default());
        let _ = agenda
            .con_senal(oidos.clone())
            .cambiar("t", B, confirmar)
            .await;
        assert_eq!(
            *oidos.0.lock().unwrap(),
            vec![Uuid::from_u128(7); avisos],
            "{resultado:?}"
        );
    }
}
