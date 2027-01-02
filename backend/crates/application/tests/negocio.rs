//! Avisos al superadministrador y de fin de prueba (spec 20 §6 y §11), con todo falso.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use application::*;
use async_trait::async_trait;
use domain::Fecha;
use uuid::Uuid;

const BARBERIA: Uuid = Uuid::from_u128(1);
const JEFE: &str = "jefe@correo.com";
const DISPOSITIVO: &str = "token-de-un-celular-1";

struct RelojFijo;

impl Reloj for RelojFijo {
    fn hoy(&self, _: &str) -> Fecha {
        Fecha::desde_iso("2027-01-01").unwrap()
    }
    fn ahora(&self, zona: &str, _: i32) -> (Fecha, u16) {
        (self.hoy(zona), 0)
    }
    fn segundos(&self) -> i64 {
        i64::from(self.hoy("").dias()) * 86_400
    }
    fn zona_valida(&self, _: &str) -> bool {
        true
    }
}

struct Verificador;

#[async_trait]
impl VerificadorIdentidad for Verificador {
    async fn verificar(&self, token: &str) -> Result<IdentidadExterna, TokenInvalido> {
        Ok(IdentidadExterna {
            uid: "uid".into(),
            correo: token.into(),
            nombre: String::new(),
            correo_verificado: true,
        })
    }
}

/// Solo `JEFE` es superadministrador.
struct Cuentas;

#[async_trait]
impl RepositorioIdentidad for Cuentas {
    async fn conocido(&self, _: &str) -> Result<bool, ErrorRepositorio> {
        Ok(true)
    }
    async fn registrar(&self, i: &IdentidadExterna) -> Result<Usuario, ErrorRepositorio> {
        Ok(Usuario {
            id: Uuid::nil(),
            correo: i.correo.clone(),
            nombre: String::new(),
            es_superadmin: i.correo == JEFE,
        })
    }
    async fn membresias(&self, _: Uuid) -> Result<Vec<Membresia>, ErrorRepositorio> {
        unreachable!()
    }
    async fn barberia_de(
        &self,
        _: Uuid,
        _: Uuid,
    ) -> Result<Option<BarberiaDeUsuario>, ErrorRepositorio> {
        unreachable!()
    }
}

#[derive(Default)]
struct Mundo {
    enviados: Mutex<Vec<(String, Aviso)>>,
    programadas: Mutex<Vec<(Uuid, Fecha, i64)>>,
    guardados: Mutex<Vec<String>>,
    desaparecidos: Mutex<Vec<String>>,
    olvidados: Mutex<Vec<String>>,
    falla_envio: AtomicBool,
}

struct Falso(Arc<Mundo>);

#[async_trait]
impl RepositorioNegocio for Falso {
    async fn dispositivos_de_admin(&self) -> Result<Vec<String>, ErrorRepositorio> {
        Ok(Vec::new())
    }
    async fn guardar_admin(&self, _: Uuid, token: &str) -> Result<(), ErrorRepositorio> {
        self.0.guardados.lock().unwrap().push(token.into());
        Ok(())
    }
    async fn quitar_admin(&self, _: Uuid, token: &str) -> Result<(), ErrorRepositorio> {
        self.0.guardados.lock().unwrap().retain(|t| t != token);
        Ok(())
    }
    async fn de_admin(&self, _: Uuid) -> Result<Vec<DestinoAdmin>, ErrorRepositorio> {
        Ok(vec![DestinoAdmin {
            token: "jefe".into(),
            nombre: "El Corte".into(),
        }])
    }
    async fn olvidar_admin(&self, token: &str) -> Result<(), ErrorRepositorio> {
        self.0.olvidados.lock().unwrap().push(token.into());
        Ok(())
    }
}

#[async_trait]
impl RepositorioPrueba for Falso {
    async fn del_dueno(&self, _: Uuid, _: Fecha) -> Result<Vec<DestinoPrueba>, ErrorRepositorio> {
        Ok(["nuevo", "viejo"]
            .map(|token| DestinoPrueba {
                token: token.into(),
                slug: "el-corte".into(),
                nombre: "El Corte".into(),
            })
            .into())
    }
    async fn olvidar(&self, _: Uuid, token: &str) -> Result<(), ErrorRepositorio> {
        self.0.olvidados.lock().unwrap().push(token.into());
        Ok(())
    }
}

