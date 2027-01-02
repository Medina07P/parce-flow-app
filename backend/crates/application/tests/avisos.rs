//! Los avisos al cliente, con repositorio, envío y programación falsos.

use std::sync::{Arc, Mutex};

use application::{
    AlEquipo, Aviso, Avisos, AvisosDeCambios, CambioDeCita, CitaAviso, Entrega, EnviadorDeAvisos,
    ErrorAcceso, ErrorAviso, ErrorRepositorio, FirmaDeEnlaces, NovedadDeEquipo,
    ProgramadorDeRecordatorios, Reloj, RepositorioAvisos, Suscrito, Tarea,
};
use async_trait::async_trait;
use domain::Fecha;
use uuid::Uuid;

const BARBERIA: Uuid = Uuid::from_u128(1);
const CITA: Uuid = Uuid::from_u128(2);
const AHORA: i64 = 1_000_000;
/// La cita empieza en 10 horas.
const INICIO: i64 = AHORA + 36_000;
const TOKEN: &str = "token-de-un-celular-1";
const OTRO: &str = "token-de-un-celular-2";

struct RelojFijo;

impl Reloj for RelojFijo {
    fn hoy(&self, _: &str) -> Fecha {
        Fecha::desde_iso("2027-01-01").unwrap()
    }
    fn ahora(&self, zona: &str, _: i32) -> (Fecha, u16) {
        (self.hoy(zona), 0)
    }
    fn segundos(&self) -> i64 {
        AHORA
    }
}

struct Firma;

impl FirmaDeEnlaces for Firma {
    fn codigo(&self, _: Uuid, _: Uuid) -> String {
        "codigo-secreto".into()
    }
    fn leer(&self, codigo: &str) -> Option<(Uuid, Uuid)> {
        (codigo == "codigo-secreto").then_some((BARBERIA, CITA))
    }
}

#[derive(Default)]
struct Mundo {
    cita: Mutex<Option<CitaAviso>>,
    suscritos: Mutex<Vec<Suscrito>>,
    enviados: Mutex<Vec<(String, Aviso)>>,
    tareas: Mutex<Vec<(Tarea, i64)>>,
    /// Tokens cuyo envío falla o que ya no existen.
    fallan: Mutex<Vec<String>>,
    desaparecidos: Mutex<Vec<String>>,
    sin_programador: Mutex<bool>,
    equipo: Mutex<Vec<AlEquipo>>,
    en_espera: Mutex<u32>,
    excepto: Mutex<Option<Uuid>>,
    tambien: Mutex<Option<Uuid>>,
    olvidados: Mutex<Vec<String>>,
}

impl Mundo {
    fn cita(&self, cambio: impl FnOnce(&mut CitaAviso)) {
        cambio(self.cita.lock().unwrap().as_mut().unwrap());
    }
    fn tokens(&self) -> Vec<String> {
        self.suscritos
            .lock()
            .unwrap()
            .iter()
            .map(|s| s.token.clone())
            .collect()
    }
    fn destinos(&self) -> Vec<String> {
        self.enviados
            .lock()
            .unwrap()
            .iter()
            .map(|(t, _)| t.clone())
            .collect()
    }
    fn suscribir(&self, token: &str) {
        self.suscritos.lock().unwrap().push(Suscrito {
            token: token.into(),
            recordado_de: None,
        });
    }
}

struct Falso(Arc<Mundo>);

