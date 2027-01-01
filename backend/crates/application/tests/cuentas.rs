//! La cuenta del cliente (spec 16), con repositorios falsos.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use application::{
    AUTORIZACION_VERSION, AccionEnlace, AlmacenDeImagenes, CalificacionHecha, CitaEnlace, Corte,
    CuentaCliente, Cuentas, DatosCuenta, Enlaces, ErrorAcceso, ErrorRepositorio, FirmaDeEnlaces,
    FotoCliente, IdentidadExterna, Reloj, RepositorioCuentas, RepositorioEnlace, TipoFoto,
    TokenInvalido, VerificadorIdentidad,
};
use async_trait::async_trait;
use domain::{EstadoCita, Fecha, TipoImagen};
use uuid::Uuid;

fn dia(fecha: &str) -> Fecha {
    Fecha::desde_iso(fecha).unwrap()
}

/// Hoy es el 29 a las 10:00.
struct RelojFijo;

impl Reloj for RelojFijo {
    fn hoy(&self, _: &str) -> Fecha {
        dia("2026-12-29")
    }
    fn ahora(&self, _: &str, adelanto_min: i32) -> (Fecha, u16) {
        let total = 600 + adelanto_min;
        (
            dia("2026-12-29").mas_dias(total / 1440),
            (total % 1440) as u16,
        )
    }
}

/// El código lleva los dos números: `1-7`.
struct Firma;

impl FirmaDeEnlaces for Firma {
    fn codigo(&self, barberia: Uuid, cita: Uuid) -> String {
        format!("{}-{}", barberia.as_u128(), cita.as_u128())
    }
    fn leer(&self, codigo: &str) -> Option<(Uuid, Uuid)> {
        let (b, c) = codigo.split_once('-')?;
        Some((
            Uuid::from_u128(b.parse().ok()?),
            Uuid::from_u128(c.parse().ok()?),
        ))
    }
}

/// El token es el uid; el correo nunca está verificado.
struct Verificador;

#[async_trait]
impl VerificadorIdentidad for Verificador {
    async fn verificar(&self, token: &str) -> Result<IdentidadExterna, TokenInvalido> {
        if token == "malo" {
            return Err(TokenInvalido);
        }
        Ok(IdentidadExterna {
            uid: token.into(),
            correo: "leo@b.co".into(),
            nombre: String::new(),
            correo_verificado: false,
        })
    }
}

fn cita(fecha: &str, inicio: u16, estado: EstadoCita) -> CitaEnlace {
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
        nombre: "Leo".into(),
        servicio_id: Uuid::from_u128(4),
        servicios: vec![Uuid::from_u128(4)],
        servicio: "Corte".into(),
        barbero_id: Uuid::from_u128(5),
        barbero: "Santiago".into(),
        precio: 20_000,
        duracion_min: 30,
        fecha: dia(fecha),
        inicio,
        inicio_utc: format!("{fecha}T{:02}:{:02}:00Z", inicio / 60, inicio % 60),
        estado,
        cancelada_por: None,
        asiste: false,
        movida: false,
        paga_hasta: dia("2027-01-31"),
        suspendida: false,
        en_prueba: false,
        calificacion: None,
    }
}

/// Las citas por (barbería, cita).
#[derive(Default)]
struct RepoEnlace(Mutex<BTreeMap<(Uuid, Uuid), CitaEnlace>>);

impl RepoEnlace {
    fn poner(&self, barberia: u128, id: u128, cita: CitaEnlace) {
        let clave = (Uuid::from_u128(barberia), Uuid::from_u128(id));
        self.0.lock().unwrap().insert(clave, cita);
    }
}

#[async_trait]
impl RepositorioEnlace for RepoEnlace {
    async fn citas(
        &self,
        barberia: Uuid,
        citas: &[Uuid],
    ) -> Result<Vec<(Uuid, CitaEnlace)>, ErrorRepositorio> {
        let todas = self.0.lock().unwrap();
        Ok(citas
            .iter()
            .filter_map(|id| Some((*id, todas.get(&(barberia, *id))?.clone())))
            .collect())
    }
    async fn aplicar(
        &self,
        _: Uuid,
        _: Uuid,
        _: AccionEnlace,
        _: &str,
    ) -> Result<bool, ErrorRepositorio> {
        unreachable!("la cuenta no actúa sobre la cita")
    }
    async fn calificar(&self, _: Uuid, _: Uuid, _: u8, _: &str) -> Result<bool, ErrorRepositorio> {
        unreachable!("la cuenta no califica")
    }
}

