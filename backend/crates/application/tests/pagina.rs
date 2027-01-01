use std::sync::{Arc, Mutex};

use application::*;
use async_trait::async_trait;
use domain::{Fecha, MAX_FOTO, Rol, TipoImagen};
use uuid::Uuid;

const JPEG: [u8; 4] = [0xFF, 0xD8, 0xFF, 0xE0];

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

#[derive(Default)]
struct Repo {
    pagina: Mutex<MiPagina>,
    guardadas: Mutex<u32>,
    falla_la_imagen: bool,
}

#[async_trait]
impl RepositorioPagina for Repo {
    async fn pagina(&self, _: &Miembro) -> Result<MiPagina, ErrorRepositorio> {
        Ok(self.pagina.lock().unwrap().clone())
    }
    async fn guardar_pagina(
        &self,
        _: &Miembro,
        datos: &DatosPagina,
    ) -> Result<(), ErrorRepositorio> {
        *self.guardadas.lock().unwrap() += 1;
        self.pagina.lock().unwrap().datos = datos.clone();
        Ok(())
    }
    async fn cambiar_imagen(
        &self,
        _: &Miembro,
        cual: ImagenLocal,
        nombre: Option<&str>,
    ) -> Result<Option<String>, ErrorRepositorio> {
        if self.falla_la_imagen {
            return Err(ErrorRepositorio("sin conexión".into()));
        }
        let mut pagina = self.pagina.lock().unwrap();
        let hueco = match cual {
            ImagenLocal::Logo => &mut pagina.logo,
            ImagenLocal::Portada => &mut pagina.portada,
        };
        Ok(std::mem::replace(hueco, nombre.map(str::to_owned)))
    }
}

#[derive(Default)]
struct Almacen {
    guardados: Mutex<u32>,
    borrados: Mutex<Vec<String>>,
}

#[async_trait]
impl AlmacenDeImagenes for Almacen {
    async fn guardar(&self, _: TipoImagen, _: &[u8]) -> Result<String, ErrorRepositorio> {
        let mut n = self.guardados.lock().unwrap();
        *n += 1;
        Ok(format!("{n}.jpg"))
    }
    async fn leer(&self, _: &str) -> Result<Option<(TipoImagen, Vec<u8>)>, ErrorRepositorio> {
        Ok(None)
    }
    async fn borrar(&self, nombre: &str) -> Result<(), ErrorRepositorio> {
        self.borrados.lock().unwrap().push(nombre.into());
        Ok(())
    }
}

fn casos(rol: Rol, repo: Repo) -> (PaginaLocal, Arc<Repo>, Arc<Almacen>) {
    let identidades = Arc::new(Identidades::new(
        Arc::new(Verificador),
        Arc::new(Accesos(rol)),
        Arc::new(RelojFijo),
    ));
    let repo = Arc::new(repo);
    let almacen = Arc::new(Almacen::default());
    let casos = PaginaLocal::new(identidades, repo.clone(), almacen.clone());
    (casos, repo, almacen)
}

const BARBERIA: Uuid = Uuid::from_u128(7);

fn datos() -> DatosPagina {
    DatosPagina {
        descripcion: "  Sin afán.  ".into(),
        direccion: "Calle 5".into(),
        mapa: Some("https://maps.app.goo.gl/x".into()),
        redes: Redes {
            instagram: Some("https://instagram.com/elcorte".into()),
            tiktok: Some("  ".into()),
            ..Redes::default()
        },
        paleta: "mora".into(),
        fondo: None,
    }
}