#[async_trait]
impl EnviadorDeAvisos for Falso {
    async fn enviar(&self, token: &str, aviso: &Aviso) -> Result<Entrega, ErrorAviso> {
        if self.0.falla_envio.load(Ordering::SeqCst) {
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
impl ProgramadorDeFinDePrueba for Falso {
    async fn programar_fin(
        &self,
        barberia: Uuid,
        hasta: Fecha,
        cuando: i64,
    ) -> Result<(), ErrorAviso> {
        self.0
            .programadas
            .lock()
            .unwrap()
            .push((barberia, hasta, cuando));
        Ok(())
    }
}

fn montar() -> (Arc<Mundo>, AvisosDeNegocio) {
    let m = Arc::new(Mundo::default());
    let identidades = Arc::new(Identidades::new(
        Arc::new(Verificador),
        Arc::new(Cuentas),
        Arc::new(RelojFijo),
    ));
    let casos = AvisosDeNegocio::new(
        identidades,
        Arc::new(Falso(m.clone())),
        Arc::new(Falso(m.clone())),
        Arc::new(Falso(m.clone())),
        Arc::new(Falso(m.clone())),
        Arc::new(RelojFijo),
    );
    (m, casos)
}

fn fecha(texto: &str) -> Fecha {
    Fecha::desde_iso(texto).unwrap()
}

#[tokio::test]
async fn una_barberia_nueva_avisa_con_su_nombre_y_programa_el_penultimo_dia() {
    let (mundo, casos) = montar();
    let hasta = fecha("2027-01-07");
    casos.registrada(BARBERIA, hasta).await;
    let enviados = mundo.enviados.lock().unwrap();
    assert_eq!(enviados[0].1.titulo, "Barbería nueva");
    assert_eq!(enviados[0].1.cuerpo, "El Corte");
    assert_eq!(enviados[0].1.ruta.as_deref(), Some("/admin"));
    // El 6 de enero a las 15:00 UTC (10:00 en Colombia).
    let cuando = i64::from(hasta.dias() - 1) * 86_400 + 15 * 3600;
    assert_eq!(
        *mundo.programadas.lock().unwrap(),
        [(BARBERIA, hasta, cuando)]
    );
}

#[tokio::test]
async fn un_envio_que_falla_no_impide_programar() {
    let (mundo, casos) = montar();
    mundo.falla_envio.store(true, Ordering::SeqCst);
    casos.registrada(BARBERIA, fecha("2027-01-07")).await;
    assert_eq!(mundo.programadas.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn pedir_premium_avisa_y_la_creada_por_administracion_solo_programa() {
    let (mundo, casos) = montar();
    casos.pidio_premium(BARBERIA).await;
    casos.creada(BARBERIA, fecha("2027-01-07")).await;
    let enviados = mundo.enviados.lock().unwrap();
    assert_eq!(enviados.len(), 1);
    assert_eq!(enviados[0].1.titulo, "Pidió premium");
    assert_eq!(mundo.programadas.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn el_fin_de_prueba_llega_al_dueno_y_olvida_el_celular_que_ya_no_existe() {
    let (mundo, casos) = montar();
    mundo.desaparecidos.lock().unwrap().push("viejo".into());
    casos
        .fin_de_prueba(BARBERIA, fecha("2027-01-07"))
        .await
        .unwrap();
    let enviados = mundo.enviados.lock().unwrap();
    assert_eq!(enviados[0].1.titulo, "Mañana termina tu prueba");
    assert_eq!(enviados[0].1.ruta.as_deref(), Some("/b/el-corte/mas"));
    assert_eq!(*mundo.olvidados.lock().unwrap(), ["viejo"]);
}

#[tokio::test]
async fn solo_el_superadmin_activa_sus_avisos() {
    let (mundo, casos) = montar();
    assert!(casos.activar("ana@correo.com", DISPOSITIVO).await.is_err());
    casos.activar(JEFE, DISPOSITIVO).await.unwrap();
    assert_eq!(*mundo.guardados.lock().unwrap(), [DISPOSITIVO]);
}