#[derive(Default)]
struct Almacen(Mutex<BTreeMap<String, Vec<u8>>>);

#[async_trait]
impl AlmacenDeImagenes for Almacen {
    async fn guardar(&self, tipo: TipoImagen, bytes: &[u8]) -> Result<String, ErrorRepositorio> {
        let nombre = format!("{}.{}", Uuid::new_v4(), tipo.extension());
        self.0
            .lock()
            .unwrap()
            .insert(nombre.clone(), bytes.to_vec());
        Ok(nombre)
    }
    async fn leer(&self, nombre: &str) -> Result<Option<(TipoImagen, Vec<u8>)>, ErrorRepositorio> {
        let todas = self.0.lock().unwrap();
        Ok(todas.get(nombre).map(|b| (TipoImagen::Jpeg, b.clone())))
    }
    async fn borrar(&self, nombre: &str) -> Result<(), ErrorRepositorio> {
        self.0.lock().unwrap().remove(nombre);
        Ok(())
    }
}

#[derive(Default)]
struct RepoCuentas {
    cumple: Mutex<BTreeMap<String, (u8, u8)>>,
    /// (uid, barbería) en el orden en que se pidió copiar.
    copias: Mutex<Vec<(String, Uuid)>>,
    cuentas: Mutex<BTreeMap<String, CuentaCliente>>,
    /// cita → (uid, barbería).
    vinculos: Mutex<BTreeMap<Uuid, (String, Uuid)>>,
    version: Mutex<String>,
    favoritas: Mutex<BTreeSet<(String, Uuid)>>,
    corte: Mutex<BTreeMap<String, (String, bool)>>,
    fotos: Mutex<Vec<(String, FotoCliente)>>,
}

