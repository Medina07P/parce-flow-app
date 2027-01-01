use std::sync::{Arc, Mutex};

use application::*;
use async_trait::async_trait;
use domain::{Fecha, Jornada, MAX_FOTO, Rol, TipoImagen};
use uuid::Uuid;

const JPEG: [u8; 4] = [0xFF, 0xD8, 0xFF, 0xE0];
const MIO: Uuid = Uuid::from_u128(1);
const AJENO: Uuid = Uuid::from_u128(2);
const CORTE: Uuid = Uuid::from_u128(10);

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
        (self.hoy(zona_horaria), 0)
    }
    fn hoy(&self, _: &str) -> Fecha {
        Fecha::desde_dias(20_000)
    }
}

struct Accesos {
    rol: Option<Rol>,
    suspendida: bool,
}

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
        Ok(self.rol.map(|rol| BarberiaDeUsuario {
            id: barberia,
            slug: "el-corte".into(),
            nombre: "El Corte".into(),
            zona_horaria: "America/Bogota".into(),
            moneda: "COP".into(),
            paga_hasta: Fecha::desde_dias(20_000),
            suspendida: self.suspendida,
            en_prueba: false,
            pidio_premium: false,
            rol,
        }))
    }
}

/// Anota cada escritura que llega hasta la base.
#[derive(Default)]
struct Catalogos {
    escrituras: Mutex<Vec<String>>,
    ajustes: Mutex<Option<Ajustes>>,
    foto_anterior: Option<String>,
    falla_foto: bool,
    servicio_ajeno: bool,
    ya_tiene_ficha: bool,
    correo_ocupado: bool,
}

impl Catalogos {
    fn anotar(&self, texto: impl Into<String>) {
        self.escrituras.lock().unwrap().push(texto.into());
    }
}

fn servicio(activo: bool) -> Servicio {
    Servicio {
        id: CORTE,
        nombre: "Corte".into(),
        duracion_min: 30,
        precio: 20_000,
        visible: true,
        activo,
    }
}

fn perfil(descripcion: &str) -> DatosPerfil {
    DatosPerfil {
        descripcion: descripcion.into(),
        especialidades: vec![],
        redes: Redes::default(),
    }
}

fn barbero(id: Uuid, es_mio: bool) -> Barbero {
    Barbero {
        id,
        nombre: "Santiago".into(),
        color: 0,
        identificador: "santiago".into(),
        descripcion: String::new(),
        especialidades: vec![],
        redes: Redes::default(),
        foto: None,
        activo: true,
        servicios: vec![],
        acceso: None,
        es_mio,
        horario: vec![],
    }
}