#[tokio::test]
async fn un_barbero_no_ve_ni_cambia_la_pagina() {
    let (casos, repo, almacen) = casos(Rol::Barbero, Repo::default());
    let negado = |r: Result<MiPagina, ErrorAcceso>| matches!(r, Err(ErrorAcceso::SinPermiso));
    assert!(negado(casos.ver("t", BARBERIA).await));
    assert!(negado(casos.guardar("t", BARBERIA, datos()).await));
    assert!(negado(
        casos.poner("t", BARBERIA, ImagenLocal::Logo, &JPEG).await
    ));
    assert!(negado(casos.quitar("t", BARBERIA, ImagenLocal::Logo).await));
    assert_eq!(*repo.guardadas.lock().unwrap(), 0);
    assert_eq!(*almacen.guardados.lock().unwrap(), 0);
}

#[tokio::test]
async fn el_dueno_guarda_lo_que_escribe_ya_limpio() {
    let (casos, _, _) = casos(Rol::Dueno, Repo::default());
    let pagina = casos.guardar("t", BARBERIA, datos()).await.unwrap();
    assert_eq!(pagina.datos.descripcion, "Sin afán.");
    assert_eq!(pagina.datos.redes.tiktok, None);
    assert_eq!(pagina.datos.paleta, "mora");
}

#[tokio::test]
async fn cada_dato_malo_dice_cual_es_y_no_guarda() {
    let (casos, repo, _) = casos(Rol::Dueno, Repo::default());
    type Estropear = fn(&mut DatosPagina);
    let malos: [(&str, Estropear); 5] = [
        ("descripcion_local", |d| d.descripcion = "a".repeat(201)),
        ("direccion", |d| d.direccion = "a".repeat(121)),
        ("mapa", |d| d.mapa = Some("https://malo.co/x".into())),
        ("youtube", |d| {
            d.redes.youtube = Some("http://youtube.com/x".into())
        }),
        ("paleta", |d| d.paleta = "neon".into()),
    ];
    for (campo, estropear) in malos {
        let mut pedido = datos();
        estropear(&mut pedido);
        let error = casos.guardar("t", BARBERIA, pedido).await.unwrap_err();
        assert!(
            matches!(error, ErrorAcceso::DatoNoValido(c) if c == campo),
            "{campo}: {error:?}"
        );
    }
    assert_eq!(*repo.guardadas.lock().unwrap(), 0);
}

#[tokio::test]
async fn solo_entra_una_imagen_que_quepa() {
    let (casos, _, almacen) = casos(Rol::Dueno, Repo::default());
    let mut grande = JPEG.to_vec();
    grande.resize(MAX_FOTO + 1, 0);
    for bytes in [&b"<svg></svg>"[..], &grande] {
        let error = casos
            .poner("t", BARBERIA, ImagenLocal::Portada, bytes)
            .await
            .unwrap_err();
        assert!(matches!(error, ErrorAcceso::ImagenNoValida), "{error:?}");
    }
    assert_eq!(*almacen.guardados.lock().unwrap(), 0);
}

#[tokio::test]
async fn al_reemplazar_o_quitar_se_borra_el_archivo() {
    let (casos, _, almacen) = casos(Rol::Dueno, Repo::default());
    let logo = ImagenLocal::Logo;
    casos.poner("t", BARBERIA, logo, &JPEG).await.unwrap();
    let pagina = casos.poner("t", BARBERIA, logo, &JPEG).await.unwrap();
    assert_eq!(pagina.logo.as_deref(), Some("2.jpg"));
    let pagina = casos.quitar("t", BARBERIA, logo).await.unwrap();
    assert_eq!(pagina.logo, None);
    assert_eq!(*almacen.borrados.lock().unwrap(), ["1.jpg", "2.jpg"]);
}

#[tokio::test]
async fn si_no_se_puede_anotar_no_queda_el_archivo_suelto() {
    let repo = Repo {
        falla_la_imagen: true,
        ..Repo::default()
    };
    let (casos, _, almacen) = casos(Rol::Dueno, repo);
    assert!(
        casos
            .poner("t", BARBERIA, ImagenLocal::Logo, &JPEG)
            .await
            .is_err()
    );
    assert_eq!(*almacen.borrados.lock().unwrap(), ["1.jpg"]);
}