#[async_trait]
impl RepositorioCuentas for RepoCuentas {
    async fn cumple(&self, uid: &str) -> Result<Option<(u8, u8)>, ErrorRepositorio> {
        Ok(self.cumple.lock().unwrap().get(uid).copied())
    }
    async fn guardar_cumple(
        &self,
        uid: &str,
        cumple: Option<(u8, u8)>,
        version: &str,
    ) -> Result<(), ErrorRepositorio> {
        *self.version.lock().unwrap() = version.into();
        let mut todos = self.cumple.lock().unwrap();
        match cumple {
            Some(fecha) => todos.insert(uid.into(), fecha),
            None => todos.remove(uid),
        };
        Ok(())
    }
    async fn copiar_cumple(&self, uid: &str, barberia: Uuid) -> Result<(), ErrorRepositorio> {
        self.copias.lock().unwrap().push((uid.into(), barberia));
        Ok(())
    }
    async fn cuenta(&self, uid: &str) -> Result<Option<CuentaCliente>, ErrorRepositorio> {
        Ok(self.cuentas.lock().unwrap().get(uid).cloned())
    }
    async fn guardar(
        &self,
        uid: &str,
        nombre: &str,
        celular: Option<&str>,
        version: &str,
    ) -> Result<CuentaCliente, ErrorRepositorio> {
        *self.version.lock().unwrap() = version.into();
        let mut cuentas = self.cuentas.lock().unwrap();
        let id = cuentas
            .get(uid)
            .map_or_else(Uuid::new_v4, |cuenta| cuenta.id);
        let cuenta = CuentaCliente {
            id,
            nombre: nombre.into(),
            celular: celular.map(Into::into),
        };
        cuentas.insert(uid.into(), cuenta.clone());
        Ok(cuenta)
    }
    async fn borrar(&self, uid: &str) -> Result<(), ErrorRepositorio> {
        self.cuentas.lock().unwrap().remove(uid);
        self.vinculos.lock().unwrap().retain(|_, (de, _)| de != uid);
        self.favoritas.lock().unwrap().retain(|(de, _)| de != uid);
        self.fotos.lock().unwrap().retain(|(de, _)| de != uid);
        Ok(())
    }
    async fn vincular(
        &self,
        uid: &str,
        _: Uuid,
        barberia: Uuid,
        cita: Uuid,
    ) -> Result<bool, ErrorRepositorio> {
        let mut vinculos = self.vinculos.lock().unwrap();
        let (de, _) = vinculos
            .entry(cita)
            .or_insert_with(|| (uid.into(), barberia));
        Ok(de == uid)
    }
    async fn vinculos(&self, uid: &str) -> Result<Vec<(Uuid, Uuid)>, ErrorRepositorio> {
        Ok(self
            .vinculos
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, (de, _))| de == uid)
            .map(|(cita, (_, barberia))| (*barberia, *cita))
            .collect())
    }
    async fn quitar(&self, uid: &str, cita: Uuid) -> Result<(), ErrorRepositorio> {
        self.vinculos
            .lock()
            .unwrap()
            .retain(|id, (de, _)| *id != cita || de != uid);
        Ok(())
    }
    async fn favoritas(&self, uid: &str) -> Result<Vec<Uuid>, ErrorRepositorio> {
        Ok(self
            .favoritas
            .lock()
            .unwrap()
            .iter()
            .filter(|(de, _)| de == uid)
            .map(|(_, barberia)| *barberia)
            .collect())
    }
    async fn favorita(
        &self,
        uid: &str,
        _: Uuid,
        barberia: Uuid,
        si: bool,
    ) -> Result<(), ErrorRepositorio> {
        let mut favoritas = self.favoritas.lock().unwrap();
        if si {
            favoritas.insert((uid.into(), barberia));
        } else {
            favoritas.remove(&(uid.into(), barberia));
        }
        Ok(())
    }
    async fn corte(&self, uid: &str) -> Result<Corte, ErrorRepositorio> {
        let (nota, mostrar) = self
            .corte
            .lock()
            .unwrap()
            .get(uid)
            .cloned()
            .unwrap_or((String::new(), true));
        let fotos = self
            .fotos
            .lock()
            .unwrap()
            .iter()
            .filter(|(de, _)| de == uid)
            .map(|(_, foto)| foto.clone())
            .collect();
        Ok(Corte {
            nota,
            mostrar,
            fotos,
        })
    }
    async fn cambiar_corte(
        &self,
        uid: &str,
        nota: &str,
        mostrar: bool,
    ) -> Result<(), ErrorRepositorio> {
        let mut corte = self.corte.lock().unwrap();
        corte.insert(uid.into(), (nota.into(), mostrar));
        Ok(())
    }
    async fn agregar_foto(
        &self,
        uid: &str,
        _: Uuid,
        tipo: TipoFoto,
        archivo: &str,
    ) -> Result<bool, ErrorRepositorio> {
        let mut fotos = self.fotos.lock().unwrap();
        let de_corte = fotos
            .iter()
            .filter(|(de, f)| de == uid && f.tipo == TipoFoto::Corte)
            .count();
        if tipo == TipoFoto::Corte && de_corte >= 3 {
            return Ok(false);
        }
        let foto = FotoCliente {
            id: Uuid::new_v4(),
            tipo,
            archivo: archivo.into(),
        };
        fotos.push((uid.into(), foto));
        Ok(true)
    }
    async fn quitar_foto(&self, uid: &str, id: Uuid) -> Result<(), ErrorRepositorio> {
        let mut fotos = self.fotos.lock().unwrap();
        fotos.retain(|(de, f)| de != uid || f.id != id);
        Ok(())
    }
}

fn casos() -> (Cuentas, Arc<RepoCuentas>, Arc<RepoEnlace>, Arc<Almacen>) {
    let cuentas = Arc::new(RepoCuentas::default());
    let citas = Arc::new(RepoEnlace::default());
    let enlaces = Enlaces::new(citas.clone(), Arc::new(Firma), Arc::new(RelojFijo));
    let almacen = Arc::new(Almacen::default());
    let casos = Cuentas::new(
        Arc::new(Verificador),
        cuentas.clone(),
        Arc::new(enlaces),
        almacen.clone(),
    );
    (casos, cuentas, citas, almacen)
}

fn datos(nombre: &str, celular: &str, acepta: bool) -> DatosCuenta {
    DatosCuenta {
        nombre: nombre.into(),
        celular: celular.into(),
        acepta,
    }
}