#[async_trait]
impl RepositorioCatalogo for Catalogos {
    async fn servicios(&self, _: &Miembro) -> Result<Vec<Servicio>, ErrorRepositorio> {
        Ok(vec![
            servicio(true),
            Servicio {
                id: Uuid::from_u128(11),
                ..servicio(false)
            },
        ])
    }
    async fn crear_servicio(
        &self,
        _: &Miembro,
        d: &DatosServicio,
    ) -> Result<Uuid, ErrorRepositorio> {
        self.anotar(format!("crear_servicio {}", d.nombre));
        Ok(CORTE)
    }
    async fn cambiar_servicio(
        &self,
        _: &Miembro,
        id: Uuid,
        _: &DatosServicio,
    ) -> Result<bool, ErrorRepositorio> {
        self.anotar("cambiar_servicio");
        Ok(id == CORTE)
    }
    async fn barberos(&self, _: &Miembro) -> Result<Vec<Barbero>, ErrorRepositorio> {
        Ok(vec![barbero(MIO, true), barbero(AJENO, false)])
    }
    async fn crear_barbero(
        &self,
        _: &Miembro,
        d: &DatosBarbero,
        ligar_actor: bool,
    ) -> Result<Guardado, ErrorRepositorio> {
        if self.servicio_ajeno {
            return Ok(Guardado::ServicioAjeno);
        }
        if ligar_actor && self.ya_tiene_ficha {
            return Ok(Guardado::YaTieneFicha);
        }
        self.anotar(format!(
            "crear_barbero {} {}",
            d.servicios.len(),
            ligar_actor
        ));
        Ok(Guardado::Hecho(MIO))
    }
    async fn cambiar_barbero(
        &self,
        _: &Miembro,
        id: Uuid,
        _: &DatosBarbero,
    ) -> Result<Guardado, ErrorRepositorio> {
        self.anotar("cambiar_barbero");
        Ok(if id == MIO {
            Guardado::Hecho(id)
        } else {
            Guardado::NoExiste
        })
    }
    async fn cambiar_horario(
        &self,
        _: &Miembro,
        id: Uuid,
        semana: &[Jornada],
    ) -> Result<bool, ErrorRepositorio> {
        self.anotar(format!("horario {}", semana.len()));
        Ok(id == MIO)
    }
    async fn dar_acceso(
        &self,
        _: &Miembro,
        _: Uuid,
        correo: &str,
    ) -> Result<Ligado, ErrorRepositorio> {
        if self.correo_ocupado {
            return Ok(Ligado::CorreoOcupado);
        }
        self.anotar(format!("dar_acceso {correo}"));
        Ok(Ligado::Hecho)
    }
    async fn quitar_acceso(&self, _: &Miembro, id: Uuid) -> Result<bool, ErrorRepositorio> {
        self.anotar("quitar_acceso");
        Ok(id == MIO)
    }
    async fn cambiar_perfil(
        &self,
        _: &Miembro,
        _: Uuid,
        d: &DatosPerfil,
    ) -> Result<bool, ErrorRepositorio> {
        self.anotar(format!(
            "perfil {} {:?} {:?}",
            d.descripcion, d.especialidades, d.redes.instagram
        ));
        Ok(true)
    }
    async fn cambiar_foto(
        &self,
        _: &Miembro,
        _: Uuid,
        foto: Option<&str>,
    ) -> Result<Option<Option<String>>, ErrorRepositorio> {
        if self.falla_foto {
            return Err(ErrorRepositorio("caída".into()));
        }
        self.anotar(format!("foto {}", foto.unwrap_or("ninguna")));
        Ok(Some(self.foto_anterior.clone()))
    }
    async fn ajustes(&self, _: &Miembro) -> Result<Ajustes, ErrorRepositorio> {
        Ok(self.ajustes.lock().unwrap().clone().unwrap_or(ajustes()))
    }
    async fn cambiar_ajustes(&self, _: &Miembro, a: &Ajustes) -> Result<(), ErrorRepositorio> {
        self.anotar("ajustes");
        *self.ajustes.lock().unwrap() = Some(a.clone());
        Ok(())
    }
}

#[derive(Default)]
struct Almacen {
    guardadas: Mutex<Vec<TipoImagen>>,
    borradas: Mutex<Vec<String>>,
}

#[async_trait]
impl AlmacenDeImagenes for Almacen {
    async fn guardar(&self, tipo: TipoImagen, _: &[u8]) -> Result<String, ErrorRepositorio> {
        self.guardadas.lock().unwrap().push(tipo);
        Ok("nueva.jpg".into())
    }
    async fn leer(&self, nombre: &str) -> Result<Option<(TipoImagen, Vec<u8>)>, ErrorRepositorio> {
        Ok((nombre == "nueva.jpg").then(|| (TipoImagen::Jpeg, JPEG.to_vec())))
    }
    async fn borrar(&self, nombre: &str) -> Result<(), ErrorRepositorio> {
        self.borradas.lock().unwrap().push(nombre.into());
        Ok(())
    }
}

struct Mundo {
    casos: Catalogo,
    repo: Arc<Catalogos>,
    almacen: Arc<Almacen>,
}

fn mundo_con(accesos: Accesos, repo: Catalogos) -> Mundo {
    let identidades = Arc::new(Identidades::new(
        Arc::new(Verificador),
        Arc::new(accesos),
        Arc::new(RelojFijo),
    ));
    let repo = Arc::new(repo);
    let almacen = Arc::new(Almacen::default());
    Mundo {
        casos: Catalogo::new(identidades, repo.clone(), almacen.clone()),
        repo,
        almacen,
    }
}

