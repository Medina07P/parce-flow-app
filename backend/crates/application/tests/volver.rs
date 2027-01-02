//! El recordatorio para volver, con todo de mentira (spec 18).

use std::sync::{Arc, Mutex};

use application::*;
use async_trait::async_trait;
use domain::{Fecha, Historial};
use uuid::Uuid;

const BARBERIA: Uuid = Uuid::from_u128(1);
const CLIENTE: Uuid = Uuid::from_u128(2);
const CITA: Uuid = Uuid::from_u128(3);
const CORTE: Uuid = Uuid::from_u128(4);
const TOKEN: &str = "token-de-un-celular-1";

fn f(texto: &str) -> Fecha {
    Fecha::desde_iso(texto).unwrap()
}

/// Segundos UTC de una hora de Colombia.
fn en(fecha: &str, hora: i64) -> i64 {
    i64::from(f(fecha).dias()) * 86_400 + (hora + 5) * 3600
}

#[derive(Default)]
struct Mundo {
    estado: Mutex<Option<EstadoVolver>>,
    ahora: Mutex<i64>,
    tareas: Mutex<Vec<i64>>,
    enviados: Mutex<Vec<(String, Aviso)>>,
    anotados: Mutex<Vec<(Fecha, u8)>>,
    quitados: Mutex<Vec<String>>,
    destinos: Mutex<Vec<String>>,
    caido: Mutex<bool>,
    desaparecido: Mutex<bool>,
}

impl Mundo {
    fn estado(&self, cambio: impl FnOnce(&mut EstadoVolver)) {
        cambio(self.estado.lock().unwrap().as_mut().unwrap());
    }
    fn programado(&self) -> Option<i64> {
        self.estado.lock().unwrap().as_ref().unwrap().programado
    }
}

struct Falso(Arc<Mundo>);

impl Reloj for Falso {
    fn hoy(&self, _: &str) -> Fecha {
        Fecha::desde_dias(((*self.0.ahora.lock().unwrap() - 5 * 3600) / 86_400) as i32)
    }
    fn ahora(&self, zona: &str, _: i32) -> (Fecha, u16) {
        (self.hoy(zona), 0)
    }
    fn segundos(&self) -> i64 {
        *self.0.ahora.lock().unwrap()
    }
}

#[async_trait]
impl RepositorioVolver for Falso {
    async fn ofrece(&self, _: Uuid) -> Result<bool, ErrorRepositorio> {
        Ok(true)
    }
    async fn ficha(&self, _: Uuid, _: Uuid) -> Result<Option<Uuid>, ErrorRepositorio> {
        Ok(Some(CLIENTE))
    }
    async fn preferencia(&self, _: Uuid, _: Uuid) -> Result<Option<Preferencia>, ErrorRepositorio> {
        Ok(None)
    }
    async fn guardar_permiso(
        &self,
        _: Uuid,
        _: Uuid,
        _: bool,
        _: Option<u8>,
    ) -> Result<(), ErrorRepositorio> {
        Ok(())
    }
    async fn marcar(&self, _: Uuid, _: Uuid, _: &str) -> Result<(), ErrorRepositorio> {
        Ok(())
    }
    async fn estado(&self, _: Uuid, _: Uuid) -> Result<Option<EstadoVolver>, ErrorRepositorio> {
        Ok(self.0.estado.lock().unwrap().clone())
    }
    async fn programado(
        &self,
        _: Uuid,
        _: Uuid,
        cuando: Option<i64>,
    ) -> Result<(), ErrorRepositorio> {
        self.0.estado(|e| e.programado = cuando);
        Ok(())
    }
    async fn destinos(&self, _: Uuid, _: Uuid) -> Result<Vec<DestinoDeVolver>, ErrorRepositorio> {
        Ok(self
            .0
            .destinos
            .lock()
            .unwrap()
            .iter()
            .map(|token| DestinoDeVolver {
                token: token.clone(),
                cita: CITA,
                barbero: "santi".into(),
                servicios: vec![CORTE],
            })
            .collect())
    }
    async fn enviado(
        &self,
        _: Uuid,
        _: Uuid,
        ultima: Fecha,
        numero: u8,
    ) -> Result<(), ErrorRepositorio> {
        self.0.anotados.lock().unwrap().push((ultima, numero));
        let ahora = *self.0.ahora.lock().unwrap();
        self.0.estado(|e| {
            e.historial.enviados.push(numero);
            e.historial.ultimo_envio = Some(ahora);
        });
        Ok(())
    }
}