#[async_trait]
impl RepositorioAvisos for Falso {
    async fn cita(&self, _: Uuid, id: Uuid) -> Result<Option<CitaAviso>, ErrorRepositorio> {
        Ok(self.0.cita.lock().unwrap().clone().filter(|_| id == CITA))
    }
    async fn guardar(&self, _: Uuid, _: Uuid, token: &str) -> Result<(), ErrorRepositorio> {
        self.0.suscribir(token);
        Ok(())
    }
    async fn quitar(&self, _: Uuid, _: Uuid, token: &str) -> Result<(), ErrorRepositorio> {
        self.0
            .suscritos
            .lock()
            .unwrap()
            .retain(|s| s.token != token);
        Ok(())
    }
    async fn suscritos(&self, _: Uuid, _: Uuid) -> Result<Vec<Suscrito>, ErrorRepositorio> {
        Ok(self.0.suscritos.lock().unwrap().clone())
    }
    async fn recordado(
        &self,
        _: Uuid,
        _: Uuid,
        token: &str,
        inicio: i64,
    ) -> Result<(), ErrorRepositorio> {
        for s in self.0.suscritos.lock().unwrap().iter_mut() {
            if s.token == token {
                s.recordado_de = Some(inicio);
            }
        }
        Ok(())
    }
    async fn equipo(
        &self,
        _: Uuid,
        _: Uuid,
        excepto: Option<Uuid>,
        tambien: Option<Uuid>,
    ) -> Result<Vec<AlEquipo>, ErrorRepositorio> {
        *self.0.excepto.lock().unwrap() = excepto;
        *self.0.tambien.lock().unwrap() = tambien;
        Ok(self.0.equipo.lock().unwrap().clone())
    }
    async fn en_espera(&self, _: Uuid, _: Uuid) -> Result<u32, ErrorRepositorio> {
        Ok(*self.0.en_espera.lock().unwrap())
    }
    async fn olvidar_equipo(&self, _: Uuid, _: Uuid, token: &str) -> Result<(), ErrorRepositorio> {
        self.0.olvidados.lock().unwrap().push(token.into());
        Ok(())
    }
}

#[async_trait]
impl EnviadorDeAvisos for Falso {
    async fn enviar(&self, token: &str, aviso: &Aviso) -> Result<Entrega, ErrorAviso> {
        if self.0.fallan.lock().unwrap().iter().any(|t| t == token) {
            return Err(ErrorAviso("caído".into()));
        }
        if self
            .0
            .desaparecidos
            .lock()
            .unwrap()
            .iter()
            .any(|t| t == token)
        {
            return Ok(Entrega::Desaparecida);
        }
        self.0
            .enviados
            .lock()
            .unwrap()
            .push((token.into(), aviso.clone()));
        Ok(Entrega::Entregada)
    }
}

#[async_trait]
impl ProgramadorDeRecordatorios for Falso {
    async fn programar(&self, tarea: &Tarea, cuando: i64) -> Result<(), ErrorAviso> {
        if *self.0.sin_programador.lock().unwrap() {
            return Err(ErrorAviso("caído".into()));
        }
        self.0.tareas.lock().unwrap().push((*tarea, cuando));
        Ok(())
    }
}

fn mundo() -> (Avisos, Arc<Mundo>) {
    let m = Arc::new(Mundo::default());
    *m.cita.lock().unwrap() = Some(CitaAviso {
        barberia: "El Corte".into(),
        fecha: Fecha::desde_iso("2027-01-01").unwrap(),
        minuto: 900,
        inicio: INICIO,
        plazo_h: 2,
        en_pie: true,
        asiste: false,
    });
    let avisos = Avisos::new(
        Arc::new(Falso(m.clone())),
        Arc::new(Falso(m.clone())),
        Arc::new(Falso(m.clone())),
        Arc::new(Firma),
        Arc::new(RelojFijo),
    );
    (avisos, m)
}

fn tarea() -> Tarea {
    Tarea {
        barberia: BARBERIA,
        cita: CITA,
        inicio: INICIO,
        revisar: false,
    }
}

#[tokio::test]
async fn activar_programa_y_guarda() {
    let (avisos, m) = mundo();
    assert_eq!(avisos.activar("codigo-secreto", TOKEN).await.unwrap(), CITA);
    assert_eq!(m.tokens(), [TOKEN]);
    assert_eq!(*m.tareas.lock().unwrap(), [(tarea(), INICIO - 3 * 3600)]);
    avisos.quitar("codigo-secreto", TOKEN).await.unwrap();
    assert!(m.tokens().is_empty());
}