async fn con_cuenta(casos: &Cuentas, uid: &str) {
    casos.guardar(uid, datos("Leo", "", true)).await.unwrap();
}

#[tokio::test]
async fn crear_la_cuenta_exige_aceptar_y_datos_validos() {
    let (casos, repo, _, _) = casos();
    for (nombre, celular, acepta, campo) in [
        ("Leo", "", false, "acepta"),
        ("  ", "", true, "nombre"),
        ("Leo", "abc", true, "celular"),
    ] {
        let resultado = casos.guardar("u1", datos(nombre, celular, acepta)).await;
        assert!(
            matches!(resultado, Err(ErrorAcceso::DatoNoValido(c)) if c == campo),
            "{campo}"
        );
    }
    let cuenta = casos
        .guardar("u1", datos(" Leo ", " ", true))
        .await
        .unwrap();
    assert_eq!((cuenta.nombre.as_str(), cuenta.celular), ("Leo", None));
    assert_eq!(*repo.version.lock().unwrap(), AUTORIZACION_VERSION);
    // Ya aceptada, cambiar los datos no la vuelve a pedir.
    let cambiada = casos
        .guardar("u1", datos("Leonardo", "300 123 4567", false))
        .await
        .unwrap();
    assert_eq!(cambiada.id, cuenta.id);
    assert!(cambiada.celular.is_some());
}

#[tokio::test]
async fn sin_sesion_o_sin_cuenta_no_hay_nada() {
    let (casos, _, citas, _) = casos();
    citas.poner(1, 7, cita("2026-12-30", 900, EstadoCita::Confirmada));
    assert!(matches!(
        casos.ver("malo").await,
        Err(ErrorAcceso::SinSesion)
    ));
    assert!(matches!(
        casos.ver("u1").await,
        Err(ErrorAcceso::NoEncontrada)
    ));
    assert!(matches!(
        casos.guardar_cita("u1", "1-7").await,
        Err(ErrorAcceso::NoEncontrada)
    ));
    assert!(matches!(
        casos.citas("u1", 0).await,
        Err(ErrorAcceso::NoEncontrada)
    ));
}

#[tokio::test]
async fn una_cita_es_de_una_sola_cuenta() {
    let (casos, _, citas, _) = casos();
    citas.poner(1, 7, cita("2026-12-30", 900, EstadoCita::Confirmada));
    con_cuenta(&casos, "u1").await;
    con_cuenta(&casos, "u2").await;
    for codigo in ["roto", "1-8"] {
        assert!(matches!(
            casos.guardar_cita("u1", codigo).await,
            Err(ErrorAcceso::CitaNoEncontrada)
        ));
    }
    casos.guardar_cita("u1", "1-7").await.unwrap();
    casos.guardar_cita("u1", "1-7").await.unwrap();
    assert!(matches!(
        casos.guardar_cita("u2", "1-7").await,
        Err(ErrorAcceso::CitaDeOtraCuenta)
    ));
    assert!(casos.citas("u2", 0).await.unwrap().proximas.is_empty());
}

#[tokio::test]
async fn separa_las_proximas_del_historial_y_las_ordena() {
    let (casos, _, citas, _) = casos();
    con_cuenta(&casos, "u1").await;
    for (barberia, id, fecha, estado) in [
        (1, 1, "2027-01-02", EstadoCita::Reservada),
        (2, 2, "2026-12-30", EstadoCita::Confirmada),
        (1, 3, "2026-12-01", EstadoCita::Completada),
        (2, 4, "2026-12-20", EstadoCita::Completada),
        (1, 5, "2027-01-05", EstadoCita::Cancelada),
        (1, 6, "2026-12-28", EstadoCita::Confirmada),
    ] {
        citas.poner(barberia, id, cita(fecha, 900, estado));
        casos
            .guardar_cita("u1", &format!("{barberia}-{id}"))
            .await
            .unwrap();
    }
    let mias = casos.citas("u1", 0).await.unwrap();
    let ids = |lista: &[application::CitaGuardada]| {
        lista.iter().map(|c| c.cita.as_u128()).collect::<Vec<_>>()
    };
    assert_eq!(ids(&mias.proximas), [2, 1]);
    assert_eq!(ids(&mias.historial), [5, 6, 4, 3]);
    assert_eq!(mias.proximas[0].codigo, "2-2");
    assert!(!mias.hay_mas);
}

