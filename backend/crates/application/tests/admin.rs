use std::sync::{Arc, Mutex};

use application::*;
use async_trait::async_trait;
use domain::Fecha;
use uuid::Uuid;

const JEFE: &str = "jefe@correo.com";

fn fecha(texto: &str) -> Fecha {
    Fecha::desde_iso(texto).unwrap()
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
    async fn conocido(&self, correo: &str) -> Result<bool, ErrorRepositorio> {
        Ok(correo != "nadie@correo.com")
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

struct RelojFijo;

impl Reloj for RelojFijo {
    fn ahora(&self, zona_horaria: &str, _: i32) -> (Fecha, u16) {
        (self.hoy(zona_horaria), 0)
    }
    fn hoy(&self, _: &str) -> Fecha {
        fecha("2026-12-26")
    }
    fn zona_valida(&self, zona: &str) -> bool {
        zona == "America/Bogota"
    }
}

#[derive(Default)]
struct Memoria {
    barberias: Mutex<Vec<DatosBarberia>>,
    altas: Mutex<Vec<NuevaBarberia>>,
    pagos: Mutex<Vec<PagoNuevo>>,
    embudo: Mutex<Vec<EnEmbudo>>,
}

fn datos(id: u128, nombre: &str, paga_hasta: &str, suspendida: bool) -> DatosBarberia {
    DatosBarberia {
        id: Uuid::from_u128(id),
        slug: nombre.to_lowercase(),
        nombre: nombre.into(),
        zona_horaria: "America/Bogota".into(),
        moneda: "COP".into(),
        paga_hasta: fecha(paga_hasta),
        suspendida,
        en_prueba: false,
    }
}

#[async_trait]
impl RepositorioAdmin for Memoria {
    async fn embudo(&self) -> Result<Vec<EnEmbudo>, ErrorRepositorio> {
        Ok(self.embudo.lock().unwrap().clone())
    }
    async fn listar(&self) -> Result<Vec<DatosBarberia>, ErrorRepositorio> {
        Ok(self.barberias.lock().unwrap().clone())
    }
    async fn ver(&self, id: Uuid) -> Result<Option<Expediente>, ErrorRepositorio> {
        let barberias = self.barberias.lock().unwrap();
        Ok(barberias.iter().find(|b| b.id == id).map(|b| Expediente {
            barberia: b.clone(),
            duenos: vec![],
            pagos: vec![],
        }))
    }
    async fn crear(&self, _: Uuid, nueva: &NuevaBarberia) -> Result<Alta, ErrorRepositorio> {
        if nueva.slug.as_str() == "ocupado" {
            return Ok(Alta::EnlaceOcupado);
        }
        self.altas.lock().unwrap().push(nueva.clone());
        let mut barberia = datos(9, "Nueva", &nueva.paga_hasta.to_string(), false);
        barberia.slug = nueva.slug.to_string();
        self.barberias.lock().unwrap().push(barberia);
        Ok(Alta::Creada(Uuid::from_u128(9)))
    }
    async fn cambiar(&self, _: Uuid, id: Uuid, _: &Cambios) -> Result<bool, ErrorRepositorio> {
        Ok(self.barberias.lock().unwrap().iter().any(|b| b.id == id))
    }
    async fn agregar_dueno(&self, _: Uuid, _: Uuid, _: &str) -> Result<bool, ErrorRepositorio> {
        Ok(true)
    }
    async fn quitar_dueno(
        &self,
        _: Uuid,
        _: Uuid,
        membresia: Uuid,
    ) -> Result<Retiro, ErrorRepositorio> {
        Ok(match membresia.as_u128() {
            1 => Retiro::UltimoDueno,
            2 => Retiro::Quitado,
            _ => Retiro::NoExiste,
        })
    }
    async fn registrar_pago(
        &self,
        _: Uuid,
        _: Uuid,
        pago: &PagoNuevo,
    ) -> Result<bool, ErrorRepositorio> {
        self.pagos.lock().unwrap().push(pago.clone());
        Ok(true)
    }
}

fn casos(memoria: Arc<Memoria>) -> Administracion {
    let identidades = Identidades::new(
        Arc::new(Verificador),
        Arc::new(Cuentas),
        Arc::new(RelojFijo),
    );
    Administracion::new(Arc::new(identidades), memoria, Arc::new(RelojFijo))
}

fn solicitud() -> SolicitudBarberia {
    SolicitudBarberia {
        slug: "el-corte".into(),
        nombre: "  El Corte ".into(),
        zona_horaria: "America/Bogota".into(),
        moneda: "COP".into(),
        correo_dueno: " Ana@Correo.com ".into(),
        paga_hasta: None,
    }
}

fn pago() -> SolicitudPago {
    SolicitudPago {
        clave: Uuid::from_u128(7),
        fecha: "2026-12-26".into(),
        valor: 40_000,
        medio: "nequi".into(),
        paga_hasta: "2027-01-26".into(),
    }
}

#[tokio::test]
async fn solo_el_superadmin_puede_en_cada_caso() {
    let casos = casos(Arc::default());
    let id = Uuid::nil();
    for token in ["ana@correo.com", "nadie@correo.com"] {
        let negados = [
            casos.listar(token).await.err(),
            casos.ver(token, id).await.err(),
            casos.crear(token, solicitud()).await.err(),
            casos.cambiar(token, id, Some(true), None).await.err(),
            casos.agregar_dueno(token, id, "x@y.co").await.err(),
            casos.quitar_dueno(token, id, id).await.err(),
            casos.registrar_pago(token, id, pago()).await.err(),
        ];
        for error in negados {
            assert!(matches!(error, Some(ErrorAcceso::SinPermiso)), "{error:?}");
        }
    }
}

#[tokio::test]
async fn crear_limpia_los_datos_y_da_siete_dias() {
    let memoria = Arc::new(Memoria::default());
    let detalle = casos(memoria.clone())
        .crear(JEFE, solicitud())
        .await
        .unwrap();

    let alta = memoria.altas.lock().unwrap()[0].clone();
    assert_eq!(alta.nombre, "El Corte");
    assert_eq!(alta.correo_dueno, "ana@correo.com");
    assert_eq!(alta.paga_hasta, fecha("2027-01-01"));
    assert_eq!(detalle.siguiente_paga_hasta, fecha("2027-02-01"));
}

#[tokio::test]
async fn crear_dice_que_dato_no_sirve() {
    let casos = casos(Arc::default());
    type Cambio = fn(&mut SolicitudBarberia);
    let malos: [(&str, Cambio); 6] = [
        ("enlace", |s| s.slug = "El Corte".into()),
        ("nombre", |s| s.nombre = "   ".into()),
        ("correo", |s| s.correo_dueno = "ana".into()),
        ("zona_horaria", |s| s.zona_horaria = "Marte/Uno".into()),
        ("moneda", |s| s.moneda = "BTC".into()),
        ("paga_hasta", |s| s.paga_hasta = Some("2027-02-30".into())),
    ];
    for (campo, romper) in malos {
        let mut mala = solicitud();
        romper(&mut mala);
        let error = casos.crear(JEFE, mala).await.err();
        assert!(
            matches!(error, Some(ErrorAcceso::DatoNoValido(c)) if c == campo),
            "{campo}: {error:?}"
        );
    }
    let mut ocupada = solicitud();
    ocupada.slug = "ocupado".into();
    assert!(matches!(
        casos.crear(JEFE, ocupada).await,
        Err(ErrorAcceso::EnlaceOcupado)
    ));
}

#[tokio::test]
async fn el_pago_se_valida_antes_de_guardarse() {
    let memoria = Arc::new(Memoria::default());
    memoria
        .barberias
        .lock()
        .unwrap()
        .push(datos(1, "Uno", "2026-12-12", false));
    let casos = casos(memoria.clone());
    let id = Uuid::from_u128(1);

    type Cambio = fn(&mut SolicitudPago);
    let malos: [(&str, Cambio); 4] = [
        ("fecha", |p| p.fecha = "ayer".into()),
        ("valor", |p| p.valor = 0),
        ("medio", |p| p.medio = "tarjeta".into()),
        ("paga_hasta", |p| p.paga_hasta = String::new()),
    ];
    for (campo, romper) in malos {
        let mut malo = pago();
        romper(&mut malo);
        let error = casos.registrar_pago(JEFE, id, malo).await.err();
        assert!(
            matches!(error, Some(ErrorAcceso::DatoNoValido(c)) if c == campo),
            "{campo}: {error:?}"
        );
    }
    assert!(memoria.pagos.lock().unwrap().is_empty());

    casos.registrar_pago(JEFE, id, pago()).await.unwrap();
    assert_eq!(memoria.pagos.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn distingue_el_ultimo_dueno_y_lo_que_no_existe() {
    let memoria = Arc::new(Memoria::default());
    memoria
        .barberias
        .lock()
        .unwrap()
        .push(datos(1, "Uno", "2027-01-01", false));
    let casos = casos(memoria);
    let id = Uuid::from_u128(1);

    assert!(matches!(
        casos.quitar_dueno(JEFE, id, Uuid::from_u128(1)).await,
        Err(ErrorAcceso::UltimoDueno)
    ));
    assert!(
        casos
            .quitar_dueno(JEFE, id, Uuid::from_u128(2))
            .await
            .is_ok()
    );
    assert!(matches!(
        casos.quitar_dueno(JEFE, id, Uuid::from_u128(3)).await,
        Err(ErrorAcceso::NoEncontrada)
    ));
    assert!(matches!(
        casos.ver(JEFE, Uuid::nil()).await,
        Err(ErrorAcceso::NoEncontrada)
    ));
    assert!(matches!(
        casos.cambiar(JEFE, Uuid::nil(), Some(true), None).await,
        Err(ErrorAcceso::NoEncontrada)
    ));
}

#[tokio::test]
async fn la_lista_pone_primero_las_vencidas() {
    let memoria = Arc::new(Memoria::default());
    memoria.barberias.lock().unwrap().extend([
        datos(1, "Suspendida", "2027-05-01", true),
        datos(2, "Lejos", "2027-03-01", false),
        datos(3, "Gracia", "2026-12-23", false),
        datos(4, "Cerca", "2027-01-18", false),
        datos(5, "Vencida", "2026-12-12", false),
    ]);
    let lista = casos(memoria).listar(JEFE).await.unwrap();
    let nombres: Vec<_> = lista.iter().map(|r| r.barberia.nombre.as_str()).collect();
    assert_eq!(
        nombres,
        ["Vencida", "Gracia", "Cerca", "Lejos", "Suspendida"]
    );
}

#[tokio::test]
async fn el_paso_solo_se_dice_de_quien_esta_en_prueba() {
    let memoria = Arc::new(Memoria::default());
    let mut en_prueba = datos(1, "Nueva", "2027-01-07", false);
    en_prueba.en_prueba = true;
    let vieja = datos(2, "Vieja", "2027-01-18", false);
    memoria.barberias.lock().unwrap().extend([en_prueba, vieja]);
    memoria
        .embudo
        .lock()
        .unwrap()
        .extend([1, 2].map(|id| EnEmbudo {
            barberia: Uuid::from_u128(id),
            hechos: domain::Hechos {
                lista: true,
                pidio: true,
                ..Default::default()
            },
            celular: Some("3001112233".into()),
        }));

    let lista = casos(memoria.clone()).listar(JEFE).await.unwrap();
    let de = |nombre: &str| lista.iter().find(|r| r.barberia.nombre == nombre).unwrap();
    assert_eq!(de("Nueva").paso.map(|p| p.codigo()), Some("pidio_premium"));
    assert_eq!(de("Vieja").paso, None);
    assert!(de("Vieja").pidio_premium);

    let detalle = casos(memoria).ver(JEFE, Uuid::from_u128(1)).await.unwrap();
    assert_eq!(detalle.celular.as_deref(), Some("3001112233"));
}