#[tokio::test]
async fn activar_rechaza_lo_que_no_sirve() {
    let (avisos, m) = mundo();
    assert!(matches!(
        avisos.activar("otro", TOKEN).await,
        Err(ErrorAcceso::CitaNoEncontrada)
    ));
    assert!(matches!(
        avisos.activar("codigo-secreto", "corto").await,
        Err(ErrorAcceso::DatoNoValido("token"))
    ));
    m.cita(|c| c.en_pie = false);
    assert!(matches!(
        avisos.activar("codigo-secreto", TOKEN).await,
        Err(ErrorAcceso::CitaCambio)
    ));
    m.cita(|c| {
        c.en_pie = true;
        c.inicio = AHORA;
    });
    assert!(matches!(
        avisos.activar("codigo-secreto", TOKEN).await,
        Err(ErrorAcceso::CitaCambio)
    ));
    assert!(m.tokens().is_empty());
}

#[tokio::test]
async fn con_la_hora_del_recordatorio_pasada_se_guarda_sin_programar() {
    let (avisos, m) = mundo();
    m.cita(|c| c.inicio = AHORA + 3600);
    avisos.activar("codigo-secreto", TOKEN).await.unwrap();
    assert_eq!(m.tokens(), [TOKEN]);
    assert!(m.tareas.lock().unwrap().is_empty());
}

#[tokio::test]
async fn si_no_se_puede_programar_no_queda_suscrito() {
    let (avisos, m) = mundo();
    *m.sin_programador.lock().unwrap() = true;
    assert!(matches!(
        avisos.activar("codigo-secreto", TOKEN).await,
        Err(ErrorAcceso::AvisoNoProgramado)
    ));
    assert!(m.tokens().is_empty());
}

#[tokio::test]
async fn recordar_envia_una_sola_vez_y_sin_datos_de_mas() {
    let (avisos, m) = mundo();
    m.suscribir(TOKEN);
    avisos.recordar(tarea()).await.unwrap();
    avisos.recordar(tarea()).await.unwrap();
    let enviados = m.enviados.lock().unwrap().clone();
    assert_eq!(enviados.len(), 1);
    assert_eq!(
        enviados[0].1,
        Aviso {
            titulo: "Tu cita en El Corte".into(),
            cuerpo: "Es el viernes 1 de enero, 3:00 p. m. Confirma que asistes o cancela.".into(),
            cita: CITA,
            ruta: None,
        }
    );
}

#[tokio::test]
async fn si_ya_confirmo_no_se_le_pide_otra_vez() {
    let (avisos, m) = mundo();
    m.suscribir(TOKEN);
    m.cita(|c| c.asiste = true);
    avisos.recordar(tarea()).await.unwrap();
    assert_eq!(
        m.enviados.lock().unwrap()[0].1.cuerpo,
        "Es el viernes 1 de enero, 3:00 p. m."
    );
}

#[tokio::test]
async fn una_tarea_vieja_no_envia() {
    let (avisos, m) = mundo();
    m.suscribir(TOKEN);
    avisos
        .recordar(Tarea {
            inicio: INICIO - 60,
            ..tarea()
        })
        .await
        .unwrap();
    avisos
        .recordar(Tarea {
            cita: BARBERIA,
            ..tarea()
        })
        .await
        .unwrap();
    m.cita(|c| c.en_pie = false);
    avisos.recordar(tarea()).await.unwrap();
    m.cita(|c| {
        c.en_pie = true;
        c.inicio = AHORA - 1;
    });
    avisos
        .recordar(Tarea {
            inicio: AHORA - 1,
            ..tarea()
        })
        .await
        .unwrap();
    assert!(m.destinos().is_empty());
}

