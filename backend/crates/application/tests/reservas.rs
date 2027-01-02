use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use application::*;
use async_trait::async_trait;
use domain::{EstadoCita, Fecha, Jornada, Periodo};
use uuid::Uuid;

const SERVICIO: Uuid = Uuid::from_u128(1);
const OCULTO: Uuid = Uuid::from_u128(2);
const SANTI: Uuid = Uuid::from_u128(10);
const MATEO: Uuid = Uuid::from_u128(11);
const SIN_HORARIO: Uuid = Uuid::from_u128(12);
const SENAL: Uuid = Uuid::from_u128(77);
const LUNES: &str = "2026-12-28";

fn lunes() -> Fecha {
    Fecha::desde_iso(LUNES).unwrap()
}

fn local() -> Local {
    Local {
        id: Uuid::from_u128(100),
        nombre: "El Corte".into(),
        whatsapp: None,
        zona_horaria: "America/Bogota".into(),
        moneda: "COP".into(),
        paga_hasta: lunes(),
        suspendida: false,
        en_prueba: false,
        intervalo_min: 30,
        confirma_sola: true,
        anticipacion_min: 0,
        senal: SENAL,
        pagina: MiPagina::default(),
    }
}

/// Lunes de 9 a 12.
fn barbero(id: Uuid, jornadas: Vec<Jornada>) -> BarberoPublico {
    BarberoPublico {
        id,
        nombre: "Barbero".into(),
        color: 0,
        identificador: "barbero".into(),
        descripcion: String::new(),
        especialidades: vec![],
        redes: Redes::default(),
        foto: None,
        servicios: vec![SERVICIO],
        jornadas,
        promedio: None,
        calificaciones: 0,
    }
}

fn manana() -> Vec<Jornada> {
    vec![Jornada {
        dia: 0,
        entrada: 540,
        salida: 720,
        descanso: Some((600, 630)),
    }]
}

struct Repo {
    local: Option<Local>,
    ocupaciones: HashMap<Uuid, Ocupacion>,
    previa: Option<Cita>,
    /// Barberos a los que les acaban de tomar la hora.
    tomados: Vec<Uuid>,
    lleno: bool,
    creadas: Mutex<Vec<NuevaCita>>,
    salvadas: Mutex<Vec<Option<Uuid>>>,
    cambios: Mutex<Vec<NuevoHorario>>,
}

impl Default for Repo {
    fn default() -> Self {
        Self {
            local: Some(local()),
            ocupaciones: HashMap::new(),
            previa: None,
            tomados: vec![],
            lleno: false,
            creadas: Mutex::default(),
            salvadas: Mutex::default(),
            cambios: Mutex::default(),
        }
    }
}

fn cita(nueva: &NuevaCita) -> Cita {
    Cita {
        id: Uuid::from_u128(90),
        barberia_id: Uuid::from_u128(91),
        barbero: nueva.barbero.to_string(),
        servicio: "Corte".into(),
        fecha: nueva.fecha,
        inicio: nueva.inicio,
        inicio_utc: String::new(),
        duracion_min: nueva.duracion_min,
        precio: nueva.precio,
        confirmada: nueva.confirmada,
    }
}

#[async_trait]
impl RepositorioReservas for Repo {
    async fn anotar_espera(
        &self,
        _: Uuid,
        _: &NuevaEspera,
    ) -> Result<AltaDeEspera, ErrorRepositorio> {
        Ok(AltaDeEspera::Anotada)
    }

