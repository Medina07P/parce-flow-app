//! Casos de uso de la agenda con repositorios en memoria.

use std::sync::{Arc, Mutex};

use application::*;
use async_trait::async_trait;
use domain::{EstadoCita, EstadoPermiso, Fecha, Medio, Periodo, PermisosBarbero, Rol};
use uuid::Uuid;

const MI_FICHA: Uuid = Uuid::from_u128(1);
const OTRA_FICHA: Uuid = Uuid::from_u128(2);
const MIA: Uuid = Uuid::from_u128(10);
const AJENA: Uuid = Uuid::from_u128(11);
const HOY: i32 = 20_000;
const PERMISO: Uuid = Uuid::from_u128(300);
const MANANA: Uuid = Uuid::from_u128(14);
/// Las 11:00.
const AHORA: u16 = 660;
const SERVICIO: Uuid = Uuid::from_u128(200);
const OTRO_SERVICIO: Uuid = Uuid::from_u128(201);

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
            en_prueba: false,
            pidio_premium: false,
            rol: self.0,
        }))
    }
}

fn cita(id: Uuid, barbero: Uuid, minuto: u16, estado: EstadoCita) -> CitaAgenda {
    CitaAgenda {
        id,
        barbero_id: barbero,
        servicio_id: SERVICIO,
        fecha: Fecha::desde_dias(HOY),
        minuto,
        duracion_min: 30,
        ocupa_min: 30,
        nombre: "Camila".into(),
        apellido: "Rojas".into(),
        servicio: "Corte".into(),
        servicios: vec![ServicioDeCita {
            id: SERVICIO,
            nombre: "Corte".into(),
            duracion_min: 30,
            precio: 20_000,
        }],
        precio: 20_000,
        nota: String::new(),
        estado,
        celular: Some("+573000000000".into()),
        cancelada_por: None,
        en_permiso: false,
        asiste: false,
        estrellas: None,
        en_caja: false,
        medio_pago: None,
        codigo: None,
        inasistencias: 0,
    }
}

struct Repo {
    permisos: PermisosBarbero,
    citas: Vec<CitaAgenda>,
    resultado: Resultado,
    cambios: Mutex<u32>,
    oferta: Option<(u16, i64)>,
    /// La cita que ya existe con la clave que llega.
    previa: Option<Uuid>,
    alta: AltaPanel,
    creadas: Mutex<Vec<NuevaCitaPanel>>,
    movidas: Mutex<Vec<Movida>>,
    /// Permisos aprobados de ese día, en todas las columnas.
    bloqueos: Vec<(u16, u16)>,
    /// El permiso que se consulta.
    permiso: Option<(Option<Uuid>, Periodo, EstadoPermiso)>,
    /// Los celulares por los que se preguntó.
    consultados: Mutex<Vec<String>>,
    /// El texto y los dígitos de cada búsqueda.
    buscados: Mutex<Vec<(String, String)>>,
    /// Lo que cada cambio dejó ocupando la cita.
    ocupa: Mutex<Vec<Option<u16>>>,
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
            oferta: Some((45, 30_000)),
            previa: None,
            alta: AltaPanel::Creada(MIA),
            creadas: Mutex::default(),
            movidas: Mutex::default(),
            bloqueos: Vec::new(),
            permiso: None,
            consultados: Mutex::default(),
            buscados: Mutex::default(),
            ocupa: Mutex::default(),
        }
    }
}