#[tokio::test]
async fn revisar_no_envia_y_vuelve_a_programar() {
    let (avisos, m) = mundo();
    m.suscribir(TOKEN);
    avisos
        .recordar(Tarea {
            revisar: true,
            ..tarea()
        })
        .await
        .unwrap();
    assert!(m.destinos().is_empty());
    assert_eq!(*m.tareas.lock().unwrap(), [(tarea(), INICIO - 3 * 3600)]);
}

#[tokio::test]
async fn al_reintentar_solo_recibe_el_que_faltaba() {
    let (avisos, m) = mundo();
    m.suscribir(TOKEN);
    m.suscribir(OTRO);
    m.fallan.lock().unwrap().push(TOKEN.into());
    assert!(avisos.recordar(tarea()).await.is_err());
    m.fallan.lock().unwrap().clear();
    avisos.recordar(tarea()).await.unwrap();
    assert_eq!(m.destinos(), [OTRO, TOKEN]);
}

#[tokio::test]
async fn el_dispositivo_que_ya_no_existe_se_borra() {
    let (avisos, m) = mundo();
    m.suscribir(TOKEN);
    m.desaparecidos.lock().unwrap().push(TOKEN.into());
    avisos.recordar(tarea()).await.unwrap();
    assert!(m.tokens().is_empty());
}

