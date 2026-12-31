use std::sync::{Arc, Mutex};

use application::*;
use async_trait::async_trait;
use domain::{EstadoBarberia, Fecha, Rol};
use uuid::Uuid;

const HOY: i32 = 20_000;

struct Verificador {
    verificado: bool,
}

#[async_trait]
impl VerificadorIdentidad for Verificador {
    async fn verificar(&self, token: &str) -> Result<IdentidadExterna, TokenInvalido> {
        if token != "bueno" {
            return Err(TokenInvalido);
        }
        Ok(IdentidadExterna {
            uid: "uid-1".into(),
            correo: " Ana@Correo.com ".into(),
            nombre: "Ana".into(),
            correo_verificado: self.verificado,
        })
    }
}

struct RelojFijo;

impl Reloj for RelojFijo {
    fn ahora(&self, zona_horaria: &str, _: i32) -> (Fecha, u16) {
        (self.hoy(zona_horaria), 0)
    }
    fn hoy(&self, _: &str) -> Fecha {
        Fecha::desde_dias(HOY)
    }
}

#[derive(Default)]
struct Repositorio {
    conocido: bool,
    barberia: Option<BarberiaDeUsuario>,
    registrados: Mutex<Vec<String>>,
}

#[async_trait]
impl RepositorioIdentidad for Repositorio {
    async fn conocido(&self, _: &str) -> Result<bool, ErrorRepositorio> {
        Ok(self.conocido)
    }
    async fn registrar(&self, i: &IdentidadExterna) -> Result<Usuario, ErrorRepositorio> {
        self.registrados.lock().unwrap().push(i.correo.clone());
        Ok(Usuario {
            id: Uuid::new_v4(),
            correo: i.correo.clone(),
            nombre: i.nombre.clone(),
            es_superadmin: false,
        })
    }
    async fn membresias(&self, _: Uuid) -> Result<Vec<Membresia>, ErrorRepositorio> {
        Ok(vec![])
    }
    async fn barberia_de(
        &self,
        _: Uuid,
        _: Uuid,
    ) -> Result<Option<BarberiaDeUsuario>, ErrorRepositorio> {
        Ok(self.barberia.clone())
    }
}

fn barberia(atraso: i32, suspendida: bool) -> BarberiaDeUsuario {
    BarberiaDeUsuario {
        id: Uuid::new_v4(),
        slug: "el-corte".into(),
        nombre: "El Corte".into(),
        zona_horaria: "America/Bogota".into(),
        moneda: "COP".into(),
        paga_hasta: Fecha::desde_dias(HOY - atraso),
        suspendida,
        en_prueba: false,
        pidio_premium: false,
        rol: Rol::Dueno,
    }
}

fn casos(repositorio: Arc<Repositorio>, verificado: bool) -> Identidades {
    Identidades::new(
        Arc::new(Verificador { verificado }),
        repositorio,
        Arc::new(RelojFijo),
    )
}

#[tokio::test]
async fn rechaza_un_token_malo_y_un_correo_sin_verificar() {
    let repo = Arc::new(Repositorio::default());
    let malo = casos(repo.clone(), true).yo("malo").await;
    assert!(matches!(malo, Err(ErrorAcceso::SinSesion)));
    let sin_verificar = casos(repo, false).yo("bueno").await;
    assert!(matches!(
        sin_verificar,
        Err(ErrorAcceso::CorreoSinVerificar)
    ));
}

#[tokio::test]
async fn no_registra_a_quien_no_fue_invitado() {
    let repo = Arc::new(Repositorio::default());
    let yo = casos(repo.clone(), true).yo("bueno").await.unwrap();
    assert!(yo.barberias.is_empty() && !yo.es_superadmin);
    assert!(repo.registrados.lock().unwrap().is_empty());
}

#[tokio::test]
async fn registra_al_invitado_con_el_correo_en_minusculas() {
    let repo = Arc::new(Repositorio {
        conocido: true,
        ..Default::default()
    });
    casos(repo.clone(), true).yo("bueno").await.unwrap();
    assert_eq!(*repo.registrados.lock().unwrap(), ["ana@correo.com"]);
}

#[tokio::test]
async fn el_panel_muestra_el_estado_y_bloquea_la_suspendida() {
    let abrir = |b: Option<BarberiaDeUsuario>| async move {
        let repo = Arc::new(Repositorio {
            conocido: true,
            barberia: b,
            ..Default::default()
        });
        casos(repo, true).panel("bueno", Uuid::new_v4()).await
    };
    let vencida = abrir(Some(barberia(9, false))).await.unwrap();
    assert_eq!(vencida.estado, EstadoBarberia::Vencida);
    assert!(matches!(
        abrir(Some(barberia(0, true))).await,
        Err(ErrorAcceso::BarberiaSuspendida)
    ));
    assert!(matches!(abrir(None).await, Err(ErrorAcceso::NoEncontrada)));
}

#[tokio::test]
async fn el_panel_cuenta_los_dias_de_prueba() {
    let abrir = |atraso| async move {
        let repo = Arc::new(Repositorio {
            conocido: true,
            barberia: Some(BarberiaDeUsuario {
                en_prueba: true,
                ..barberia(atraso, false)
            }),
            ..Default::default()
        });
        casos(repo, true)
            .panel("bueno", Uuid::new_v4())
            .await
            .unwrap()
    };
    let quedan = abrir(-2).await;
    assert!(quedan.en_prueba);
    assert_eq!(quedan.dias_prueba, Some(3));
    let vencida = abrir(1).await;
    assert_eq!(vencida.dias_prueba, None);
    assert_eq!(vencida.estado, EstadoBarberia::Vencida);
}