fn como(rol: Rol, repo: Catalogos) -> Mundo {
    mundo_con(
        Accesos {
            rol: Some(rol),
            suspendida: false,
        },
        repo,
    )
}

fn dueno() -> Mundo {
    como(Rol::Dueno, Catalogos::default())
}

fn datos_servicio() -> DatosServicio {
    DatosServicio {
        nombre: " Corte ".into(),
        duracion_min: 30,
        precio: 20_000,
        visible: true,
        activo: true,
    }
}

fn datos_barbero() -> DatosBarbero {
    DatosBarbero {
        nombre: "Santiago".into(),
        color: 3,
        servicios: vec![CORTE, CORTE],
        activo: true,
    }
}

fn ajustes() -> Ajustes {
    Ajustes {
        nombre: "El Corte".into(),
        whatsapp: Some("300 000 0000".into()),
        intervalo_min: 30,
        confirma_sola: true,
        plazo_cancelacion_h: 2,
        anticipacion_min: 30,
    }
}

fn campo<T>(resultado: Result<T, ErrorAcceso>) -> &'static str {
    match resultado {
        Err(ErrorAcceso::DatoNoValido(campo)) => campo,
        _ => "sin error de dato",
    }
}

fn negado<T>(resultado: Result<T, ErrorAcceso>) -> bool {
    matches!(resultado, Err(ErrorAcceso::SinPermiso))
}

#[tokio::test]
async fn el_barbero_solo_escribe_su_perfil() {
    let m = como(Rol::Barbero, Catalogos::default());
    let (c, b) = (&m.casos, Uuid::new_v4());
    assert!(negado(c.crear_servicio("t", b, datos_servicio()).await));
    assert!(negado(
        c.cambiar_servicio("t", b, CORTE, datos_servicio()).await
    ));
    assert!(negado(
        c.crear_barbero("t", b, datos_barbero(), false).await
    ));
    assert!(negado(
        c.cambiar_barbero("t", b, MIO, datos_barbero()).await
    ));
    assert!(negado(c.dar_acceso("t", b, MIO, "x@b.co").await));
    assert!(negado(c.quitar_acceso("t", b, MIO).await));
    assert!(negado(c.ajustes("t", b).await));
    assert!(negado(c.cambiar_ajustes("t", b, ajustes()).await));
    assert!(negado(c.cambiar_perfil("t", b, AJENO, perfil("x")).await));
    assert!(negado(c.poner_foto("t", b, AJENO, &JPEG).await));
    assert!(negado(c.quitar_foto("t", b, AJENO).await));
    assert!(m.repo.escrituras.lock().unwrap().is_empty());
    assert!(m.almacen.guardadas.lock().unwrap().is_empty());

    c.cambiar_perfil("t", b, MIO, perfil(" Degradados "))
        .await
        .unwrap();
    c.poner_foto("t", b, MIO, &JPEG).await.unwrap();
    assert_eq!(
        *m.repo.escrituras.lock().unwrap(),
        ["perfil Degradados [] None", "foto nueva.jpg"]
    );
}

#[tokio::test]
async fn cada_quien_lista_lo_que_le_toca() {
    let b = Uuid::new_v4();
    let barbero = como(Rol::Barbero, Catalogos::default());
    assert_eq!(barbero.casos.servicios("t", b).await.unwrap().len(), 1);
    let fichas = barbero.casos.barberos("t", b).await.unwrap();
    assert_eq!(fichas.iter().map(|x| x.id).collect::<Vec<_>>(), [MIO]);

    let jefe = dueno();
    assert_eq!(jefe.casos.servicios("t", b).await.unwrap().len(), 2);
    assert_eq!(jefe.casos.barberos("t", b).await.unwrap().len(), 2);
}