#[async_trait]
impl RepositorioAvisos for Falso {
    async fn en_espera(&self, _: Uuid, _: Uuid) -> Result<u32, ErrorRepositorio> {
        Ok(0)
    }
    async fn cita(&self, _: Uuid, _: Uuid) -> Result<Option<CitaAviso>, ErrorRepositorio> {
        Ok(None)
    }
    async fn guardar(&self, _: Uuid, _: Uuid, _: &str) -> Result<(), ErrorRepositorio> {
        Ok(())
    }
    async fn quitar(&self, _: Uuid, _: Uuid, token: &str) -> Result<(), ErrorRepositorio> {
        self.0.quitados.lock().unwrap().push(token.into());
        Ok(())
    }
    async fn suscritos(&self, _: Uuid, _: Uuid) -> Result<Vec<Suscrito>, ErrorRepositorio> {
        Ok(Vec::new())
    }
    async fn recordado(&self, _: Uuid, _: Uuid, _: &str, _: i64) -> Result<(), ErrorRepositorio> {
        Ok(())
    }
    async fn equipo(
        &self,
        _: Uuid,
        _: Uuid,
        _: Option<Uuid>,
        _: Option<Uuid>,
    ) -> Result<Vec<AlEquipo>, ErrorRepositorio> {
        Ok(Vec::new())
    }
    async fn olvidar_equipo(&self, _: Uuid, _: Uuid, _: &str) -> Result<(), ErrorRepositorio> {
        Ok(())
    }
}

