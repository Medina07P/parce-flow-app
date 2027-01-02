use std::sync::{Arc, Mutex};

use application::*;
use async_trait::async_trait;
use domain::{Fecha, Jornada, MAX_FOTO, MAX_PORTADA, RedVideo, Rol, TipoImagen};
use uuid::Uuid;

const JPEG: [u8; 4] = [0xFF, 0xD8, 0xFF, 0xE0];
const MIO: Uuid = Uuid::from_u128(1);
const AJENO: Uuid = Uuid::from_u128(2);
const VIDEO: &str = "https://www.tiktok.com/@juan/video/1";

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

struct Accesos(Rol);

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
        Ok(Some(BarberiaDeUsuario {
            id: barberia,
            slug: "el-corte".into(),
            nombre: "El Corte".into(),
            zona_horaria: "America/Bogota".into(),
            moneda: "COP".into(),
            paga_hasta: Fecha::desde_dias(20_000),
            suspendida: false,
            en_prueba: false,
            pidio_premium: false,
            rol: self.0,
        }))
    }
}

/// Del catálogo, el portafolio solo necesita saber de quién es cada ficha.
struct Fichas;

fn ficha(id: Uuid, es_mio: bool) -> Barbero {
    Barbero {
        id,
        nombre: "Santi".into(),
        color: 0,
        identificador: "santi".into(),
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
impl RepositorioCatalogo for Fichas {
    async fn barberos(&self, _: &Miembro) -> Result<Vec<Barbero>, ErrorRepositorio> {
        Ok(vec![ficha(MIO, true), ficha(AJENO, false)])
    }
    async fn servicios(&self, _: &Miembro) -> Result<Vec<Servicio>, ErrorRepositorio> {
        unimplemented!()
    }
    async fn crear_servicio(
        &self,
        _: &Miembro,
        _: &DatosServicio,
    ) -> Result<Uuid, ErrorRepositorio> {
        unimplemented!()
    }
    async fn cambiar_servicio(
        &self,
        _: &Miembro,
        _: Uuid,
        _: &DatosServicio,
    ) -> Result<bool, ErrorRepositorio> {
        unimplemented!()
    }
    async fn crear_barbero(
        &self,
        _: &Miembro,
        _: &DatosBarbero,
        _: bool,
    ) -> Result<Guardado, ErrorRepositorio> {
        unimplemented!()
    }
    async fn cambiar_barbero(
        &self,
        _: &Miembro,
        _: Uuid,
        _: &DatosBarbero,
    ) -> Result<Guardado, ErrorRepositorio> {
        unimplemented!()
    }
    async fn cambiar_horario(
        &self,
        _: &Miembro,
        _: Uuid,
        _: &[Jornada],
    ) -> Result<bool, ErrorRepositorio> {
        unimplemented!()
    }
    async fn dar_acceso(&self, _: &Miembro, _: Uuid, _: &str) -> Result<Ligado, ErrorRepositorio> {
        unimplemented!()
    }
    async fn quitar_acceso(&self, _: &Miembro, _: Uuid) -> Result<bool, ErrorRepositorio> {
        unimplemented!()
    }
    async fn cambiar_perfil(
        &self,
        _: &Miembro,
        _: Uuid,
        _: &DatosPerfil,
    ) -> Result<bool, ErrorRepositorio> {
        unimplemented!()
    }
    async fn cambiar_foto(
        &self,
        _: &Miembro,
        _: Uuid,
        _: Option<&str>,
    ) -> Result<Option<Option<String>>, ErrorRepositorio> {
        unimplemented!()
    }
    async fn ajustes(&self, _: &Miembro) -> Result<Ajustes, ErrorRepositorio> {
        unimplemented!()
    }
    async fn cambiar_ajustes(&self, _: &Miembro, _: &Ajustes) -> Result<(), ErrorRepositorio> {
        unimplemented!()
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
    async fn leer(&self, _: &str) -> Result<Option<(TipoImagen, Vec<u8>)>, ErrorRepositorio> {
        Ok(None)
    }
    async fn borrar(&self, nombre: &str) -> Result<(), ErrorRepositorio> {
        self.borradas.lock().unwrap().push(nombre.into());
        Ok(())
    }
}

#[derive(Default)]
struct Albumes {
    ya_hay: usize,
    confirmado: bool,
    lleno_al_guardar: bool,
    falla: bool,
    publicadas: Mutex<Vec<(Medio, String, bool)>>,
}

#[async_trait]
impl RepositorioPortafolio for Albumes {
    async fn album(&self, _: &Miembro, _: Uuid) -> Result<Album, ErrorRepositorio> {
        Ok(Album {
            publicaciones: (0..self.ya_hay)
                .map(|n| Publicacion {
                    id: Uuid::from_u128(n as u128),
                    medio: Medio::Foto,
                    portada: "a.jpg".into(),
                    texto: String::new(),
                })
                .collect(),
            permiso_confirmado: self.confirmado,
        })
    }
    async fn publicar(
        &self,
        _: &Miembro,
        _: Uuid,
        medio: &Medio,
        _: &str,
        texto: &str,
        confirma: bool,
    ) -> Result<AltaPublicacion, ErrorRepositorio> {
        if self.falla {
            return Err(ErrorRepositorio("caída".into()));
        }
        if self.lleno_al_guardar {
            return Ok(AltaPublicacion::Lleno);
        }
        self.publicadas
            .lock()
            .unwrap()
            .push((medio.clone(), texto.into(), confirma));
        Ok(AltaPublicacion::Hecha)
    }
    async fn quitar(
        &self,
        _: &Miembro,
        _: Uuid,
        publicacion: Uuid,
    ) -> Result<Option<String>, ErrorRepositorio> {
        Ok((publicacion == Uuid::from_u128(7)).then(|| "vieja.jpg".into()))
    }
}

/// Anota lo que le piden.
#[derive(Default)]
struct Portadas {
    completo: Mutex<Option<String>>,
    web: Mutex<DeLaWeb>,
    responde: Option<Vec<u8>>,
    pedidas: Mutex<Vec<(RedVideo, String)>>,
}

#[async_trait]
impl ObtenedorDePortadas for Portadas {
    async fn portada(&self, red: RedVideo, enlace: &str) -> Option<Vec<u8>> {
        self.pedidas.lock().unwrap().push((red, enlace.into()));
        self.responde.clone()
    }

    async fn de_la_web(&self, _: &str) -> DeLaWeb {
        self.web.lock().unwrap().clone()
    }

    async fn enlace_completo(&self, _: RedVideo, _: &str) -> Option<String> {
        self.completo.lock().unwrap().clone()
    }
}

struct Mundo {
    casos: Portafolio,
    repo: Arc<Albumes>,
    almacen: Arc<Almacen>,
    portadas: Arc<Portadas>,
}

fn mundo(rol: Rol, repo: Albumes, portada: Option<Vec<u8>>) -> Mundo {
    let identidades = Arc::new(Identidades::new(
        Arc::new(Verificador),
        Arc::new(Accesos(rol)),
        Arc::new(RelojFijo),
    ));
    let almacen = Arc::new(Almacen::default());
    let repo = Arc::new(repo);
    let portadas = Arc::new(Portadas {
        responde: portada,
        ..Portadas::default()
    });
    let catalogo = Arc::new(Catalogo::new(
        identidades,
        Arc::new(Fichas),
        almacen.clone(),
    ));
    Mundo {
        casos: Portafolio::new(catalogo, repo.clone(), portadas.clone()),
        repo,
        almacen,
        portadas,
    }
}

fn dueno(repo: Albumes) -> Mundo {
    mundo(Rol::Dueno, repo, None)
}

fn confirmado() -> Albumes {
    Albumes {
        confirmado: true,
        ..Albumes::default()
    }
}

fn foto() -> Envio {
    Envio {
        enlace: None,
        imagen: Some(JPEG.to_vec()),
        texto: " Degradado ".into(),
        acepta: false,
    }
}

fn video(imagen: Option<Vec<u8>>) -> Envio {
    Envio {
        enlace: Some(VIDEO.into()),
        imagen,
        texto: String::new(),
        acepta: false,
    }
}

async fn publicar(m: &Mundo, barbero: Uuid, envio: Envio) -> Result<Album, ErrorAcceso> {
    m.casos
        .publicar("t", Uuid::from_u128(5), barbero, envio)
        .await
}

fn nada_guardado(m: &Mundo) {
    assert!(m.almacen.guardadas.lock().unwrap().is_empty());
    assert!(m.repo.publicadas.lock().unwrap().is_empty());
}

#[tokio::test]
async fn el_barbero_no_toca_el_portafolio_de_otro() {
    let m = mundo(Rol::Barbero, confirmado(), None);
    let barberia = Uuid::from_u128(5);
    assert!(matches!(
        m.casos.album("t", barberia, AJENO).await,
        Err(ErrorAcceso::SinPermiso)
    ));
    assert!(matches!(
        publicar(&m, AJENO, foto()).await,
        Err(ErrorAcceso::SinPermiso)
    ));
    assert!(matches!(
        m.casos
            .quitar("t", barberia, AJENO, Uuid::from_u128(7))
            .await,
        Err(ErrorAcceso::SinPermiso)
    ));
    nada_guardado(&m);
    assert!(m.almacen.borradas.lock().unwrap().is_empty());
    publicar(&m, MIO, foto()).await.unwrap();
}

#[tokio::test]
async fn publica_una_foto_con_su_texto() {
    let m = dueno(confirmado());
    publicar(&m, AJENO, foto()).await.unwrap();
    assert_eq!(
        *m.repo.publicadas.lock().unwrap(),
        [(Medio::Foto, "Degradado".to_owned(), false)]
    );
}

#[tokio::test]
async fn la_primera_vez_pide_confirmar_el_permiso() {
    let m = dueno(Albumes::default());
    assert!(matches!(
        publicar(&m, MIO, foto()).await,
        Err(ErrorAcceso::PermisoDeImagenRequerido)
    ));
    nada_guardado(&m);
    publicar(
        &m,
        MIO,
        Envio {
            acepta: true,
            ..foto()
        },
    )
    .await
    .unwrap();
    assert!(m.repo.publicadas.lock().unwrap()[0].2);
}

#[tokio::test]
async fn no_caben_mas_de_treinta() {
    let m = dueno(Albumes {
        ya_hay: 30,
        ..confirmado()
    });
    assert!(matches!(
        publicar(&m, MIO, foto()).await,
        Err(ErrorAcceso::PortafolioLleno)
    ));
    nada_guardado(&m);
}

#[tokio::test]
async fn si_no_se_guarda_no_queda_el_archivo() {
    for repo in [
        Albumes {
            lleno_al_guardar: true,
            ..confirmado()
        },
        Albumes {
            falla: true,
            ..confirmado()
        },
    ] {
        let lleno = repo.lleno_al_guardar;
        let m = dueno(repo);
        let fallo = publicar(&m, MIO, foto()).await.err().unwrap();
        assert_eq!(matches!(fallo, ErrorAcceso::PortafolioLleno), lleno);
        assert_eq!(*m.almacen.borradas.lock().unwrap(), ["nueva.jpg"]);
    }
}

#[tokio::test]
async fn rechaza_lo_que_no_vale() {
    let m = dueno(confirmado());
    let mut pesada = JPEG.to_vec();
    pesada.resize(MAX_FOTO + 1, 0);
    for imagen in [None, Some(b"<svg/>".to_vec()), Some(pesada), Some(vec![])] {
        assert!(matches!(
            publicar(&m, MIO, Envio { imagen, ..foto() }).await,
            Err(ErrorAcceso::ImagenNoValida)
        ));
    }
    let largo = Envio {
        texto: "a".repeat(81),
        ..foto()
    };
    assert!(matches!(
        publicar(&m, MIO, largo).await,
        Err(ErrorAcceso::DatoNoValido("texto"))
    ));
    let ajeno = Envio {
        enlace: Some("http://vimeo.com/1".into()),
        ..video(None)
    };
    assert!(matches!(
        publicar(&m, MIO, ajeno).await,
        Err(ErrorAcceso::EnlaceNoValido)
    ));
    nada_guardado(&m);
    assert!(m.portadas.pedidas.lock().unwrap().is_empty());
}

#[tokio::test]
async fn al_video_le_busca_la_portada() {
    let m = mundo(Rol::Dueno, confirmado(), Some(JPEG.to_vec()));
    publicar(&m, MIO, video(None)).await.unwrap();
    assert_eq!(
        *m.portadas.pedidas.lock().unwrap(),
        [(RedVideo::TikTok, VIDEO.to_owned())]
    );
    assert_eq!(
        m.repo.publicadas.lock().unwrap()[0].0,
        Medio::Video {
            red: RedVideo::TikTok,
            enlace: VIDEO.into()
        }
    );
}

#[tokio::test]
async fn el_enlace_corto_de_tiktok_se_guarda_completo() {
    let corto = "https://vm.tiktok.com/ZMabc/";
    for (respuesta, guardado) in [
        (Some(VIDEO), VIDEO),
        (None, corto),
        // Lo que no sea un video de TikTok no se cree.
        (Some("https://malo.co/a"), corto),
    ] {
        let m = mundo(Rol::Dueno, confirmado(), Some(JPEG.to_vec()));
        *m.portadas.completo.lock().unwrap() = respuesta.map(str::to_owned);
        let envio = Envio {
            enlace: Some(corto.into()),
            ..video(None)
        };
        publicar(&m, MIO, envio).await.unwrap();
        assert_eq!(
            m.repo.publicadas.lock().unwrap()[0].0,
            Medio::Video {
                red: RedVideo::TikTok,
                enlace: guardado.into()
            }
        );
    }
}

#[tokio::test]
async fn los_enlaces_de_compartir_se_guardan_completos() {
    for (red, corto, completo) in [
        (
            RedVideo::Instagram,
            "https://www.instagram.com/share/GJ9FORyQt",
            "https://www.instagram.com/reel/DhIapmHJF2X/",
        ),
        (
            RedVideo::Facebook,
            "https://www.facebook.com/share/v/1AbCd/",
            "https://www.facebook.com/reel/99",
        ),
    ] {
        // Si la red no contesta, se publica igual con el enlace pegado.
        for (respuesta, guardado) in [(Some(completo), completo), (None, corto)] {
            let m = mundo(Rol::Dueno, confirmado(), None);
            *m.portadas.completo.lock().unwrap() = respuesta.map(str::to_owned);
            let envio = Envio {
                enlace: Some(corto.into()),
                ..video(Some(JPEG.to_vec()))
            };
            publicar(&m, MIO, envio).await.unwrap();
            assert_eq!(
                m.repo.publicadas.lock().unwrap()[0].0,
                Medio::Video {
                    red,
                    enlace: guardado.into()
                }
            );
        }
    }
}

#[tokio::test]
async fn un_enlace_de_otro_sitio_trae_lo_que_ofrezca() {
    let pagina = "https://www.pexels.com/video/1/";
    let marco = Reproductor::Marco("https://www.pexels.com/embed/1".into());
    let envio = || Envio {
        enlace: Some(pagina.into()),
        ..video(None)
    };

    let m = mundo(Rol::Dueno, confirmado(), None);
    *m.portadas.web.lock().unwrap() = DeLaWeb {
        portada: Some(JPEG.to_vec()),
        reproductor: Some(marco.clone()),
    };
    publicar(&m, MIO, envio()).await.unwrap();
    assert_eq!(
        m.repo.publicadas.lock().unwrap()[0].0,
        Medio::Web {
            enlace: pagina.into(),
            reproductor: Some(marco)
        }
    );

    // Sin portada la pide; con una propia se publica igual.
    let m = mundo(Rol::Dueno, confirmado(), None);
    assert!(matches!(
        publicar(&m, MIO, envio()).await,
        Err(ErrorAcceso::PortadaRequerida)
    ));
    let propia = Envio {
        imagen: Some(JPEG.to_vec()),
        ..envio()
    };
    publicar(&m, MIO, propia).await.unwrap();
}

#[tokio::test]
async fn sin_portada_pide_que_la_suban() {
    let mut enorme = JPEG.to_vec();
    enorme.resize(MAX_PORTADA + 1, 0);
    for respuesta in [None, Some(b"<html>".to_vec()), Some(enorme)] {
        let m = mundo(Rol::Dueno, confirmado(), respuesta);
        assert!(matches!(
            publicar(&m, MIO, video(None)).await,
            Err(ErrorAcceso::PortadaRequerida)
        ));
        nada_guardado(&m);
    }
}

#[tokio::test]
async fn con_portada_propia_no_la_busca() {
    let m = dueno(confirmado());
    publicar(&m, MIO, video(Some(JPEG.to_vec()))).await.unwrap();
    assert!(m.portadas.pedidas.lock().unwrap().is_empty());
}

#[tokio::test]
async fn quitar_borra_tambien_el_archivo() {
    let m = dueno(confirmado());
    let barberia = Uuid::from_u128(5);
    assert!(matches!(
        m.casos.quitar("t", barberia, MIO, Uuid::from_u128(8)).await,
        Err(ErrorAcceso::NoEncontrada)
    ));
    m.casos
        .quitar("t", barberia, MIO, Uuid::from_u128(7))
        .await
        .unwrap();
    assert_eq!(*m.almacen.borradas.lock().unwrap(), ["vieja.jpg"]);
}