#[tokio::test]
async fn el_historial_llega_de_veinte_en_veinte() {
    let (casos, _, citas, _) = casos();
    con_cuenta(&casos, "u1").await;
    for id in 1..=21_u128 {
        let fecha = format!("2026-11-{id:02}");
        citas.poner(1, id, cita(&fecha, 900, EstadoCita::Completada));
        casos.guardar_cita("u1", &format!("1-{id}")).await.unwrap();
    }
    let primera = casos.citas("u1", 0).await.unwrap();
    assert_eq!((primera.historial.len(), primera.hay_mas), (20, true));
    let segunda = casos.citas("u1", 1).await.unwrap();
    assert_eq!((segunda.historial.len(), segunda.hay_mas), (1, false));
    assert_eq!(segunda.historial[0].cita.as_u128(), 1);
    assert!(
        casos
            .citas("u1", u32::MAX)
            .await
            .unwrap()
            .historial
            .is_empty()
    );
}

#[tokio::test]
async fn quitar_y_eliminar() {
    let (casos, _, citas, _) = casos();
    citas.poner(1, 7, cita("2026-12-30", 900, EstadoCita::Confirmada));
    con_cuenta(&casos, "u1").await;
    casos.guardar_cita("u1", "1-7").await.unwrap();
    casos.quitar_cita("u1", Uuid::from_u128(7)).await.unwrap();
    assert!(casos.citas("u1", 0).await.unwrap().proximas.is_empty());
    casos.eliminar("u1").await.unwrap();
    assert!(matches!(
        casos.ver("u1").await,
        Err(ErrorAcceso::NoEncontrada)
    ));
}

#[tokio::test]
async fn resume_las_barberias_con_las_favoritas_primero() {
    let (casos, _, citas, _) = casos();
    con_cuenta(&casos, "u1").await;
    for (barberia, id, fecha, estado, estrellas) in [
        (1, 1, "2026-12-01", EstadoCita::Completada, Some(5)),
        (1, 2, "2026-12-20", EstadoCita::Completada, Some(4)),
        (1, 3, "2026-12-28", EstadoCita::NoAsistio, None),
        (2, 4, "2026-12-27", EstadoCita::Completada, None),
        (3, 5, "2027-01-02", EstadoCita::Reservada, None),
    ] {
        let mut c = cita(fecha, 900, estado);
        c.servicios = vec![Uuid::from_u128(100 + id)];
        c.calificacion = estrellas.map(|estrellas| CalificacionHecha {
            estrellas,
            comentario: String::new(),
        });
        citas.poner(barberia, id, c);
        casos
            .guardar_cita("u1", &format!("{barberia}-{id}"))
            .await
            .unwrap();
    }
    let ids = |lista: &[application::MiBarberia]| {
        lista.iter().map(|b| b.id.as_u128()).collect::<Vec<_>>()
    };

    // Por última visita; sin visitas, al final.
    let lista = casos.barberias("u1").await.unwrap();
    assert_eq!(ids(&lista), [2, 1, 3]);
    assert_eq!((lista[1].visitas, lista[1].promedio), (2, Some(4.5)));
    assert_eq!(lista[1].ultima_visita, Some(dia("2026-12-20")));
    assert_eq!((lista[2].visitas, lista[2].ultima_visita), (0, None));
    // Se vuelven a marcar los de la última visita atendida.
    assert_eq!(lista[1].servicios, [Uuid::from_u128(102)]);
    assert!(lista[2].servicios.is_empty());

    casos
        .marcar_favorita("u1", Uuid::from_u128(3), true)
        .await
        .unwrap();
    let lista = casos.barberias("u1").await.unwrap();
    assert_eq!(ids(&lista), [3, 2, 1]);
    assert!(lista[0].favorita);

    casos
        .marcar_favorita("u1", Uuid::from_u128(3), false)
        .await
        .unwrap();
    assert_eq!(ids(&casos.barberias("u1").await.unwrap()), [2, 1, 3]);
}

