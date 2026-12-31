//! El enlace de la cita, con un repositorio falso.

use std::sync::{Arc, Mutex};

use application::{
    AccionEnlace, AvisosDeCambios, CalificacionHecha, CambioDeCita, CitaEnlace, Enlaces,
    ErrorAcceso, ErrorRepositorio, FirmaDeEnlaces, NovedadDeEquipo, Reloj, RepositorioEnlace,
};
use async_trait::async_trait;
use domain::{Calificable, EstadoCita, Fecha, QuienCancela};
use uuid::Uuid;

const BARBERIA: Uuid = Uuid::from_u128(1);
const CITA: Uuid = Uuid::from_u128(2);
const INICIO: &str = "2026-12-29T20:00:00Z";

fn dia(fecha: &str) -> Fecha {
    Fecha::desde_iso(fecha).unwrap()
}

/// Hoy es el 29; `ahora` es el minuto del día.
struct RelojFijo {
    ahora: u16,
}

impl Reloj for RelojFijo {
    fn hoy(&self, _: &str) -> Fecha {
        dia("2026-12-29")
    }
    fn ahora(&self, _: &str, adelanto_min: i32) -> (Fecha, u16) {
        let total = i32::from(self.ahora) + adelanto_min;
        (
            dia("2026-12-29").mas_dias(total / 1440),
            (total % 1440) as u16,
        )
    }
}

struct Firma;

impl FirmaDeEnlaces for Firma {
    fn codigo(&self, _: Uuid, _: Uuid) -> String {
        "bueno".into()
    }
    fn leer(&self, codigo: &str) -> Option<(Uuid, Uuid)> {
        (codigo == "bueno").then_some((BARBERIA, CITA))
    }
}

/// La cita es hoy a las 15:00 y el plazo, de dos horas.
fn cita() -> CitaEnlace {
    CitaEnlace {
        logo: None,
        fondo: None,
        paleta: "chiva".into(),
        direccion: String::new(),
        mapa: None,
        slug: "el-corte".into(),
        barberia: "El Corte".into(),
        whatsapp: None,
        zona_horaria: "America/Bogota".into(),
        moneda: "COP".into(),
        plazo_h: 2,
        senal: Uuid::from_u128(3),
        nombre: "Camila".into(),
        servicio_id: Uuid::from_u128(4),
        servicios: vec![Uuid::from_u128(4)],
        servicio: "Corte".into(),
        barbero_id: Uuid::from_u128(5),
        barbero: "Santiago".into(),
        precio: 20_000,
        duracion_min: 30,
        fecha: dia("2026-12-29"),
        inicio: 900,
        inicio_utc: INICIO.into(),
        estado: EstadoCita::Confirmada,
        cancelada_por: None,
        asiste: false,
        movida: false,
        paga_hasta: dia("2027-01-31"),
        suspendida: false,
        en_prueba: false,
        calificacion: None,
    }
}

struct Repo(Mutex<CitaEnlace>, Mutex<u32>);

#[async_trait]
impl RepositorioEnlace for Repo {
    async fn citas(
        &self,
        _: Uuid,
        citas: &[Uuid],
    ) -> Result<Vec<(Uuid, CitaEnlace)>, ErrorRepositorio> {
        Ok(citas
            .iter()
            .filter(|id| **id == CITA)
            .map(|id| (*id, self.0.lock().unwrap().clone()))
            .collect())
    }
    async fn aplicar(
        &self,
        _: Uuid,
        _: Uuid,
        accion: AccionEnlace,
        _: &str,
    ) -> Result<bool, ErrorRepositorio> {
        *self.1.lock().unwrap() += 1;
        let mut cita = self.0.lock().unwrap();
        match accion {
            AccionEnlace::Asistir => cita.asiste = true,
            AccionEnlace::Cancelar => {
                cita.estado = EstadoCita::Cancelada;
                cita.cancelada_por = Some(QuienCancela::Cliente);
            }
        }
        Ok(true)
    }
    async fn calificar(
        &self,
        _: Uuid,
        _: Uuid,
        estrellas: u8,
        comentario: &str,
    ) -> Result<bool, ErrorRepositorio> {
        *self.1.lock().unwrap() += 1;
        self.0.lock().unwrap().calificacion = Some(CalificacionHecha {
            estrellas,
            comentario: comentario.into(),
        });
        Ok(true)
    }
}

fn casos(ahora: u16, cita: CitaEnlace) -> (Enlaces, Arc<Repo>) {
    let repo = Arc::new(Repo(Mutex::new(cita), Mutex::new(0)));
    let enlaces = Enlaces::new(repo.clone(), Arc::new(Firma), Arc::new(RelojFijo { ahora }));
    (enlaces, repo)
}

#[tokio::test]
async fn un_codigo_ajeno_no_abre_nada() {
    let (enlaces, _) = casos(600, cita());
    assert!(matches!(
        enlaces.ver("otro").await,
        Err(ErrorAcceso::CitaNoEncontrada)
    ));
}