    async fn publicaciones(&self, _: Uuid, _: Uuid) -> Result<Vec<Publicacion>, ErrorRepositorio> {
        Ok(vec![])
    }
    async fn opiniones(&self, _: Uuid, _: Uuid, _: u32) -> Result<Opiniones, ErrorRepositorio> {
        Ok(Opiniones::default())
    }
    async fn local(&self, slug: &str) -> Result<Option<Local>, ErrorRepositorio> {
        Ok(self.local.clone().filter(|_| slug == "el-corte"))
    }
    async fn oferta(&self, _: Uuid) -> Result<Oferta, ErrorRepositorio> {
        Ok(Oferta {
            servicios: vec![ServicioPublico {
                id: SERVICIO,
                nombre: "Corte".into(),
                duracion_min: 30,
                precio: 20000,
            }],
            barberos: vec![
                barbero(SANTI, manana()),
                barbero(MATEO, manana()),
                barbero(SIN_HORARIO, vec![]),
            ],
        })
    }
    async fn ocupacion(
        &self,
        _: Uuid,
        barbero: Uuid,
        _: Fecha,
        _: &str,
        salvo: Option<Uuid>,
    ) -> Result<Ocupacion, ErrorRepositorio> {
        self.salvadas.lock().unwrap().push(salvo);
        Ok(self.ocupaciones.get(&barbero).cloned().unwrap_or_default())
    }
    async fn por_clave(&self, _: Uuid, _: Uuid) -> Result<Option<Cita>, ErrorRepositorio> {
        Ok(self.previa.clone())
    }
    async fn crear(&self, _: &Local, nueva: &NuevaCita) -> Result<AltaDeCita, ErrorRepositorio> {
        if self.lleno {
            return Ok(AltaDeCita::Limite);
        }
        if self.tomados.contains(&nueva.barbero) {
            return Ok(AltaDeCita::FranjaOcupada);
        }
        self.creadas.lock().unwrap().push(nueva.clone());
        Ok(AltaDeCita::Creada(cita(nueva)))
    }
    async fn cambiar_hora(
        &self,
        _: &Local,
        nuevo: &NuevoHorario,
    ) -> Result<CambioDeHorario, ErrorRepositorio> {
        if self.tomados.contains(&nuevo.barbero) {
            return Ok(CambioDeHorario::FranjaOcupada);
        }
        self.cambios.lock().unwrap().push(nuevo.clone());
        Ok(CambioDeHorario::Hecho)
    }
}

struct Humano {
    acepta: bool,
    consultas: Mutex<u32>,
}

#[async_trait]
impl VerificadorHumano for Humano {
    async fn verificar(&self, _: &str, _: &str) -> bool {
        *self.consultas.lock().unwrap() += 1;
        self.acepta
    }
}

/// Lunes 28 de diciembre a la hora que se indique.
struct RelojFijo(u16);

impl Reloj for RelojFijo {
    fn hoy(&self, _: &str) -> Fecha {
        lunes()
    }
    fn ahora(&self, _: &str, adelanto_min: i32) -> (Fecha, u16) {
        let minutos = i32::from(self.0) + adelanto_min;
        (lunes().mas_dias(minutos / 1440), (minutos % 1440) as u16)
    }
}

struct Mundo {
    casos: Reservas,
    repo: Arc<Repo>,
    humano: Arc<Humano>,
}

impl Mundo {
    fn creadas(&self) -> Vec<NuevaCita> {
        self.repo.creadas.lock().unwrap().clone()
    }
    async fn horas(&self, barbero: Option<Uuid>, fecha: &str) -> Vec<u16> {
        self.casos
            .horas("el-corte", &[SERVICIO], barbero, fecha)
            .await
            .unwrap()
    }
    async fn reservar(&self, s: SolicitudCita) -> Result<Cita, ErrorAcceso> {
        self.casos.reservar("el-corte", "1.2.3.4", s).await
    }
}

fn mundo_con(repo: Repo, minuto: u16, acepta: bool) -> Mundo {
    let repo = Arc::new(repo);
    let humano = Arc::new(Humano {
        acepta,
        consultas: Mutex::new(0),
    });
    let casos = Reservas::new(repo.clone(), humano.clone(), Arc::new(RelojFijo(minuto)));
    Mundo {
        casos,
        repo,
        humano,
    }
}

fn mundo(repo: Repo) -> Mundo {
    mundo_con(repo, 0, true)
}

fn solicitud() -> SolicitudCita {
    SolicitudCita {
        clave: Uuid::from_u128(500),
        servicios: vec![SERVICIO],
        barbero: Some(SANTI),
        fecha: LUNES.into(),
        hora: "09:00".into(),
        nombre: "  Camila ".into(),
        apellido: "Rojas".into(),
        celular: "300 000 0000".into(),
        nota: String::new(),
        autoriza: true,
        comprobante: "ok".into(),
        cumple: None,
        volver: false,
    }
}