#[tokio::test]
async fn no_se_marca_una_barberia_ajena() {
    let (casos, _, _, _) = casos();
    con_cuenta(&casos, "u1").await;
    assert!(matches!(
        casos.marcar_favorita("u1", Uuid::from_u128(9), true).await,
        Err(ErrorAcceso::NoEncontrada)
    ));
}

const JPEG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0];

#[tokio::test]
async fn hasta_tres_fotos_de_corte_y_una_de_perfil() {
    let (casos, _, _, almacen) = casos();
    con_cuenta(&casos, "u1").await;
    for _ in 0..3 {
        casos.subir_foto("u1", TipoFoto::Corte, JPEG).await.unwrap();
    }
    assert!(matches!(
        casos.subir_foto("u1", TipoFoto::Corte, JPEG).await,
        Err(ErrorAcceso::FotosLlenas)
    ));
    casos
        .subir_foto("u1", TipoFoto::Perfil, JPEG)
        .await
        .unwrap();
    let corte = casos
        .subir_foto("u1", TipoFoto::Perfil, JPEG)
        .await
        .unwrap();
    assert_eq!(corte.fotos.len(), 4);
    assert_eq!(almacen.0.lock().unwrap().len(), 4, "no quedan sueltos");
    assert!(matches!(
        casos.subir_foto("u1", TipoFoto::Corte, b"<svg/>").await,
        Err(ErrorAcceso::ImagenNoValida)
    ));
}

#[tokio::test]
async fn cada_quien_ve_lo_suyo_y_al_eliminar_se_borran_los_archivos() {
    let (casos, _, _, almacen) = casos();
    con_cuenta(&casos, "u1").await;
    con_cuenta(&casos, "u2").await;
    let corte = casos.subir_foto("u1", TipoFoto::Corte, JPEG).await.unwrap();
    let id = corte.fotos[0].id;
    assert!(casos.foto("u1", id).await.is_ok());
    assert!(matches!(
        casos.foto("u2", id).await,
        Err(ErrorAcceso::NoEncontrada)
    ));
    assert!(matches!(
        casos.quitar_foto("u2", id).await,
        Err(ErrorAcceso::NoEncontrada)
    ));
    casos.eliminar("u1").await.unwrap();
    assert!(almacen.0.lock().unwrap().is_empty());
}

#[tokio::test]
async fn la_nota_y_el_interruptor() {
    let (casos, _, _, _) = casos();
    con_cuenta(&casos, "u1").await;
    assert!(casos.corte("u1").await.unwrap().mostrar);
    let corte = casos.cambiar_corte("u1", " Bajo ", false).await.unwrap();
    assert_eq!((corte.nota.as_str(), corte.mostrar), ("Bajo", false));
    assert!(matches!(
        casos.cambiar_corte("u1", &"a".repeat(201), true).await,
        Err(ErrorAcceso::DatoNoValido("nota"))
    ));
}

#[tokio::test]
async fn el_cumple_se_valida_y_se_copia_al_guardarlo_y_al_guardar_una_cita() {
    let (casos, repo, citas, _) = casos();
    citas.poner(1, 7, cita("2026-12-30", 900, EstadoCita::Confirmada));
    citas.poner(2, 8, cita("2026-12-31", 900, EstadoCita::Confirmada));
    con_cuenta(&casos, "u1").await;
    casos.guardar_cita("u1", "1-7").await.unwrap();
    repo.copias.lock().unwrap().clear();

    assert!(matches!(
        casos.cambiar_cumple("u1", Some((31, 2))).await,
        Err(ErrorAcceso::DatoNoValido("cumple"))
    ));
    casos.cambiar_cumple("u1", Some((24, 3))).await.unwrap();
    assert_eq!(casos.cumple("u1").await.unwrap().cumple, Some((24, 3)));
    let una = ("u1".to_string(), Uuid::from_u128(1));
    assert_eq!(*repo.copias.lock().unwrap(), std::slice::from_ref(&una));

    casos.guardar_cita("u1", "2-8").await.unwrap();
    let otra = ("u1".to_string(), Uuid::from_u128(2));
    assert_eq!(*repo.copias.lock().unwrap(), [una, otra]);
    // Sin fidelidad conectada no hay cortesías que mostrar.
    assert!(casos.cumple("u1").await.unwrap().barberias.is_empty());
}
