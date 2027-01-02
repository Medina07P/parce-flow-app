//! Cuándo y a quién se avisa un premio.

use std::sync::{Arc, Mutex};

use application::*;
use async_trait::async_trait;
use domain::Fecha;
use uuid::Uuid;

/// Segundos UTC del lunes 2027-01-04 a esa hora de Colombia.
fn lunes_a_las(hora: i64) -> i64 {
    i64::from(Fecha::desde_iso("2027-01-04").unwrap().dias()) * 86_400 + (hora + 5) * 3600
}

#[derive(Default)]
struct Mundo {
    ahora: i64,
    enviados: Mutex<Vec<(String, String, String)>>,
    tareas: Mutex<Vec<i64>>,
    avisados: Mutex<u32>,
    quitados: Mutex<Vec<String>>,
    caido: bool,
}

struct Falso(Arc<Mundo>);

impl Reloj for Falso {
    fn hoy(&self, _: &str) -> Fecha {
        Fecha::desde_iso("2027-01-04").unwrap()
    }
    fn ahora(&self, zona: &str, _: i32) -> (Fecha, u16) {
        (self.hoy(zona), 0)
    }
    fn segundos(&self) -> i64 {
        self.0.ahora
    }
}

impl FirmaDeEnlaces for Falso {
    fn codigo(&self, _: Uuid, _: Uuid) -> String {
        "codigo".into()
    }
    fn leer(&self, _: &str) -> Option<(Uuid, Uuid)> {
        Some((Uuid::nil(), Uuid::nil()))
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
        Ok(vec![])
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
        Ok(vec![])
    }
    async fn olvidar_equipo(&self, _: Uuid, _: Uuid, _: &str) -> Result<(), ErrorRepositorio> {
        Ok(())
    }
}

#[async_trait]
impl RepositorioPremios for Falso {
    async fn aceptar(&self, _: Uuid, _: Uuid, _: &str, _: bool) -> Result<(), ErrorRepositorio> {
        Ok(())
    }
    async fn por_avisar(&self, _: Uuid, _: Uuid) -> Result<Option<Uuid>, ErrorRepositorio> {
        Ok(Some(Uuid::nil()))
    }
    async fn destinos(&self, _: Uuid, _: Uuid) -> Result<Vec<DestinoDePremio>, ErrorRepositorio> {
        Ok(["vivo", "desaparecido"]
            .map(|token| DestinoDePremio {
                barberia: "El Corte".into(),
                token: token.into(),
                cita: Uuid::nil(),
            })
            .into())
    }
    async fn avisado(&self, _: Uuid, _: Uuid) -> Result<(), ErrorRepositorio> {
        *self.0.avisados.lock().unwrap() += 1;
        Ok(())
    }
}

#[async_trait]
impl ProgramadorDePremios for Falso {
    async fn programar_premio(&self, _: Uuid, _: Uuid, cuando: i64) -> Result<(), ErrorAviso> {
        self.0.tareas.lock().unwrap().push(cuando);
        Ok(())
    }
}

#[async_trait]
impl ProgramadorDeRecordatorios for Falso {
    async fn programar(&self, _: &Tarea, _: i64) -> Result<(), ErrorAviso> {
        Ok(())
    }
}

#[async_trait]
impl EnviadorDeAvisos for Falso {
    async fn enviar(&self, token: &str, aviso: &Aviso) -> Result<Entrega, ErrorAviso> {
        if self.0.caido {
            return Err(ErrorAviso("caído".into()));
        }
        if token == "desaparecido" {
            return Ok(Entrega::Desaparecida);
        }
        self.0.enviados.lock().unwrap().push((
            token.into(),
            aviso.titulo.clone(),
            aviso.cuerpo.clone(),
        ));
        Ok(Entrega::Entregada)
    }
}

fn avisos(ahora: i64, caido: bool) -> (Avisos, Arc<Mundo>) {
    let mundo = Arc::new(Mundo {
        ahora,
        caido,
        ..Mundo::default()
    });
    let falso = || Arc::new(Falso(mundo.clone()));
    let casos =
        Avisos::new(falso(), falso(), falso(), falso(), falso()).con_premios(falso(), falso());
    (casos, mundo)
}

#[tokio::test]
async fn al_ganarlo_se_programa_en_horario_permitido() {
    let (casos, mundo) = avisos(lunes_a_las(21), false);
    casos.premio(Uuid::nil(), Uuid::nil()).await;
    assert_eq!(*mundo.tareas.lock().unwrap(), [lunes_a_las(24 + 7)]);
}

#[tokio::test]
async fn se_envia_solo_con_la_barberia_y_una_sola_vez() {
    let (casos, mundo) = avisos(lunes_a_las(10), false);
    casos.avisar_premio(Uuid::nil(), Uuid::nil()).await.unwrap();
    assert_eq!(
        *mundo.enviados.lock().unwrap(),
        [("vivo".into(), "El Corte".into(), "Tienes un premio.".into())]
    );
    assert_eq!(*mundo.quitados.lock().unwrap(), ["desaparecido"]);
    assert_eq!(*mundo.avisados.lock().unwrap(), 1);
}

#[tokio::test]
async fn fuera_de_horario_se_reprograma_y_con_fallo_se_reintenta() {
    let (casos, mundo) = avisos(lunes_a_las(21), false);
    casos.avisar_premio(Uuid::nil(), Uuid::nil()).await.unwrap();
    assert!(mundo.enviados.lock().unwrap().is_empty());
    assert_eq!(*mundo.tareas.lock().unwrap(), [lunes_a_las(24 + 7)]);

    let (casos, mundo) = avisos(lunes_a_las(10), true);
    assert!(casos.avisar_premio(Uuid::nil(), Uuid::nil()).await.is_err());
    assert_eq!(*mundo.avisados.lock().unwrap(), 0);
}