fn ocupado(rangos: &[(u16, u16)], citas: u32) -> Ocupacion {
    Ocupacion {
        permisos: vec![],
        ocupados: rangos.to_vec(),
        citas,
    }
}

fn campo<T>(resultado: Result<T, ErrorAcceso>) -> &'static str {
    match resultado {
        Err(ErrorAcceso::DatoNoValido(campo)) => campo,
        _ => "sin error de dato",
    }
}

#[tokio::test]
async fn un_enlace_que_no_existe_no_se_encuentra() {
    let m = mundo(Repo::default());
    let portada = m.casos.portada("otra").await;
    assert!(matches!(portada, Err(ErrorAcceso::NoEncontrada)));
}

#[tokio::test]
async fn suspendida_o_vencida_hace_mas_de_cinco_dias_no_recibe() {
    for (atraso, suspendida, recibe) in [(5, false, true), (6, false, false), (0, true, false)] {
        let mut l = local();
        l.paga_hasta = lunes().mas_dias(-atraso);
        l.suspendida = suspendida;
        let m = mundo(Repo {
            local: Some(l),
            ..Repo::default()
        });
        let portada = m.casos.portada("el-corte").await.unwrap();
        assert_eq!(portada.recibe_reservas, recibe, "{atraso} {suspendida}");
        assert_eq!(portada.oferta.servicios.is_empty(), !recibe);
        let horas = m.casos.horas("el-corte", &[SERVICIO], None, LUNES).await;
        let reserva = m.reservar(solicitud()).await;
        if recibe {
            assert!(horas.is_ok() && reserva.is_ok());
        } else {
            assert!(matches!(horas, Err(ErrorAcceso::NoRecibeReservas)));
            assert!(matches!(reserva, Err(ErrorAcceso::NoRecibeReservas)));
        }
    }
}

#[tokio::test]
async fn solo_ofrece_barberos_con_horario_que_hacen_el_servicio() {
    let m = mundo(Repo::default());
    let portada = m.casos.portada("el-corte").await.unwrap();
    let barberos = portada.oferta.barberos.iter();
    let ofrecen = barberos.filter(|b| b.servicios.contains(&SERVICIO));
    let ids: Vec<Uuid> = ofrecen.map(|b| b.id).collect();
    assert_eq!(ids, [SANTI, MATEO]);
    let pedir = |servicio, barbero| m.casos.horas("el-corte", servicio, barbero, LUNES);
    assert_eq!(
        campo(pedir(&[SERVICIO], Some(SIN_HORARIO)).await),
        "barbero"
    );
    assert_eq!(campo(pedir(&[OCULTO], None).await), "servicio");
}

#[tokio::test]
async fn las_horas_respetan_la_anticipacion_y_el_limite_de_45_dias() {
    let mut l = local();
    l.anticipacion_min = 60;
    let m = mundo_con(
        Repo {
            local: Some(l),
            ..Repo::default()
        },
        540,
        true,
    );
    // 10:00 cae en el descanso y no es posterior a las 9:00 más una hora.
    assert_eq!(m.horas(Some(SANTI), LUNES).await, [630, 660, 690]);
    assert!(m.horas(Some(SANTI), "2026-12-21").await.is_empty());
    assert!(!m.horas(Some(SANTI), "2027-02-08").await.is_empty());
    assert!(m.horas(Some(SANTI), "2027-02-15").await.is_empty());
    let mut lejos = solicitud();
    lejos.fecha = "2027-02-15".into();
    assert!(matches!(
        m.reservar(lejos).await,
        Err(ErrorAcceso::FueraDeHorario)
    ));
}

#[tokio::test]
async fn con_cualquiera_se_unen_las_horas() {
    let m = mundo(Repo {
        ocupaciones: HashMap::from([
            (SANTI, ocupado(&[(540, 570)], 1)),
            (MATEO, ocupado(&[(570, 600)], 0)),
        ]),
        ..Repo::default()
    });
    assert_eq!(m.horas(None, LUNES).await, [540, 570, 630, 660, 690]);
    assert_eq!(m.horas(Some(SANTI), LUNES).await, [570, 630, 660, 690]);
}