#[tokio::test]
async fn cada_dato_fuera_de_limite_dice_su_campo() {
    let m = dueno();
    let (c, b) = (&m.casos, Uuid::new_v4());
    let servicio = |cambiar: fn(&mut DatosServicio)| {
        let mut d = datos_servicio();
        cambiar(&mut d);
        d
    };
    for (datos, esperado) in [
        (servicio(|d| d.nombre = " ".into()), "nombre"),
        (servicio(|d| d.duracion_min = 7), "duracion"),
        (servicio(|d| d.precio = -1), "precio"),
    ] {
        assert_eq!(campo(c.crear_servicio("t", b, datos).await), esperado);
    }
    let mut ficha = datos_barbero();
    ficha.color = 8;
    assert_eq!(campo(c.crear_barbero("t", b, ficha, false).await), "color");
    let mut ficha = datos_barbero();
    ficha.nombre = "a".repeat(81);
    assert_eq!(campo(c.cambiar_barbero("t", b, MIO, ficha).await), "nombre");
    assert_eq!(
        campo(
            c.cambiar_perfil("t", b, MIO, perfil(&"a".repeat(161)))
                .await
        ),
        "descripcion"
    );
    let mut malo = perfil("x");
    malo.especialidades = vec!["a".repeat(25)];
    assert_eq!(
        campo(c.cambiar_perfil("t", b, MIO, malo).await),
        "especialidades"
    );
    let mut malo = perfil("x");
    malo.redes.tiktok = Some("https://malo.co".into());
    assert_eq!(campo(c.cambiar_perfil("t", b, MIO, malo).await), "tiktok");
    assert_eq!(
        campo(c.dar_acceso("t", b, MIO, "sin-arroba").await),
        "correo"
    );
    let cambiados = |cambiar: fn(&mut Ajustes)| {
        let mut a = ajustes();
        cambiar(&mut a);
        a
    };
    for (datos, esperado) in [
        (cambiados(|a| a.nombre = String::new()), "nombre"),
        (cambiados(|a| a.whatsapp = Some("123".into())), "whatsapp"),
        (cambiados(|a| a.intervalo_min = 5), "intervalo"),
        (cambiados(|a| a.plazo_cancelacion_h = 49), "plazo"),
        (cambiados(|a| a.anticipacion_min = -1), "anticipacion"),
        (cambiados(|a| a.anticipacion_min = 1441), "anticipacion"),
    ] {
        assert_eq!(campo(c.cambiar_ajustes("t", b, datos).await), esperado);
    }
    assert!(m.repo.escrituras.lock().unwrap().is_empty());
}

#[tokio::test]
async fn lo_que_el_repositorio_rechaza_dice_su_campo() {
    let b = Uuid::new_v4();
    let ajeno = como(
        Rol::Dueno,
        Catalogos {
            servicio_ajeno: true,
            ..Default::default()
        },
    );
    let creado = ajeno.casos.crear_barbero("t", b, datos_barbero(), false);
    assert_eq!(campo(creado.await), "servicios");
    let repetido = como(
        Rol::Dueno,
        Catalogos {
            ya_tiene_ficha: true,
            correo_ocupado: true,
            ..Default::default()
        },
    );
    let creado = repetido.casos.crear_barbero("t", b, datos_barbero(), true);
    assert_eq!(campo(creado.await), "soy_yo");
    let acceso = repetido.casos.dar_acceso("t", b, MIO, "x@b.co");
    assert_eq!(campo(acceso.await), "correo");
}

#[tokio::test]
async fn guarda_lo_normalizado() {
    let m = dueno();
    let b = Uuid::new_v4();
    m.casos
        .crear_servicio("t", b, datos_servicio())
        .await
        .unwrap();
    m.casos
        .crear_barbero("t", b, datos_barbero(), true)
        .await
        .unwrap();
    m.casos.dar_acceso("t", b, MIO, " X@B.co ").await.unwrap();
    let guardados = m.casos.cambiar_ajustes("t", b, ajustes()).await.unwrap();
    assert_eq!(guardados.whatsapp.as_deref(), Some("3000000000"));
    assert_eq!(
        *m.repo.escrituras.lock().unwrap(),
        [
            "crear_servicio Corte",
            "crear_barbero 1 true",
            "dar_acceso x@b.co",
            "ajustes"
        ]
    );
}