#[tokio::test]
async fn antes_del_plazo_se_confirma_y_se_cancela_una_sola_vez() {
    let (enlaces, repo) = casos(600, cita());
    let vista = enlaces.ver("bueno").await.unwrap();
    assert!(vista.en_plazo && !vista.pasada);
    assert_eq!(vista.cancelar_hasta, (dia("2026-12-29"), 780));
    assert!(
        enlaces
            .confirmar("bueno", INICIO)
            .await
            .unwrap()
            .cita
            .asiste
    );
    enlaces.confirmar("bueno", INICIO).await.unwrap();
    let cancelada = enlaces.cancelar("bueno", INICIO).await.unwrap();
    assert_eq!(cancelada.cita.estado, EstadoCita::Cancelada);
    enlaces.cancelar("bueno", INICIO).await.unwrap();
    assert_eq!(*repo.1.lock().unwrap(), 2);
}

#[tokio::test]
async fn el_plazo_se_cumple_al_minuto() {
    let (enlaces, _) = casos(780, cita());
    assert!(enlaces.ver("bueno").await.unwrap().en_plazo);
    let (enlaces, repo) = casos(781, cita());
    assert!(matches!(
        enlaces.cancelar("bueno", INICIO).await,
        Err(ErrorAcceso::PlazoVencido)
    ));
    assert_eq!(*repo.1.lock().unwrap(), 0);
    assert!(
        enlaces
            .confirmar("bueno", INICIO)
            .await
            .unwrap()
            .cita
            .asiste
    );
}

#[tokio::test]
async fn una_cita_pasada_solo_se_consulta() {
    let (enlaces, _) = casos(900, cita());
    assert!(enlaces.ver("bueno").await.unwrap().pasada);
    for resultado in [
        enlaces.confirmar("bueno", INICIO).await,
        enlaces.cancelar("bueno", INICIO).await,
    ] {
        assert!(matches!(resultado, Err(ErrorAcceso::CitaCambio)));
    }
}

#[tokio::test]
async fn no_se_actua_sobre_una_hora_que_no_se_vio() {
    let (enlaces, repo) = casos(600, cita());
    let vieja = "2026-12-28T20:00:00Z";
    for resultado in [
        enlaces.confirmar("bueno", vieja).await,
        enlaces.cancelar("bueno", vieja).await,
    ] {
        assert!(matches!(resultado, Err(ErrorAcceso::CitaCambio)));
    }
    assert_eq!(*repo.1.lock().unwrap(), 0);
}

/// La cita ya atendida, de hace tantos días.
fn atendida(dias: i32) -> CitaEnlace {
    CitaEnlace {
        estado: EstadoCita::Completada,
        fecha: dia("2026-12-29").mas_dias(-dias),
        ..cita()
    }
}

#[tokio::test]
async fn se_califica_una_vez_y_repetir_devuelve_la_primera() {
    let (enlaces, repo) = casos(600, atendida(0));
    let antes = enlaces.ver("bueno").await.unwrap();
    assert_eq!(antes.calificable, Calificable::Disponible);
    let vista = enlaces.calificar("bueno", 4, "  Bien ").await.unwrap();
    assert_eq!(vista.calificable, Calificable::Hecha);
    assert_eq!(vista.cita.calificacion.unwrap().comentario, "Bien");
    let otra = enlaces.calificar("bueno", 1, "Mal").await.unwrap();
    assert_eq!(otra.cita.calificacion.unwrap().estrellas, 4);
    assert_eq!(*repo.1.lock().unwrap(), 1);
}

#[tokio::test]
async fn no_se_califica_lo_que_no_toca() {
    let no_atendida = cita();
    let suspendida = CitaEnlace {
        suspendida: true,
        en_prueba: false,
        ..atendida(1)
    };
    for (caso, esperado) in [
        (no_atendida, "cita_no_calificable"),
        (suspendida, "cita_no_calificable"),
        (atendida(31), "plazo_vencido"),
    ] {
        let (enlaces, repo) = casos(600, caso);
        let error = enlaces.calificar("bueno", 5, "").await.err().unwrap();
        let visto = match error {
            ErrorAcceso::CitaNoCalificable => "cita_no_calificable",
            ErrorAcceso::PlazoVencido => "plazo_vencido",
            _ => "otro",
        };
        assert_eq!(visto, esperado);
        assert_eq!(*repo.1.lock().unwrap(), 0);
    }
}

#[tokio::test]
async fn no_entran_datos_fuera_de_rango() {
    let (enlaces, repo) = casos(600, atendida(1));
    let largo = "a".repeat(281);
    for (estrellas, comentario, campo) in [
        (0, "", "estrellas"),
        (6, "", "estrellas"),
        (5, largo.as_str(), "comentario"),
    ] {
        let resultado = enlaces.calificar("bueno", estrellas, comentario).await;
        assert!(matches!(resultado, Err(ErrorAcceso::DatoNoValido(c)) if c == campo));
    }
    assert!(matches!(
        enlaces.calificar("otro", 5, "").await,
        Err(ErrorAcceso::CitaNoEncontrada)
    ));
    assert_eq!(*repo.1.lock().unwrap(), 0);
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
async fn al_equipo_se_le_cuenta_solo_la_cancelacion_recien_hecha() {
    let oido = Arc::new(AlEquipoOido::default());
    let (enlaces, _) = casos(600, cita());
    let enlaces = enlaces.con_avisos(oido.clone());
    enlaces.confirmar("bueno", INICIO).await.unwrap();
    enlaces.cancelar("bueno", INICIO).await.unwrap();
    enlaces.cancelar("bueno", INICIO).await.unwrap();
    assert_eq!(
        *oido.0.lock().unwrap(),
        [(CITA, NovedadDeEquipo::Cancelada, None)]
    );
}