#[tokio::test]
async fn distingue_la_hora_tomada_de_la_que_nunca_estuvo() {
    let permiso = Ocupacion {
        permisos: vec![Periodo {
            desde: lunes(),
            hasta: lunes(),
            horas: Some((660, 720)),
        }],
        ocupados: vec![(540, 570)],
        citas: 1,
    };
    let m = mundo(Repo {
        ocupaciones: HashMap::from([(SANTI, permiso)]),
        ..Repo::default()
    });
    let a_las = |hora: &str| {
        let mut s = solicitud();
        s.hora = hora.into();
        s
    };
    assert!(matches!(
        m.reservar(a_las("09:00")).await,
        Err(ErrorAcceso::FranjaOcupada)
    ));
    for hora in ["09:15", "10:00", "11:00", "08:00"] {
        assert!(
            matches!(
                m.reservar(a_las(hora)).await,
                Err(ErrorAcceso::FueraDeHorario)
            ),
            "{hora}"
        );
    }
    assert!(m.creadas().is_empty());
}

#[tokio::test]
async fn valida_los_datos_antes_de_verificar_a_la_persona() {
    let m = mundo(Repo::default());
    let con = |cambiar: fn(&mut SolicitudCita)| {
        let mut s = solicitud();
        cambiar(&mut s);
        s
    };
    for (s, esperado) in [
        (con(|s| s.autoriza = false), "autorizacion"),
        (con(|s| s.celular = "123".into()), "celular"),
        (con(|s| s.nombre = " ".into()), "nombre"),
        (con(|s| s.apellido = String::new()), "apellido"),
        (con(|s| s.nota = "a".repeat(201)), "nota"),
        (con(|s| s.fecha = "mañana".into()), "fecha"),
        (con(|s| s.hora = "9".into()), "hora"),
        (con(|s| s.servicios = vec![OCULTO]), "servicio"),
        (con(|s| s.barbero = Some(SIN_HORARIO)), "barbero"),
    ] {
        assert_eq!(campo(m.reservar(s).await), esperado);
    }
    assert_eq!(*m.humano.consultas.lock().unwrap(), 0);
    assert!(m.creadas().is_empty());
}

#[tokio::test]
async fn sin_verificacion_no_hay_cita() {
    let m = mundo_con(Repo::default(), 0, false);
    assert!(matches!(
        m.reservar(solicitud()).await,
        Err(ErrorAcceso::VerificacionFallida)
    ));
    assert!(m.creadas().is_empty());
}

#[tokio::test]
async fn crea_con_los_datos_limpios_y_el_precio_del_catalogo() {
    let m = mundo(Repo::default());
    let cita = m.reservar(solicitud()).await.unwrap();
    assert!(cita.confirmada);
    let nueva = &m.creadas()[0];
    assert_eq!(nueva.nombre, "Camila");
    assert_eq!(nueva.celular, "+573000000000");
    assert_eq!((nueva.duracion_min, nueva.precio), (30, 20000));
    assert_eq!(nueva.autorizacion, AUTORIZACION_VERSION);
}

#[tokio::test]
async fn si_la_barberia_no_confirma_sola_queda_pendiente() {
    let mut l = local();
    l.confirma_sola = false;
    let m = mundo(Repo {
        local: Some(l),
        ..Repo::default()
    });
    assert!(!m.reservar(solicitud()).await.unwrap().confirmada);
}

#[tokio::test]
async fn repetir_la_clave_devuelve_la_misma_sin_verificar() {
    let previa = Cita {
        id: Uuid::from_u128(90),
        barberia_id: Uuid::from_u128(91),
        barbero: "Santi".into(),
        servicio: "Corte".into(),
        fecha: lunes(),
        inicio: 540,
        inicio_utc: String::new(),
        duracion_min: 30,
        precio: 20000,
        confirmada: true,
    };
    let m = mundo_con(
        Repo {
            previa: Some(previa),
            ..Repo::default()
        },
        0,
        false,
    );
    assert_eq!(m.reservar(solicitud()).await.unwrap().barbero, "Santi");
    assert_eq!(*m.humano.consultas.lock().unwrap(), 0);
}