#[tokio::test]
async fn lo_que_no_existe_no_se_encuentra() {
    let m = dueno();
    let (c, b, otro) = (&m.casos, Uuid::new_v4(), Uuid::new_v4());
    let no = |r: Result<(), ErrorAcceso>| matches!(r, Err(ErrorAcceso::NoEncontrada));
    assert!(no(c
        .cambiar_servicio("t", b, otro, datos_servicio())
        .await
        .map(drop)));
    assert!(no(c
        .cambiar_barbero("t", b, otro, datos_barbero())
        .await
        .map(drop)));
    assert!(no(c.quitar_acceso("t", b, otro).await.map(drop)));
    assert!(no(c
        .cambiar_perfil("t", b, otro, perfil("x"))
        .await
        .map(drop)));
    assert!(no(c.poner_foto("t", b, otro, &JPEG).await.map(drop)));
    assert!(no(c.foto("../secreto").await.map(drop)));
    assert_eq!(c.foto("nueva.jpg").await.unwrap().0, TipoImagen::Jpeg);
}

#[tokio::test]
async fn una_foto_mala_no_se_guarda() {
    let m = dueno();
    let b = Uuid::new_v4();
    let mut enorme = JPEG.to_vec();
    enorme.resize(MAX_FOTO + 1, 0);
    for bytes in [&b"no soy una imagen"[..], &enorme] {
        let resultado = m.casos.poner_foto("t", b, MIO, bytes).await;
        assert!(matches!(resultado, Err(ErrorAcceso::ImagenNoValida)));
    }
    assert!(m.almacen.guardadas.lock().unwrap().is_empty());
}

#[tokio::test]
async fn no_quedan_fotos_huerfanas() {
    let b = Uuid::new_v4();
    let con_anterior = || Catalogos {
        foto_anterior: Some("vieja.jpg".into()),
        ..Default::default()
    };
    let cambia = como(Rol::Dueno, con_anterior());
    cambia.casos.poner_foto("t", b, MIO, &JPEG).await.unwrap();
    assert_eq!(*cambia.almacen.borradas.lock().unwrap(), ["vieja.jpg"]);

    let quita = como(Rol::Dueno, con_anterior());
    quita.casos.quitar_foto("t", b, MIO).await.unwrap();
    assert_eq!(*quita.almacen.borradas.lock().unwrap(), ["vieja.jpg"]);

    let falla = como(
        Rol::Dueno,
        Catalogos {
            falla_foto: true,
            ..Default::default()
        },
    );
    let resultado = falla.casos.poner_foto("t", b, MIO, &JPEG).await;
    assert!(matches!(resultado, Err(ErrorAcceso::Repositorio(_))));
    assert_eq!(*falla.almacen.borradas.lock().unwrap(), ["nueva.jpg"]);
}

#[tokio::test]
async fn la_barberia_ajena_no_existe_y_la_suspendida_no_abre() {
    let b = Uuid::new_v4();
    let ajena = mundo_con(
        Accesos {
            rol: None,
            suspendida: false,
        },
        Catalogos::default(),
    );
    assert!(matches!(
        ajena.casos.servicios("t", b).await,
        Err(ErrorAcceso::NoEncontrada)
    ));
    let suspendida = mundo_con(
        Accesos {
            rol: Some(Rol::Dueno),
            suspendida: true,
        },
        Catalogos::default(),
    );
    assert!(matches!(
        suspendida.casos.barberos("t", b).await,
        Err(ErrorAcceso::BarberiaSuspendida)
    ));
}

#[tokio::test]
async fn el_horario_es_del_dueno_y_debe_ser_valido() {
    let b = Uuid::new_v4();
    let lunes = Jornada {
        dia: 0,
        entrada: 540,
        salida: 1140,
        descanso: None,
    };
    let barbero = como(Rol::Barbero, Catalogos::default());
    assert!(negado(
        barbero
            .casos
            .cambiar_horario("t", b, MIO, vec![lunes])
            .await
    ));
    let m = dueno();
    let repetido = m.casos.cambiar_horario("t", b, MIO, vec![lunes, lunes]);
    assert_eq!(campo(repetido.await), "horario");
    assert!(m.repo.escrituras.lock().unwrap().is_empty());
    m.casos
        .cambiar_horario("t", b, MIO, vec![lunes])
        .await
        .unwrap();
    assert!(matches!(
        m.casos.cambiar_horario("t", b, AJENO, vec![]).await,
        Err(ErrorAcceso::NoEncontrada)
    ));
}