#[async_trait]
impl EnviadorDeAvisos for Falso {
    async fn enviar(&self, token: &str, aviso: &Aviso) -> Result<Entrega, ErrorAviso> {
        if *self.0.caido.lock().unwrap() {
            return Err(ErrorAviso("caído".into()));
        }
        if *self.0.desaparecido.lock().unwrap() {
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
impl ProgramadorDeVolver for Falso {
    async fn programar_volver(&self, _: Uuid, _: Uuid, cuando: i64) -> Result<(), ErrorAviso> {
        self.0.tareas.lock().unwrap().push(cuando);
        Ok(())
    }
}

/// Va cada 14 días y la última fue el 9 de febrero: el primero sale el 22.
fn mundo() -> (Volver, Arc<Mundo>) {
    let m = Arc::new(Mundo::default());
    *m.ahora.lock().unwrap() = en("2027-02-10", 12);
    *m.estado.lock().unwrap() = Some(EstadoVolver {
        activo: true,
        barberia: "El Corte".into(),
        slug: "el-corte".into(),
        zona_horaria: "America/Bogota".into(),
        paga_hasta: f("2027-12-31"),
        suspendida: false,
        en_prueba: false,
        historial: Historial {
            visitas: vec![f("2027-01-12"), f("2027-01-26"), f("2027-02-09")],
            ..Historial::default()
        },
        programado: None,
    });
    m.destinos.lock().unwrap().push(TOKEN.into());
    let casos = Volver::new(
        Arc::new(Falso(m.clone())),
        Arc::new(Falso(m.clone())),
        Arc::new(Falso(m.clone())),
        Arc::new(Falso(m.clone())),
        Arc::new(Falso(m.clone())),
    );
    (casos, m)
}

/// Programa y adelanta el reloj hasta la hora de la tarea.
async fn hasta_la_tarea(casos: &Volver, m: &Mundo) -> i64 {
    casos.planear(BARBERIA, CLIENTE).await.unwrap();
    let cuando = m.programado().unwrap();
    *m.ahora.lock().unwrap() = cuando;
    cuando
}

#[tokio::test]
async fn programa_la_vispera_una_sola_vez() {
    let (casos, m) = mundo();
    casos.planear(BARBERIA, CLIENTE).await.unwrap();
    casos.planear(BARBERIA, CLIENTE).await.unwrap();
    assert_eq!(*m.tareas.lock().unwrap(), [en("2027-02-22", 10)]);
    assert_eq!(m.programado(), Some(en("2027-02-22", 10)));
}

#[tokio::test]
async fn sin_permiso_o_sin_acceso_no_programa() {
    let (casos, m) = mundo();
    m.estado(|e| e.activo = false);
    casos.planear(BARBERIA, CLIENTE).await.unwrap();
    m.estado(|e| {
        e.activo = true;
        e.suspendida = true;
    });
    casos.planear(BARBERIA, CLIENTE).await.unwrap();
    assert!(m.tareas.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_mas_de_29_dias_programa_un_tramo() {
    let (casos, m) = mundo();
    m.estado(|e| e.historial.semanas = Some(8));
    casos.planear(BARBERIA, CLIENTE).await.unwrap();
    assert_eq!(
        *m.tareas.lock().unwrap(),
        [en("2027-02-10", 12) + 29 * 86_400]
    );
}

#[tokio::test]
async fn una_tarea_reemplazada_no_envia() {
    let (casos, m) = mundo();
    let cuando = hasta_la_tarea(&casos, &m).await;
    casos.ejecutar(BARBERIA, CLIENTE, cuando - 1).await.unwrap();
    assert!(m.enviados.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_la_hora_envia_anota_y_programa_el_segundo() {
    let (casos, m) = mundo();
    let cuando = hasta_la_tarea(&casos, &m).await;
    casos.ejecutar(BARBERIA, CLIENTE, cuando).await.unwrap();
    // La cola puede entregar dos veces.
    casos.ejecutar(BARBERIA, CLIENTE, cuando).await.unwrap();

    let enviados = m.enviados.lock().unwrap();
    assert_eq!(enviados.len(), 1);
    let (token, aviso) = &enviados[0];
    assert_eq!(token, TOKEN);
    assert_eq!(aviso.titulo, "El Corte");
    assert_eq!(aviso.cuerpo, "¿Agendamos tu próximo corte?");
    assert_eq!(
        aviso.ruta.as_deref(),
        Some(format!("/b/el-corte?barbero=santi&servicios={CORTE}").as_str())
    );
    assert_eq!(*m.anotados.lock().unwrap(), [(f("2027-02-09"), 1)]);
    assert_eq!(m.programado(), Some(en("2027-03-09", 10)));
}

#[tokio::test]
async fn con_el_envio_caido_falla_y_no_anota() {
    let (casos, m) = mundo();
    let cuando = hasta_la_tarea(&casos, &m).await;
    *m.caido.lock().unwrap() = true;
    assert!(casos.ejecutar(BARBERIA, CLIENTE, cuando).await.is_err());
    assert!(m.anotados.lock().unwrap().is_empty());
    // Sigue siendo la tarea viva: el reintento la vuelve a encontrar.
    assert_eq!(m.programado(), Some(cuando));
}

#[tokio::test]
async fn sin_dispositivos_vivos_no_anota_ni_insiste() {
    let (casos, m) = mundo();
    let cuando = hasta_la_tarea(&casos, &m).await;
    *m.desaparecido.lock().unwrap() = true;
    casos.ejecutar(BARBERIA, CLIENTE, cuando).await.unwrap();
    assert_eq!(*m.quitados.lock().unwrap(), [TOKEN]);
    assert!(m.anotados.lock().unwrap().is_empty());
    assert_eq!(m.programado(), None);
    assert_eq!(m.tareas.lock().unwrap().len(), 1);
}