#[tokio::test]
async fn con_cualquiera_elige_al_de_menos_citas_y_pasa_al_siguiente() {
    let ocupaciones = || HashMap::from([(SANTI, ocupado(&[], 0)), (MATEO, ocupado(&[], 3))]);
    let cualquiera = || {
        let mut s = solicitud();
        s.barbero = None;
        s
    };
    let m = mundo(Repo {
        ocupaciones: ocupaciones(),
        ..Repo::default()
    });
    m.reservar(cualquiera()).await.unwrap();
    assert_eq!(m.creadas()[0].barbero, SANTI);

    let m = mundo(Repo {
        ocupaciones: ocupaciones(),
        tomados: vec![SANTI],
        ..Repo::default()
    });
    m.reservar(cualquiera()).await.unwrap();
    assert_eq!(m.creadas()[0].barbero, MATEO);

    let m = mundo(Repo {
        tomados: vec![SANTI, MATEO],
        ..Repo::default()
    });
    assert!(matches!(
        m.reservar(cualquiera()).await,
        Err(ErrorAcceso::FranjaOcupada)
    ));
}

#[tokio::test]
async fn con_tres_citas_no_agenda_otra() {
    let m = mundo(Repo {
        lleno: true,
        ..Repo::default()
    });
    assert!(matches!(
        m.reservar(solicitud()).await,
        Err(ErrorAcceso::LimiteDeCitas)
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
async fn avisa_al_reservar_y_no_si_no_se_guardo() {
    let oidos = Arc::new(Avisos::default());
    let m = mundo(Repo::default());
    let casos = m.casos.con_senal(oidos.clone());

    casos
        .reservar("el-corte", "1.2.3.4", solicitud())
        .await
        .unwrap();
    assert_eq!(*oidos.0.lock().unwrap(), [SENAL]);

    let mut sin_permiso = solicitud();
    sin_permiso.clave = Uuid::from_u128(501);
    sin_permiso.autoriza = false;
    assert!(
        casos
            .reservar("el-corte", "1.2.3.4", sin_permiso)
            .await
            .is_err()
    );
    assert_eq!(oidos.0.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn sin_horario_su_pagina_existe_pero_no_se_reserva_con_el() {
    let m = mundo(Repo::default());

    let portada = m.casos.portada("el-corte").await.unwrap();
    let suyo = portada.oferta.barberos.iter().find(|b| b.id == SIN_HORARIO);
    assert!(suyo.expect("su página lo necesita").servicios.is_empty());
    assert!(m.casos.trabajos("el-corte", "barbero").await.is_ok());

    let horas = m
        .casos
        .horas("el-corte", &[SERVICIO], Some(SIN_HORARIO), LUNES)
        .await;
    assert!(horas.is_err());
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
async fn al_equipo_se_le_cuenta_la_reserva_una_sola_vez() {
    let oido = Arc::new(AlEquipoOido::default());
    let m = mundo(Repo::default());
    let casos = m.casos.con_avisos(oido.clone());
    casos
        .reservar("el-corte", "1.2.3.4", solicitud())
        .await
        .unwrap();
    assert_eq!(
        *oido.0.lock().unwrap(),
        [(Uuid::from_u128(90), NovedadDeEquipo::Reservada, None)]
    );
}

const CITA: Uuid = Uuid::from_u128(90);

struct Firma;

impl FirmaDeEnlaces for Firma {
    fn codigo(&self, _: Uuid, _: Uuid) -> String {
        "bueno".into()
    }
    fn leer(&self, codigo: &str) -> Option<(Uuid, Uuid)> {
        (codigo == "bueno").then_some((Uuid::from_u128(100), CITA))
    }
}

struct RepoCita(Mutex<CitaEnlace>);

#[async_trait]
impl RepositorioEnlace for RepoCita {
    async fn citas(
        &self,
        _: Uuid,
        _: &[Uuid],
    ) -> Result<Vec<(Uuid, CitaEnlace)>, ErrorRepositorio> {
        Ok(vec![(CITA, self.0.lock().unwrap().clone())])
    }
    async fn aplicar(
        &self,
        _: Uuid,
        _: Uuid,
        _: AccionEnlace,
        _: &str,
    ) -> Result<bool, ErrorRepositorio> {
        unimplemented!("no se usa al cambiar la hora")
    }
    async fn calificar(&self, _: Uuid, _: Uuid, _: u8, _: &str) -> Result<bool, ErrorRepositorio> {
        unimplemented!("no se usa al cambiar la hora")
    }
}

/// Lunes a las 09:00 con Santi, de una hora aunque el catálogo diga 30 minutos.
fn mi_cita() -> CitaEnlace {
    CitaEnlace {
        slug: "el-corte".into(),
        barberia: "El Corte".into(),
        logo: None,
        paleta: "chiva".into(),
        fondo: None,
        direccion: String::new(),
        mapa: None,
        whatsapp: None,
        zona_horaria: "America/Bogota".into(),
        moneda: "COP".into(),
        plazo_h: 2,
        senal: SENAL,
        nombre: "Camila".into(),
        servicio_id: SERVICIO,
        servicios: vec![SERVICIO],
        servicio: "Corte".into(),
        barbero_id: SANTI,
        barbero: "Santi".into(),
        precio: 30_000,
        duracion_min: 60,
        fecha: lunes(),
        inicio: 540,
        inicio_utc: "2026-12-28T14:00:00Z".into(),
        estado: EstadoCita::Confirmada,
        cancelada_por: None,
        asiste: false,
        movida: false,
        paga_hasta: lunes(),
        suspendida: false,
        en_prueba: false,
        calificacion: None,
    }
}

fn enlaces_con(cita: CitaEnlace, minuto: u16) -> Enlaces {
    Enlaces::new(
        Arc::new(RepoCita(Mutex::new(cita))),
        Arc::new(Firma),
        Arc::new(RelojFijo(minuto)),
    )
}

#[tokio::test]
async fn las_horas_para_cambiar_usan_la_duracion_de_la_cita_y_no_la_cuentan() {
    let m = mundo(Repo::default());
    let enlaces = enlaces_con(mi_cita(), 0);
    let horas = m
        .casos
        .horas_de_cambio(&enlaces, "bueno", Some(SANTI), LUNES)
        .await
        .unwrap();
    assert_eq!(horas, [540, 630, 660]);
    assert_eq!(m.repo.salvadas.lock().unwrap().as_slice(), [Some(CITA)]);

    let tarde = enlaces_con(mi_cita(), 421);
    let error = m.casos.horas_de_cambio(&tarde, "bueno", None, LUNES).await;
    assert!(matches!(error, Err(ErrorAcceso::PlazoVencido)));
    let suspendida = CitaEnlace {
        suspendida: true,
        ..mi_cita()
    };
    let error = m
        .casos
        .horas_de_cambio(&enlaces_con(suspendida, 0), "bueno", None, LUNES)
        .await;
    assert!(matches!(error, Err(ErrorAcceso::NoRecibeReservas)));
    let error = m
        .casos
        .horas_de_cambio(&enlaces, "bueno", Some(Uuid::from_u128(999)), LUNES)
        .await;
    assert!(matches!(error, Err(ErrorAcceso::DatoNoValido("barbero"))));
}

fn cambio(barbero: Option<Uuid>, hora: &str) -> SolicitudCambio {
    SolicitudCambio {
        barbero,
        fecha: LUNES.into(),
        hora: hora.into(),
        visto: HorarioVisto {
            barbero: SANTI,
            fecha: LUNES.into(),
            hora: "09:00".into(),
        },
    }
}

#[tokio::test]
async fn cambiar_conserva_la_duracion_y_repetir_no_guarda() {
    let m = mundo(Repo::default());
    let enlaces = enlaces_con(mi_cita(), 0);
    m.casos
        .cambiar_hora(&enlaces, "bueno", cambio(Some(MATEO), "10:30"))
        .await
        .unwrap();
    let guardado = m.repo.cambios.lock().unwrap()[0].clone();
    assert_eq!(
        (
            guardado.barbero,
            guardado.inicio,
            guardado.duracion_min,
            guardado.confirmada
        ),
        (MATEO, 630, 60, true)
    );
    assert_eq!((guardado.cita, guardado.barbero_antes), (CITA, SANTI));
    assert_eq!(guardado.inicio_antes, "2026-12-28T14:00:00Z");

    // Ya está ahí: responde bien sin volver a guardar.
    m.casos
        .cambiar_hora(&enlaces, "bueno", cambio(None, "09:00"))
        .await
        .unwrap();
    assert_eq!(m.repo.cambios.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn no_se_cambia_lo_que_no_se_vio_ni_a_una_hora_ocupada() {
    let m = mundo(Repo {
        tomados: vec![SANTI],
        ..Repo::default()
    });
    let enlaces = enlaces_con(mi_cita(), 0);
    let mut viejo = cambio(Some(SANTI), "10:30");
    viejo.visto.hora = "08:00".into();
    let error = m.casos.cambiar_hora(&enlaces, "bueno", viejo).await;
    assert!(matches!(error, Err(ErrorAcceso::CitaCambio)));
    let error = m
        .casos
        .cambiar_hora(&enlaces, "bueno", cambio(Some(SANTI), "10:30"))
        .await;
    assert!(matches!(error, Err(ErrorAcceso::FranjaOcupada)));
    let error = m
        .casos
        .cambiar_hora(&enlaces, "bueno", cambio(Some(SANTI), "20:00"))
        .await;
    assert!(matches!(error, Err(ErrorAcceso::FueraDeHorario)));
    let tarde = enlaces_con(mi_cita(), 421);
    let error = m
        .casos
        .cambiar_hora(&tarde, "bueno", cambio(Some(SANTI), "10:30"))
        .await;
    assert!(matches!(error, Err(ErrorAcceso::PlazoVencido)));
    assert!(m.repo.cambios.lock().unwrap().is_empty());
}

#[derive(Default)]
struct OidoCambio {
    equipo: Mutex<Vec<NovedadDeEquipo>>,
    reprogramadas: Mutex<u32>,
}

#[async_trait]
impl AvisosDeCambios for OidoCambio {
    async fn cambio(&self, _: Uuid, _: Uuid, _: CambioDeCita) {
        panic!("al cliente no se le avisa de su propio cambio");
    }
    async fn equipo(&self, _: Uuid, _: Uuid, que: NovedadDeEquipo, _: Option<Uuid>) {
        self.equipo.lock().unwrap().push(que);
    }
    async fn reprogramar(&self, _: Uuid, _: Uuid) {
        *self.reprogramadas.lock().unwrap() += 1;
    }
}

#[tokio::test]
async fn el_cambio_avisa_al_equipo_y_solo_reprograma_si_cambia_la_hora() {
    let oido = Arc::new(OidoCambio::default());
    let casos = mundo(Repo::default()).casos.con_avisos(oido.clone());
    let enlaces = enlaces_con(mi_cita(), 0);
    // Solo cambia el barbero: el recordatorio sirve.
    casos
        .cambiar_hora(&enlaces, "bueno", cambio(Some(MATEO), "09:00"))
        .await
        .unwrap();
    assert_eq!(*oido.reprogramadas.lock().unwrap(), 0);
    casos
        .cambiar_hora(&enlaces, "bueno", cambio(Some(SANTI), "10:30"))
        .await
        .unwrap();
    assert_eq!(*oido.reprogramadas.lock().unwrap(), 1);
    let antes = NovedadDeEquipo::HoraCambiada {
        fecha: lunes(),
        minuto: 540,
        barbero: SANTI,
    };
    assert_eq!(*oido.equipo.lock().unwrap(), [antes, antes]);
}

#[tokio::test]
async fn un_cumple_que_no_existe_no_pasa() {
    let m = mundo(Repo::default());
    let mut s = solicitud();
    s.cumple = Some((30, 2));
    assert_eq!(campo(m.reservar(s).await), "cumple");
}

#[derive(Default)]
struct VolverOido(Mutex<Vec<Uuid>>);

#[async_trait]
impl AvisosDeCambios for VolverOido {
    async fn cambio(&self, _: Uuid, _: Uuid, _: CambioDeCita) {}
    async fn volver(&self, _: Uuid, cita: Uuid) {
        self.0.lock().unwrap().push(cita);
    }
}

#[tokio::test]
async fn al_reservar_se_replanea_su_recordatorio_para_volver() {
    let oido = Arc::new(VolverOido::default());
    let m = mundo(Repo::default());
    let casos = m.casos.con_avisos(oido.clone());
    casos
        .reservar("el-corte", "1.2.3.4", solicitud())
        .await
        .unwrap();
    assert_eq!(*oido.0.lock().unwrap(), [CITA]);
}