#[async_trait]
impl RepositorioAgenda for Repo {
    async fn espera(&self, _: &Miembro, _: Fecha) -> Result<Vec<EnEspera>, ErrorRepositorio> {
        Ok(Vec::new())
    }
    async fn quitar_espera(&self, _: &Miembro, _: Uuid) -> Result<bool, ErrorRepositorio> {
        Ok(false)
    }
    async fn caja_activa(&self, _: &Miembro) -> Result<bool, ErrorRepositorio> {
        Ok(true)
    }
    async fn anotar_pago(
        &self,
        _: &Miembro,
        _: Uuid,
        _: Medio,
    ) -> Result<Resultado, ErrorRepositorio> {
        Ok(Resultado::Hecho)
    }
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
                descanso: None,
                permisos: self.bloqueos.clone(),
            })
            .to_vec())
    }
    async fn citas(&self, _: &Miembro, _: Fecha) -> Result<Vec<CitaAgenda>, ErrorRepositorio> {
        Ok(self.citas.clone())
    }
    async fn permiso(
        &self,
        _: &Miembro,
        id: Uuid,
    ) -> Result<Option<(Option<Uuid>, Periodo, EstadoPermiso)>, ErrorRepositorio> {
        Ok((id == PERMISO).then_some(self.permiso).flatten())
    }
    async fn citas_entre(
        &self,
        _: &Miembro,
        desde: Fecha,
        hasta: Fecha,
    ) -> Result<Vec<CitaAgenda>, ErrorRepositorio> {
        Ok(self
            .citas
            .iter()
            .filter(|c| desde <= c.fecha && c.fecha <= hasta)
            .cloned()
            .collect())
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
        orden: &OrdenCambio,
    ) -> Result<Resultado, ErrorRepositorio> {
        self.ocupa.lock().unwrap().push(orden.ocupa);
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
    async fn oferta(
        &self,
        _: &Miembro,
        _: Uuid,
        servicios: &[Uuid],
    ) -> Result<Option<Vec<LineaServicio>>, ErrorRepositorio> {
        Ok(self.oferta.map(|(duracion_min, precio)| {
            servicios
                .iter()
                .map(|&servicio| LineaServicio {
                    servicio,
                    duracion_min,
                    precio,
                })
                .collect()
        }))
    }
    async fn por_clave(
        &self,
        m: &Miembro,
        _: Uuid,
    ) -> Result<Option<CitaAgenda>, ErrorRepositorio> {
        match self.previa {
            Some(id) => self.cita(m, id).await,
            None => Ok(None),
        }
    }
    async fn agendar(
        &self,
        _: &Miembro,
        nueva: &NuevaCitaPanel,
    ) -> Result<AltaPanel, ErrorRepositorio> {
        self.creadas.lock().unwrap().push(nueva.clone());
        Ok(self.alta)
    }
    async fn buscar_clientes(
        &self,
        _: &Miembro,
        texto: &str,
        digitos: &str,
    ) -> Result<Vec<ClienteSugerido>, ErrorRepositorio> {
        self.buscados
            .lock()
            .unwrap()
            .push((texto.to_owned(), digitos.to_owned()));
        Ok(vec![ClienteSugerido {
            id: Uuid::from_u128(400),
            nombre: "Camila".into(),
            apellido: "Rojas".into(),
            celular: "+573000000000".into(),
        }])
    }

    async fn faltas_de_celular(&self, _: &Miembro, celular: &str) -> Result<u32, ErrorRepositorio> {
        self.consultados.lock().unwrap().push(celular.to_owned());
        Ok(2)
    }
    async fn mover(&self, _: &Miembro, movida: &Movida) -> Result<Resultado, ErrorRepositorio> {
        self.movidas.lock().unwrap().push(movida.clone());
        Ok(self.resultado)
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
        hace_min: 0,
        ocupa: None,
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
async fn con_permiso_en_la_columna_solo_las_que_faltan_quedan_en_el() {
    let repo = Repo {
        bloqueos: vec![(0, 1440)],
        ..Repo::default()
    };
    let (agenda, _) = casos(Rol::Dueno, repo);
    let dia = agenda.dia("t", B, None).await.unwrap();
    let dentro: Vec<Uuid> = dia
        .citas
        .iter()
        .filter(|c| c.en_permiso)
        .map(|c| c.id)
        .collect();
    // La completada, la cancelada y la de las 10:30, que ya empezó, no.
    assert_eq!(dentro, [MIA]);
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
async fn al_marcar_la_asistencia_se_libera_lo_que_sobro() {
    // La cita empezó a las 10:45 y son las 11:00.
    let repo = || Repo {
        citas: vec![cita(MIA, MI_FICHA, 645, EstadoCita::Confirmada)],
        ..Repo::default()
    };
    for (hacia, hace_min, esperado) in [
        (EstadoCita::Completada, 0, Some(15)),
        (EstadoCita::NoAsistio, 5, Some(10)),
        (EstadoCita::Cancelada, 0, None),
    ] {
        let (agenda, repo) = casos(Rol::Dueno, repo());
        let marcar = OrdenCambio {
            hace_min,
            ..orden(MIA, EstadoCita::Confirmada, hacia)
        };
        agenda.cambiar("t", B, marcar).await.unwrap();
        assert_eq!(*repo.ocupa.lock().unwrap(), [esperado], "{hacia:?}");
    }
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

const AGENDAR: PermisosBarbero = PermisosBarbero {
    confirmar: false,
    ver_celular: false,
    agendar: true,
};

/// A las 12:00 de hoy, dentro del turno de 9 a 19.
fn turno(barbero: Uuid) -> Turno {
    Turno {
        barbero,
        servicios: vec![SERVICIO],
        fecha: Fecha::desde_dias(HOY),
        minuto: 720,
        fuera_de_horario: false,
    }
}

fn pedido(barbero: Uuid) -> PedidoCita {
    PedidoCita {
        clave: Uuid::from_u128(600),
        turno: turno(barbero),
        nombre: " Julián ".into(),
        apellido: "  ".into(),
        celular: String::new(),
        autoriza: false,
        nota: String::new(),
        sin_conexion: false,
    }
}

fn mudanza(turno: Turno) -> PedidoMover {
    PedidoMover {
        clave: Uuid::from_u128(601),
        cita: MIA,
        turno,
        solo_uno: false,
        visto: Visto {
            estado: EstadoCita::Reservada,
            barbero: MI_FICHA,
            fecha: Fecha::desde_dias(HOY),
            minuto: 720,
        },
    }
}

fn dato(error: ErrorAcceso) -> &'static str {
    match error {
        ErrorAcceso::DatoNoValido(campo) => campo,
        otro => panic!("{otro}"),
    }
}

#[tokio::test]
async fn crear_pide_el_permiso_y_solo_en_su_agenda() {
    for (permisos, barbero) in [(CONFIRMAR, MI_FICHA), (AGENDAR, OTRA_FICHA)] {
        let (agenda, repo) = casos(Rol::Barbero, con(permisos));
        assert!(matches!(
            agenda.crear("t", B, pedido(barbero)).await,
            Err(ErrorAcceso::SinPermiso)
        ));
        assert!(repo.creadas.lock().unwrap().is_empty());
    }
    let (agenda, _) = casos(Rol::Barbero, con(AGENDAR));
    let cita = agenda.crear("t", B, pedido(MI_FICHA)).await.unwrap();
    assert_eq!(cita.celular, None);
    let (dueno, _) = casos(Rol::Dueno, Repo::default());
    assert!(dueno.crear("t", B, pedido(OTRA_FICHA)).await.is_ok());
}

#[tokio::test]
async fn repetir_un_alta_devuelve_la_misma_cita() {
    let repo = Repo {
        previa: Some(MIA),
        ..con(AGENDAR)
    };
    let (agenda, repo) = casos(Rol::Barbero, repo);
    // Aunque ahora el pedido no pasaría la revisión.
    let tarde = PedidoCita {
        nombre: String::new(),
        ..pedido(MI_FICHA)
    };
    let cita = agenda.crear("t", B, tarde).await.unwrap();
    assert_eq!((cita.id, cita.celular), (MIA, None));
    assert!(repo.creadas.lock().unwrap().is_empty());
}

#[tokio::test]
async fn crear_revisa_cada_dato() {
    let hoy = Fecha::desde_dias(HOY);
    let base = || pedido(MI_FICHA);
    let en = |fecha, minuto| PedidoCita {
        turno: Turno {
            fecha,
            minuto,
            ..turno(MI_FICHA)
        },
        ..base()
    };
    let casos_malos = [
        (en(hoy.mas_dias(-1), 720), "fecha"),
        (en(hoy.mas_dias(366), 720), "fecha"),
        (
            PedidoCita {
                nombre: "  ".into(),
                ..base()
            },
            "nombre",
        ),
        (
            PedidoCita {
                apellido: "a".repeat(81),
                ..base()
            },
            "apellido",
        ),
        (
            PedidoCita {
                nota: "a".repeat(201),
                ..base()
            },
            "nota",
        ),
        (
            PedidoCita {
                celular: "123".into(),
                autoriza: true,
                ..base()
            },
            "celular",
        ),
        (
            PedidoCita {
                celular: "300 000 0000".into(),
                ..base()
            },
            "autorizacion",
        ),
        (en(hoy, 723), "hora"),
        (en(hoy, 1420), "hora"),
    ];
    for (malo, campo) in casos_malos {
        let (agenda, repo) = casos(Rol::Dueno, Repo::default());
        assert_eq!(dato(agenda.crear("t", B, malo).await.unwrap_err()), campo);
        assert!(repo.creadas.lock().unwrap().is_empty(), "{campo}");
    }
    let sin_oferta = Repo {
        oferta: None,
        ..Repo::default()
    };
    let (agenda, _) = casos(Rol::Dueno, sin_oferta);
    assert_eq!(
        dato(agenda.crear("t", B, base()).await.unwrap_err()),
        "servicio"
    );
}

#[tokio::test]
async fn se_guarda_lo_del_catalogo_y_lo_escrito_ya_limpio() {
    let (agenda, repo) = casos(Rol::Dueno, Repo::default());
    agenda.crear("t", B, pedido(MI_FICHA)).await.unwrap();
    let con_celular = PedidoCita {
        celular: "300 000 0000".into(),
        autoriza: true,
        ..pedido(MI_FICHA)
    };
    agenda.crear("t", B, con_celular).await.unwrap();
    let creadas = repo.creadas.lock().unwrap();
    let primera = &creadas[0];
    assert_eq!(
        (primera.nombre.as_str(), primera.apellido.as_str()),
        ("Julián", "")
    );
    assert_eq!(primera.celular, None);
    assert_eq!((primera.duracion_min, primera.precio), (45, 30_000));
    assert_eq!(creadas[1].celular.as_deref(), Some("+573000000000"));
}

#[tokio::test]
async fn fuera_del_horario_solo_con_la_advertencia_aceptada() {
    let temprano = |fuera_de_horario| PedidoCita {
        turno: Turno {
            minuto: 480,
            fuera_de_horario,
            ..turno(MI_FICHA)
        },
        ..pedido(MI_FICHA)
    };
    let (agenda, repo) = casos(Rol::Dueno, Repo::default());
    assert!(matches!(
        agenda.crear("t", B, temprano(false)).await,
        Err(ErrorAcceso::FueraDeHorario)
    ));
    assert!(repo.creadas.lock().unwrap().is_empty());
    assert!(agenda.crear("t", B, temprano(true)).await.is_ok());
}

#[tokio::test]
async fn crear_avisa_solo_si_quedo() {
    for (alta, avisos) in [(AltaPanel::Creada(MIA), 1), (AltaPanel::FranjaOcupada, 0)] {
        let repo = Repo {
            alta,
            ..Repo::default()
        };
        let (agenda, _) = casos(Rol::Dueno, repo);
        let oidos = Arc::new(Avisos::default());
        let resultado = agenda
            .con_senal(oidos.clone())
            .crear("t", B, pedido(MI_FICHA))
            .await;
        assert_eq!(oidos.0.lock().unwrap().len(), avisos);
        assert_eq!(
            matches!(resultado, Err(ErrorAcceso::FranjaOcupada)),
            alta == AltaPanel::FranjaOcupada
        );
    }
}

#[tokio::test]
async fn mover_pide_permiso_y_no_reasigna_el_barbero() {
    let (sin, _) = casos(Rol::Barbero, con(CONFIRMAR));
    assert!(matches!(
        sin.mover("t", B, mudanza(turno(MI_FICHA))).await,
        Err(ErrorAcceso::SinPermiso)
    ));
    let (agenda, repo) = casos(Rol::Barbero, con(AGENDAR));
    let ajena = PedidoMover {
        cita: AJENA,
        ..mudanza(turno(MI_FICHA))
    };
    assert!(matches!(
        agenda.mover("t", B, ajena).await,
        Err(ErrorAcceso::NoEncontrada)
    ));
    assert!(matches!(
        agenda.mover("t", B, mudanza(turno(OTRA_FICHA))).await,
        Err(ErrorAcceso::SinPermiso)
    ));
    assert!(repo.movidas.lock().unwrap().is_empty());
    let cita = agenda
        .mover("t", B, mudanza(turno(MI_FICHA)))
        .await
        .unwrap();
    assert_eq!(cita.celular, None);
}

#[tokio::test]
async fn mover_revisa_estado_fecha_hora_y_horario() {
    let hoy = Fecha::desde_dias(HOY);
    let (agenda, repo) = casos(Rol::Dueno, Repo::default());
    let mut cancelada = mudanza(turno(MI_FICHA));
    cancelada.visto.estado = EstadoCita::Cancelada;
    assert!(matches!(
        agenda.mover("t", B, cancelada).await,
        Err(ErrorAcceso::CitaCambio)
    ));
    for (fecha, minuto, campo) in [(hoy.mas_dias(-1), 720, "fecha"), (hoy, 723, "hora")] {
        let malo = mudanza(Turno {
            fecha,
            minuto,
            ..turno(MI_FICHA)
        });
        assert_eq!(dato(agenda.mover("t", B, malo).await.unwrap_err()), campo);
    }
    let temprano = mudanza(Turno {
        minuto: 480,
        ..turno(MI_FICHA)
    });
    assert!(matches!(
        agenda.mover("t", B, temprano).await,
        Err(ErrorAcceso::FueraDeHorario)
    ));
    assert!(repo.movidas.lock().unwrap().is_empty());
}

#[tokio::test]
async fn al_mover_el_precio_solo_cambia_con_el_servicio() {
    let (agenda, repo) = casos(Rol::Dueno, Repo::default());
    agenda
        .mover("t", B, mudanza(turno(MI_FICHA)))
        .await
        .unwrap();
    let otro = mudanza(Turno {
        servicios: vec![OTRO_SERVICIO],
        ..turno(MI_FICHA)
    });
    agenda.mover("t", B, otro).await.unwrap();
    let movidas = repo.movidas.lock().unwrap();
    assert_eq!((movidas[0].duracion_min, movidas[0].precio), (30, 20_000));
    assert_eq!((movidas[1].duracion_min, movidas[1].precio), (45, 30_000));
}

#[tokio::test]
async fn al_mover_el_barbero_tiene_que_hacer_el_servicio() {
    let sin_oferta = || Repo {
        oferta: None,
        ..Repo::default()
    };
    // Sin cambiar de servicio ni de barbero, no importa que ya no esté en el catálogo.
    let (agenda, _) = casos(Rol::Dueno, sin_oferta());
    assert!(agenda.mover("t", B, mudanza(turno(MI_FICHA))).await.is_ok());
    for cambiado in [
        turno(OTRA_FICHA),
        Turno {
            servicios: vec![OTRO_SERVICIO],
            ..turno(MI_FICHA)
        },
    ] {
        let (agenda, _) = casos(Rol::Dueno, sin_oferta());
        let fallo = agenda.mover("t", B, mudanza(cambiado)).await.unwrap_err();
        assert_eq!(dato(fallo), "servicio");
    }
}

#[tokio::test]
async fn mover_traduce_el_resultado_y_avisa() {
    for (resultado, esperado, avisos) in [
        (Resultado::Hecho, None, 1),
        (Resultado::Repetido, None, 1),
        (Resultado::CambioAntes, Some("esa cita ya cambió"), 0),
        (Resultado::FranjaOcupada, Some("alguien tomó esa hora"), 0),
    ] {
        let repo = Repo {
            resultado,
            ..Repo::default()
        };
        let (agenda, _) = casos(Rol::Dueno, repo);
        let oidos = Arc::new(Avisos::default());
        let fallo = agenda
            .con_senal(oidos.clone())
            .mover("t", B, mudanza(turno(MI_FICHA)))
            .await
            .err();
        assert_eq!(fallo.map(|e| e.to_string()).as_deref(), esperado);
        assert_eq!(oidos.0.lock().unwrap().len(), avisos, "{resultado:?}");
    }
}

/// Un permiso de hoy y mañana; a las citas de siempre se suma una de Mateo para mañana.
fn con_permiso(barbero: Option<Uuid>, estado: EstadoPermiso) -> Repo {
    let periodo = Periodo {
        desde: Fecha::desde_dias(HOY),
        hasta: Fecha::desde_dias(HOY + 1),
        horas: None,
    };
    let mut repo = Repo {
        permiso: Some((barbero, periodo, estado)),
        ..Repo::default()
    };
    repo.citas.push(CitaAgenda {
        fecha: Fecha::desde_dias(HOY + 1),
        ..cita(MANANA, OTRA_FICHA, 540, EstadoCita::Confirmada)
    });
    repo
}

async fn afectadas(repo: Repo) -> Vec<CitaAgenda> {
    let (agenda, _) = casos(Rol::Dueno, repo);
    agenda.afectadas("t", B, PERMISO).await.unwrap()
}

#[tokio::test]
async fn las_afectadas_son_las_que_faltan_de_ese_barbero() {
    let suyas = afectadas(con_permiso(Some(MI_FICHA), EstadoPermiso::Aprobado)).await;
    assert_eq!(suyas.iter().map(|c| c.id).collect::<Vec<_>>(), [MIA]);
    assert!(suyas[0].en_permiso);
    assert!(suyas[0].celular.is_some());
}

#[tokio::test]
async fn un_permiso_de_toda_la_barberia_trae_las_de_todos_los_dias() {
    let todas = afectadas(con_permiso(None, EstadoPermiso::Aprobado)).await;
    assert_eq!(
        todas.iter().map(|c| c.id).collect::<Vec<_>>(),
        [MIA, MANANA]
    );
}

#[tokio::test]
async fn sin_aprobar_no_afecta_ninguna() {
    for estado in [
        EstadoPermiso::Pendiente,
        EstadoPermiso::Rechazado,
        EstadoPermiso::Anulado,
    ] {
        assert!(afectadas(con_permiso(None, estado)).await.is_empty());
    }
}

#[tokio::test]
async fn solo_el_dueno_las_pide_y_el_permiso_tiene_que_existir() {
    let repo = con_permiso(Some(MI_FICHA), EstadoPermiso::Aprobado);
    let (agenda, _) = casos(Rol::Barbero, repo);
    let error = agenda.afectadas("t", B, PERMISO).await.unwrap_err();
    assert!(matches!(error, ErrorAcceso::SinPermiso), "{error:?}");

    let (agenda, _) = casos(Rol::Dueno, Repo::default());
    let error = agenda.afectadas("t", B, PERMISO).await.unwrap_err();
    assert!(matches!(error, ErrorAcceso::NoEncontrada), "{error:?}");
}

struct Firma;

impl FirmaDeEnlaces for Firma {
    fn codigo(&self, _: Uuid, cita: Uuid) -> String {
        format!("codigo-{cita}")
    }
    fn leer(&self, _: &str) -> Option<(Uuid, Uuid)> {
        None
    }
}

#[tokio::test]
async fn el_codigo_del_enlace_va_solo_con_el_celular() {
    const TOKEN: &str = "t";
    const BARBERIA: Uuid = Uuid::from_u128(500);
    let (agenda, _) = casos(Rol::Dueno, Repo::default());
    let agenda = agenda.con_enlaces(Arc::new(Firma));
    let dia = agenda.dia(TOKEN, BARBERIA, None).await.unwrap();
    assert_eq!(dia.citas[0].codigo, Some(format!("codigo-{MIA}")));

    let (agenda, _) = casos(Rol::Barbero, con(PermisosBarbero::default()));
    let agenda = agenda.con_enlaces(Arc::new(Firma));
    let dia = agenda.dia(TOKEN, BARBERIA, None).await.unwrap();
    assert!(
        dia.citas
            .iter()
            .all(|c| c.codigo.is_none() && c.celular.is_none())
    );
}

#[tokio::test]
async fn una_atendida_sin_celular_lleva_el_codigo_para_calificar() {
    let mut atendida = cita(MIA, MI_FICHA, 540, EstadoCita::Completada);
    atendida.celular = None;
    let mut pendiente = cita(Uuid::from_u128(99), MI_FICHA, 600, EstadoCita::Confirmada);
    pendiente.celular = None;
    let repo = Repo {
        citas: vec![atendida, pendiente],
        ..Repo::default()
    };
    let (agenda, _) = casos(Rol::Dueno, repo);
    let agenda = agenda.con_enlaces(Arc::new(Firma));
    let dia = agenda.dia("t", Uuid::from_u128(500), None).await.unwrap();
    assert_eq!(dia.citas[0].codigo, Some(format!("codigo-{MIA}")));
    assert_eq!(dia.citas[1].codigo, None);
}

#[derive(Default)]
struct Cambiadas(Mutex<Vec<(Uuid, CambioDeCita)>>);

#[async_trait]
impl AvisosDeCambios for Cambiadas {
    async fn cambio(&self, _: Uuid, cita: Uuid, cambio: CambioDeCita) {
        self.0.lock().unwrap().push((cita, cambio));
    }
}

fn con_resultado(resultado: Resultado) -> (Agenda, Arc<Cambiadas>) {
    let (agenda, _) = casos(
        Rol::Dueno,
        Repo {
            resultado,
            ..Repo::default()
        },
    );
    let oidas = Arc::new(Cambiadas::default());
    (agenda.con_avisos(oidas.clone()), oidas)
}

#[tokio::test]
async fn al_cliente_se_le_avisa_solo_la_cancelacion_recien_hecha() {
    let cancelar = orden(MIA, EstadoCita::Reservada, EstadoCita::Cancelada);
    let confirmar = orden(MIA, EstadoCita::Reservada, EstadoCita::Confirmada);
    for (orden, resultado, esperados) in [
        (
            cancelar,
            Resultado::Hecho,
            vec![(MIA, CambioDeCita::Cancelada)],
        ),
        (cancelar, Resultado::Repetido, vec![]),
        (cancelar, Resultado::CambioAntes, vec![]),
        (confirmar, Resultado::Hecho, vec![]),
    ] {
        let (agenda, oidas) = con_resultado(resultado);
        let _ = agenda.cambiar("t", B, orden).await;
        assert_eq!(*oidas.0.lock().unwrap(), esperados, "{resultado:?}");
    }
}

#[tokio::test]
async fn al_cliente_se_le_avisa_solo_si_cambio_la_hora_o_el_dia() {
    let igual = turno(MI_FICHA);
    let mas_tarde = Turno {
        minuto: 780,
        ..igual.clone()
    };
    let manana = Turno {
        fecha: Fecha::desde_dias(HOY + 1),
        ..igual.clone()
    };
    let otro_barbero = turno(OTRA_FICHA);
    let aviso = vec![(MIA, CambioDeCita::Movida)];
    for (turno, resultado, esperados) in [
        (mas_tarde.clone(), Resultado::Hecho, aviso.clone()),
        (manana, Resultado::Hecho, aviso.clone()),
        (mas_tarde, Resultado::Repetido, vec![]),
        (igual, Resultado::Hecho, vec![]),
        (otro_barbero, Resultado::Hecho, vec![]),
    ] {
        let (agenda, oidas) = con_resultado(resultado);
        agenda.mover("t", B, mudanza(turno.clone())).await.unwrap();
        assert_eq!(*oidas.0.lock().unwrap(), esperados, "{turno:?}");
    }
}

#[derive(Default)]
struct AlEquipoOido(Mutex<Vec<(Uuid, NovedadDeEquipo, Option<Uuid>)>>);

#[async_trait]
impl AvisosDeCambios for AlEquipoOido {
    async fn cambio(&self, _: Uuid, _: Uuid, _: CambioDeCita) {}
    async fn equipo(&self, _: Uuid, cita: Uuid, que: NovedadDeEquipo, autor: Option<Uuid>) {
        self.0.lock().unwrap().push((cita, que, autor));
    }
}

#[tokio::test]
async fn al_equipo_se_le_cuenta_lo_que_agenda_o_cancela() {
    let yo = Some(Uuid::from_u128(99));
    let cancelar = orden(MIA, EstadoCita::Reservada, EstadoCita::Cancelada);
    let confirmar = orden(MIA, EstadoCita::Reservada, EstadoCita::Confirmada);
    for (orden, resultado, esperados) in [
        (
            cancelar,
            Resultado::Hecho,
            vec![(MIA, NovedadDeEquipo::Cancelada, yo)],
        ),
        (cancelar, Resultado::Repetido, vec![]),
        (confirmar, Resultado::Hecho, vec![]),
    ] {
        let (agenda, _) = casos(
            Rol::Dueno,
            Repo {
                resultado,
                ..Repo::default()
            },
        );
        let oido = Arc::new(AlEquipoOido::default());
        let _ = agenda.con_avisos(oido.clone()).cambiar("t", B, orden).await;
        assert_eq!(*oido.0.lock().unwrap(), esperados, "{resultado:?}");
    }
    for (alta, esperados) in [
        (
            AltaPanel::Creada(MIA),
            vec![(MIA, NovedadDeEquipo::Reservada, yo)],
        ),
        (AltaPanel::FranjaOcupada, vec![]),
    ] {
        let repo = Repo {
            alta,
            ..Repo::default()
        };
        let (agenda, _) = casos(Rol::Dueno, repo);
        let oido = Arc::new(AlEquipoOido::default());
        let _ = agenda
            .con_avisos(oido.clone())
            .crear("t", B, pedido(MI_FICHA))
            .await;
        assert_eq!(*oido.0.lock().unwrap(), esperados);
    }
}

#[tokio::test]
async fn lo_anotado_sin_conexion_entra_aunque_el_dia_ya_paso() {
    let ayer = Fecha::desde_dias(HOY - 1);
    let atrasada = |sin_conexion| PedidoCita {
        turno: Turno {
            fecha: ayer,
            fuera_de_horario: true,
            ..turno(MI_FICHA)
        },
        sin_conexion,
        ..pedido(MI_FICHA)
    };
    let (agenda, repo) = casos(Rol::Dueno, Repo::default());
    let error = agenda.crear("t", B, atrasada(false)).await.unwrap_err();
    assert_eq!(dato(error), "fecha");
    assert!(agenda.crear("t", B, atrasada(true)).await.is_ok());
    assert_eq!(repo.creadas.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn las_faltas_por_celular_piden_poder_agendar() {
    let (agenda, _) = casos(Rol::Barbero, con(CONFIRMAR));
    let sin = agenda.faltas("t", B, "300 000 0000").await;
    assert!(matches!(sin, Err(ErrorAcceso::SinPermiso)));

    let permisos = PermisosBarbero {
        confirmar: false,
        ver_celular: false,
        agendar: true,
    };
    let (agenda, repo) = casos(Rol::Barbero, con(permisos));
    assert_eq!(agenda.faltas("t", B, "300 000 0000").await.unwrap(), 2);
    assert_eq!(
        repo.consultados.lock().unwrap().as_slice(),
        ["+573000000000"]
    );
    let malo = agenda.faltas("t", B, "12").await;
    assert!(matches!(malo, Err(ErrorAcceso::DatoNoValido("celular"))));
}

/// Turno de la cita propia con esos servicios.
fn con_servicios(servicios: &[Uuid]) -> Turno {
    Turno {
        servicios: servicios.to_vec(),
        ..turno(MI_FICHA)
    }
}

#[tokio::test]
async fn varios_servicios_suman_precio_y_duracion() {
    let (agenda, repo) = casos(Rol::Dueno, Repo::default());
    let alta = PedidoCita {
        turno: con_servicios(&[SERVICIO, OTRO_SERVICIO]),
        ..pedido(MI_FICHA)
    };
    agenda.crear("t", B, alta).await.unwrap();
    let creada = repo.creadas.lock().unwrap()[0].clone();
    assert_eq!((creada.duracion_min, creada.precio), (90, 60_000));
    let ids: Vec<Uuid> = creada.servicios.iter().map(|l| l.servicio).collect();
    assert_eq!(ids, [SERVICIO, OTRO_SERVICIO]);
}

#[tokio::test]
async fn al_agregar_un_servicio_lo_acordado_no_cambia() {
    let (agenda, repo) = casos(Rol::Dueno, Repo::default());
    agenda
        .mover("t", B, mudanza(con_servicios(&[SERVICIO, OTRO_SERVICIO])))
        .await
        .unwrap();
    let movida = repo.movidas.lock().unwrap()[0].clone();
    // El que ya tenía, 30 min y 20.000; el nuevo, del catálogo.
    assert_eq!((movida.duracion_min, movida.precio), (75, 50_000));
    assert_eq!(movida.servicios.map(|s| s.len()), Some(2));
}

#[tokio::test]
async fn no_se_aceptan_repetidos_ni_mas_de_cuatro_ni_mas_de_ocho_horas() {
    let cinco: Vec<Uuid> = (0..5).map(|i| Uuid::from_u128(900 + i)).collect();
    for malos in [vec![], vec![SERVICIO, SERVICIO], cinco] {
        let (agenda, repo) = casos(Rol::Dueno, Repo::default());
        let fallo = agenda
            .mover("t", B, mudanza(con_servicios(&malos)))
            .await
            .unwrap_err();
        assert_eq!(dato(fallo), "servicio", "{malos:?}");
        assert!(repo.movidas.lock().unwrap().is_empty());
    }
    let largo = Repo {
        oferta: Some((460, 1)),
        ..Repo::default()
    };
    let (agenda, _) = casos(Rol::Dueno, largo);
    let fallo = agenda
        .mover("t", B, mudanza(con_servicios(&[SERVICIO, OTRO_SERVICIO])))
        .await
        .unwrap_err();
    assert_eq!(dato(fallo), "servicio", "30 + 460");
}

#[tokio::test]
async fn una_pantalla_vieja_no_le_quita_servicios_a_la_cita() {
    // Manda solo el primero, que es lo único que conoce.
    let mut repo = Repo::default();
    let mut segundo = repo.citas[0].servicios[0].clone();
    segundo.id = OTRO_SERVICIO;
    repo.citas[0].servicios.push(segundo);
    let (agenda, repo) = casos(Rol::Dueno, repo);
    let heredado = PedidoMover {
        solo_uno: true,
        ..mudanza(turno(MI_FICHA))
    };
    agenda.mover("t", B, heredado).await.unwrap();
    assert_eq!(repo.movidas.lock().unwrap()[0].servicios, None);
}

#[tokio::test]
async fn el_barbero_anota_el_pago_solo_de_sus_citas() {
    let (agenda, _) = casos(Rol::Barbero, Repo::default());
    assert!(matches!(
        agenda.anotar_pago("t", B, AJENA, Medio::Nequi).await,
        Err(ErrorAcceso::NoEncontrada)
    ));
    let mia = agenda.anotar_pago("t", B, MIA, Medio::Nequi).await.unwrap();
    assert_eq!(mia.id, MIA);
}

#[tokio::test]
async fn buscar_clientes_pide_agendar_y_ver_celulares() {
    let barbero = |agendar, ver_celular| {
        con(PermisosBarbero {
            confirmar: false,
            ver_celular,
            agendar,
        })
    };
    for (rol, repo, puede) in [
        (Rol::Dueno, Repo::default(), true),
        (Rol::Barbero, barbero(true, true), true),
        (Rol::Barbero, barbero(true, false), false),
        (Rol::Barbero, barbero(false, true), false),
    ] {
        let (agenda, _) = casos(rol, repo);
        let respuesta = agenda.buscar_clientes("t", B, "cam").await;
        assert_eq!(respuesta.is_ok(), puede, "{rol:?}");
    }
}

#[tokio::test]
async fn se_busca_desde_tres_letras_o_numeros() {
    let (agenda, repo) = casos(Rol::Dueno, Repo::default());
    for corto in ["", "  ", "ca", "30", "+5 "] {
        assert!(
            agenda
                .buscar_clientes("t", B, corto)
                .await
                .unwrap()
                .is_empty()
        );
    }
    agenda.buscar_clientes("t", B, " Cam ").await.unwrap();
    agenda.buscar_clientes("t", B, "300 111").await.unwrap();
    assert_eq!(
        *repo.buscados.lock().unwrap(),
        [
            ("Cam".into(), String::new()),
            (String::new(), "300111".into())
        ]
    );
    assert!(
        agenda
            .buscar_clientes("t", B, &"a".repeat(81))
            .await
            .is_err()
    );
}