#[tokio::test]
async fn al_moverla_avisa_y_programa_de_nuevo() {
    let (avisos, m) = mundo();
    m.suscribir(TOKEN);
    avisos.cambio(BARBERIA, CITA, CambioDeCita::Movida).await;
    let enviados = m.enviados.lock().unwrap().clone();
    assert_eq!(enviados[0].1.titulo, "Tu cita cambió");
    assert_eq!(
        enviados[0].1.cuerpo,
        "El Corte: ahora es el viernes 1 de enero, 3:00 p. m."
    );
    assert_eq!(m.tareas.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn al_cancelarla_avisa_sin_programar() {
    let (avisos, m) = mundo();
    m.suscribir(TOKEN);
    m.cita(|c| c.en_pie = false);
    avisos.cambio(BARBERIA, CITA, CambioDeCita::Cancelada).await;
    let enviados = m.enviados.lock().unwrap().clone();
    assert_eq!(enviados[0].1.titulo, "Tu cita fue cancelada");
    assert_eq!(
        enviados[0].1.cuerpo,
        "El Corte canceló tu cita del viernes 1 de enero, 3:00 p. m."
    );
    assert!(m.tareas.lock().unwrap().is_empty());
}

#[tokio::test]
async fn sin_suscritos_un_cambio_no_programa_y_un_fallo_no_se_propaga() {
    let (avisos, m) = mundo();
    avisos.cambio(BARBERIA, CITA, CambioDeCita::Movida).await;
    assert!(m.tareas.lock().unwrap().is_empty());
    m.suscribir(TOKEN);
    m.fallan.lock().unwrap().push(TOKEN.into());
    *m.sin_programador.lock().unwrap() = true;
    avisos.cambio(BARBERIA, CITA, CambioDeCita::Movida).await;
}

fn del_equipo(token: &str) -> AlEquipo {
    AlEquipo {
        token: token.into(),
        nombre: "Camila".into(),
        servicio: "Corte".into(),
        fecha: Fecha::desde_iso("2027-01-01").unwrap(),
        minuto: 900,
        slug: "el-corte".into(),
    }
}

#[tokio::test]
async fn al_equipo_se_le_cuenta_la_reserva_y_la_cancelacion() {
    let (avisos, m) = mundo();
    m.equipo.lock().unwrap().push(del_equipo(TOKEN));
    let autor = Uuid::from_u128(9);
    avisos
        .equipo(BARBERIA, CITA, NovedadDeEquipo::Reservada, None)
        .await;
    assert_eq!(*m.excepto.lock().unwrap(), None);
    avisos
        .equipo(BARBERIA, CITA, NovedadDeEquipo::Cancelada, Some(autor))
        .await;
    assert_eq!(*m.excepto.lock().unwrap(), Some(autor));
    let enviados = m.enviados.lock().unwrap().clone();
    assert_eq!(
        enviados[0].1,
        Aviso {
            titulo: "Reserva nueva".into(),
            cuerpo: "Camila, Corte: viernes 1 de enero, 3:00 p. m.".into(),
            cita: CITA,
            ruta: Some("/b/el-corte/panel?fecha=2027-01-01".into()),
        }
    );
    assert_eq!(enviados[1].1.titulo, "Cita cancelada");
    assert_eq!(enviados[1].1.cuerpo, enviados[0].1.cuerpo);
}

#[tokio::test]
async fn un_fallo_no_frena_a_los_demas_del_equipo() {
    let (avisos, m) = mundo();
    for token in [TOKEN, OTRO, "token-de-un-celular-3"] {
        m.equipo.lock().unwrap().push(del_equipo(token));
    }
    m.fallan.lock().unwrap().push(TOKEN.into());
    m.desaparecidos.lock().unwrap().push(OTRO.into());
    avisos
        .equipo(BARBERIA, CITA, NovedadDeEquipo::Reservada, None)
        .await;
    assert_eq!(m.destinos(), ["token-de-un-celular-3"]);
    assert_eq!(*m.olvidados.lock().unwrap(), [OTRO]);
}

#[tokio::test]
async fn el_cambio_de_hora_se_cuenta_con_el_antes_y_el_despues() {
    let (avisos, m) = mundo();
    m.equipo.lock().unwrap().push(del_equipo(TOKEN));
    let barbero = Uuid::from_u128(7);
    let antes = NovedadDeEquipo::HoraCambiada {
        fecha: Fecha::desde_iso("2026-12-31").unwrap(),
        minuto: 540,
        barbero,
    };
    avisos.equipo(BARBERIA, CITA, antes, None).await;
    assert_eq!(*m.tambien.lock().unwrap(), Some(barbero));
    let enviados = m.enviados.lock().unwrap().clone();
    assert_eq!(enviados[0].1.titulo, "Camila cambió la hora");
    assert_eq!(
        enviados[0].1.cuerpo,
        "Corte. Antes: jueves 31 de diciembre, 9:00 a. m. Ahora: viernes 1 de enero, 3:00 p. m."
    );
    assert_eq!(
        enviados[0].1.ruta.as_deref(),
        Some("/b/el-corte/panel?fecha=2027-01-01")
    );
}

#[tokio::test]
async fn reprogramar_mueve_el_recordatorio_sin_avisar_al_cliente() {
    let (avisos, m) = mundo();
    avisos.reprogramar(BARBERIA, CITA).await;
    assert!(m.tareas.lock().unwrap().is_empty());
    m.suscribir(TOKEN);
    avisos.reprogramar(BARBERIA, CITA).await;
    assert_eq!(m.tareas.lock().unwrap().len(), 1);
    assert!(m.enviados.lock().unwrap().is_empty());
}

#[tokio::test]
async fn si_cancela_el_cliente_se_dice_cuantos_esperan() {
    let (avisos, m) = mundo();
    m.equipo.lock().unwrap().push(del_equipo(TOKEN));
    *m.en_espera.lock().unwrap() = 2;
    avisos
        .equipo(BARBERIA, CITA, NovedadDeEquipo::Cancelada, None)
        .await;
    avisos
        .equipo(BARBERIA, CITA, NovedadDeEquipo::Cancelada, Some(CITA))
        .await;
    let cuerpos: Vec<String> = m
        .enviados
        .lock()
        .unwrap()
        .iter()
        .map(|(_, a)| a.cuerpo.clone())
        .collect();
    assert!(cuerpos[0].ends_with(" Hay 2 en espera."), "{}", cuerpos[0]);
    assert!(!cuerpos[1].contains("en espera"), "{}", cuerpos[1]);
}
