//! La cuenta del cliente (spec 16): opcional, una para todas las barberías.

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use domain::{
    Cortesia, EstadoCita, Fecha, MAX_FOTO, MAX_FOTOS_CORTE, TipoImagen, cumple_valido,
    leer_celular, leer_nota_corte, nombre_valido,
};
use uuid::Uuid;

use crate::{
    AUTORIZACION_VERSION, AlmacenDeImagenes, Avance, Enlaces, ErrorAcceso, ErrorRepositorio,
    VerificadorIdentidad, VistaEnlace,
};

const POR_PAGINA: usize = 20;

#[derive(Debug, Clone)]
pub struct CuentaCliente {
    pub id: Uuid,
    pub nombre: String,
    pub celular: Option<String>,
}

pub struct DatosCuenta {
    pub nombre: String,
    /// Vacío lo quita.
    pub celular: String,
    /// La política de datos.
    pub acepta: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoFoto {
    Perfil,
    Corte,
}

#[derive(Debug, Clone)]
pub struct FotoCliente {
    pub id: Uuid,
    pub tipo: TipoFoto,
    pub archivo: String,
}

/// Lo que el cliente deja ver de cómo le gusta el corte (spec 19).
#[derive(Debug, Clone)]
pub struct Corte {
    pub nota: String,
    pub mostrar: bool,
    pub fotos: Vec<FotoCliente>,
}

/// Todo va con el uid de la sesión: la base solo deja ver lo de esa cuenta.
#[async_trait]
pub trait RepositorioCuentas: Send + Sync {
    async fn cuenta(&self, uid: &str) -> Result<Option<CuentaCliente>, ErrorRepositorio>;

    async fn guardar(
        &self,
        uid: &str,
        nombre: &str,
        celular: Option<&str>,
        version: &str,
    ) -> Result<CuentaCliente, ErrorRepositorio>;

    async fn borrar(&self, uid: &str) -> Result<(), ErrorRepositorio>;

    /// `false`: la cita ya es de otra cuenta.
    async fn vincular(
        &self,
        uid: &str,
        cuenta: Uuid,
        barberia: Uuid,
        cita: Uuid,
    ) -> Result<bool, ErrorRepositorio>;

    /// (barbería, cita) de la cuenta.
    async fn vinculos(&self, uid: &str) -> Result<Vec<(Uuid, Uuid)>, ErrorRepositorio>;

    async fn quitar(&self, uid: &str, cita: Uuid) -> Result<(), ErrorRepositorio>;

    async fn favoritas(&self, uid: &str) -> Result<Vec<Uuid>, ErrorRepositorio>;

    async fn favorita(
        &self,
        uid: &str,
        cuenta: Uuid,
        barberia: Uuid,
        si: bool,
    ) -> Result<(), ErrorRepositorio>;

    async fn corte(&self, uid: &str) -> Result<Corte, ErrorRepositorio>;

    async fn cambiar_corte(
        &self,
        uid: &str,
        nota: &str,
        mostrar: bool,
    ) -> Result<(), ErrorRepositorio>;

    /// `false`: ya hay tres de corte.
    async fn agregar_foto(
        &self,
        uid: &str,
        cuenta: Uuid,
        tipo: TipoFoto,
        archivo: &str,
    ) -> Result<bool, ErrorRepositorio>;

    async fn quitar_foto(&self, uid: &str, id: Uuid) -> Result<(), ErrorRepositorio>;

    /// El cumpleaños anotado en la cuenta: (día, mes).
    async fn cumple(&self, uid: &str) -> Result<Option<(u8, u8)>, ErrorRepositorio>;

    /// `None` lo borra. La misma fecha conserva cuándo se anotó.
    async fn guardar_cumple(
        &self,
        uid: &str,
        cumple: Option<(u8, u8)>,
        version: &str,
    ) -> Result<(), ErrorRepositorio>;

    /// A las fichas sin fecha de las citas guardadas en esa barbería, si da cortesía.
    async fn copiar_cumple(&self, uid: &str, barberia: Uuid) -> Result<(), ErrorRepositorio>;
}

pub struct CitaGuardada {
    pub cita: Uuid,
    /// Para abrir su página, donde se confirma, cancela y califica.
    pub codigo: String,
    pub vista: VistaEnlace,
}

pub struct MisCitas {
    /// En pie y sin pasar, de la más cercana a la más lejana. Van todas.
    pub proximas: Vec<CitaGuardada>,
    /// Las demás, de la más reciente a la más antigua, por páginas.
    pub historial: Vec<CitaGuardada>,
    pub hay_mas: bool,
}

pub struct MiBarberia {
    pub id: Uuid,
    pub nombre: String,
    /// Para volver a reservar.
    pub slug: String,
    /// Citas atendidas.
    pub visitas: u32,
    /// De las estrellas que dio.
    pub promedio: Option<f64>,
    pub ultima_visita: Option<Fecha>,
    pub favorita: bool,
    /// Los de la última visita, para volver a marcarlos.
    pub servicios: Vec<Uuid>,
    /// La tarjeta, si tiene alguna cita atendida allí.
    pub fidelidad: Option<Avance>,
    /// El de su cita guardada más reciente, para cambiar sus recordatorios.
    pub codigo: String,
}

/// El cumpleaños de la cuenta y las barberías suyas que lo celebran (spec 25).
pub struct MiCumple {
    pub cumple: Option<(u8, u8)>,
    /// (nombre, lo que regala).
    pub barberias: Vec<(String, Cortesia)>,
}

pub struct Cuentas {
    verificador: Arc<dyn VerificadorIdentidad>,
    repositorio: Arc<dyn RepositorioCuentas>,
    enlaces: Arc<Enlaces>,
    /// El almacén privado.
    fotos: Arc<dyn AlmacenDeImagenes>,
}

impl Cuentas {
    pub fn new(
        verificador: Arc<dyn VerificadorIdentidad>,
        repositorio: Arc<dyn RepositorioCuentas>,
        enlaces: Arc<Enlaces>,
        fotos: Arc<dyn AlmacenDeImagenes>,
    ) -> Self {
        Self {
            verificador,
            repositorio,
            enlaces,
            fotos,
        }
    }

    pub async fn ver(&self, token: &str) -> Result<CuentaCliente, ErrorAcceso> {
        let uid = self.uid(token).await?;
        self.propia(&uid).await
    }

    pub async fn guardar(
        &self,
        token: &str,
        datos: DatosCuenta,
    ) -> Result<CuentaCliente, ErrorAcceso> {
        let uid = self.uid(token).await?;
        // Aceptar la política se exige al crearla; después solo se cambian los datos.
        if !datos.acepta && self.repositorio.cuenta(&uid).await?.is_none() {
            return Err(ErrorAcceso::DatoNoValido("acepta"));
        }
        let nombre = nombre_valido(&datos.nombre).ok_or(ErrorAcceso::DatoNoValido("nombre"))?;
        let celular = match datos.celular.trim() {
            "" => None,
            texto => Some(leer_celular(texto).ok_or(ErrorAcceso::DatoNoValido("celular"))?),
        };
        Ok(self
            .repositorio
            .guardar(&uid, nombre, celular.as_deref(), AUTORIZACION_VERSION)
            .await?)
    }

    pub async fn eliminar(&self, token: &str) -> Result<(), ErrorAcceso> {
        let uid = self.uid(token).await?;
        // Primero los archivos: si uno falla, la cuenta queda y se puede reintentar.
        for foto in self.repositorio.corte(&uid).await?.fotos {
            self.fotos.borrar(&foto.archivo).await?;
        }
        Ok(self.repositorio.borrar(&uid).await?)
    }

    pub async fn guardar_cita(&self, token: &str, codigo: &str) -> Result<(), ErrorAcceso> {
        let uid = self.uid(token).await?;
        let cuenta = self.propia(&uid).await?;
        let (barberia, cita) = self.enlaces.leer(codigo)?;
        // Una cita borrada o anonimizada no se guarda.
        self.enlaces.ver(codigo).await?;
        if !self
            .repositorio
            .vincular(&uid, cuenta.id, barberia, cita)
            .await?
        {
            return Err(ErrorAcceso::CitaDeOtraCuenta);
        }
        // Si anotó su cumpleaños, llega también a la ficha de esta cita.
        Ok(self.repositorio.copiar_cumple(&uid, barberia).await?)
    }

    pub async fn citas(&self, token: &str, pagina: u32) -> Result<MisCitas, ErrorAcceso> {
        let uid = self.uid(token).await?;
        self.propia(&uid).await?;
        let (mut proximas, mut historial) = (Vec::new(), Vec::new());
        for (barberia, ids) in self.por_barberia(&uid).await? {
            for (cita, vista) in self.enlaces.vistas(barberia, &ids).await? {
                let en_pie = matches!(
                    vista.cita.estado,
                    EstadoCita::Reservada | EstadoCita::Confirmada
                );
                let por_venir = en_pie && !vista.pasada;
                let guardada = CitaGuardada {
                    cita,
                    codigo: self.enlaces.codigo(barberia, cita),
                    vista,
                };
                if por_venir {
                    proximas.push(guardada);
                } else {
                    historial.push(guardada);
                }
            }
        }
        proximas.sort_by(|a, b| a.vista.cita.inicio_utc.cmp(&b.vista.cita.inicio_utc));
        historial.sort_by(|a, b| b.vista.cita.inicio_utc.cmp(&a.vista.cita.inicio_utc));
        let desde = (pagina as usize).saturating_mul(POR_PAGINA);
        let hay_mas = historial.len() > desde.saturating_add(POR_PAGINA);
        let historial = historial.into_iter().skip(desde).take(POR_PAGINA).collect();
        Ok(MisCitas {
            proximas,
            historial,
            hay_mas,
        })
    }

    pub async fn quitar_cita(&self, token: &str, cita: Uuid) -> Result<(), ErrorAcceso> {
        let uid = self.uid(token).await?;
        Ok(self.repositorio.quitar(&uid, cita).await?)
    }

    /// Las barberías con al menos una cita guardada: favoritas primero, luego la última visita.
    pub async fn barberias(&self, token: &str) -> Result<Vec<MiBarberia>, ErrorAcceso> {
        let uid = self.uid(token).await?;
        self.propia(&uid).await?;
        let favoritas = self.repositorio.favoritas(&uid).await?;
        let mut lista = Vec::new();
        for (barberia, ids) in self.por_barberia(&uid).await? {
            let vistas = self.enlaces.vistas(barberia, &ids).await?;
            let Some((_, primera)) = vistas.first() else {
                continue;
            };
            let atendidas: Vec<_> = vistas
                .iter()
                .filter(|(_, v)| v.cita.estado == EstadoCita::Completada)
                .map(|(_, v)| &v.cita)
                .collect();
            let estrellas: Vec<u32> = vistas
                .iter()
                .filter_map(|(_, v)| v.cita.calificacion.as_ref())
                .map(|c| c.estrellas.into())
                .collect();
            let ultima = vistas
                .iter()
                .filter(|(_, v)| v.cita.estado == EstadoCita::Completada)
                .max_by_key(|(_, v)| (v.cita.fecha, v.cita.inicio))
                .map(|(id, _)| *id);
            let fidelidad = match ultima {
                Some(cita) => self.enlaces.avance(barberia, cita).await?,
                None => None,
            };
            let Some(reciente) = vistas
                .iter()
                .max_by_key(|(_, v)| (v.cita.fecha, v.cita.inicio))
                .map(|(id, _)| *id)
            else {
                continue;
            };
            lista.push(MiBarberia {
                codigo: self.enlaces.codigo(barberia, reciente),
                fidelidad,
                id: barberia,
                nombre: primera.cita.barberia.clone(),
                slug: primera.cita.slug.clone(),
                visitas: atendidas.len() as u32,
                promedio: (!estrellas.is_empty())
                    .then(|| f64::from(estrellas.iter().sum::<u32>()) / estrellas.len() as f64),
                ultima_visita: atendidas.iter().map(|c| c.fecha).max(),
                favorita: favoritas.contains(&barberia),
                servicios: atendidas
                    .iter()
                    .max_by_key(|c| (c.fecha, c.inicio))
                    .map(|c| c.servicios.clone())
                    .unwrap_or_default(),
            });
        }
        lista.sort_by(|a, b| {
            (b.favorita, b.ultima_visita)
                .cmp(&(a.favorita, a.ultima_visita))
                .then_with(|| a.nombre.cmp(&b.nombre))
        });
        Ok(lista)
    }

    pub async fn marcar_favorita(
        &self,
        token: &str,
        barberia: Uuid,
        favorita: bool,
    ) -> Result<(), ErrorAcceso> {
        let uid = self.uid(token).await?;
        let cuenta = self.propia(&uid).await?;
        // Solo una barbería de las suyas.
        if !self.por_barberia(&uid).await?.contains_key(&barberia) {
            return Err(ErrorAcceso::NoEncontrada);
        }
        Ok(self
            .repositorio
            .favorita(&uid, cuenta.id, barberia, favorita)
            .await?)
    }

    pub async fn cumple(&self, token: &str) -> Result<MiCumple, ErrorAcceso> {
        let uid = self.uid(token).await?;
        self.propia(&uid).await?;
        let mut barberias = Vec::new();
        for (barberia, ids) in self.por_barberia(&uid).await? {
            let Some(cortesia) = self.enlaces.cortesia(barberia).await? else {
                continue;
            };
            let vistas = self.enlaces.vistas(barberia, &ids).await?;
            if let Some((_, v)) = vistas.first() {
                barberias.push((v.cita.barberia.clone(), cortesia));
            }
        }
        barberias.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(MiCumple {
            cumple: self.repositorio.cumple(&uid).await?,
            barberias,
        })
    }

    pub async fn cambiar_cumple(
        &self,
        token: &str,
        cumple: Option<(u8, u8)>,
    ) -> Result<(), ErrorAcceso> {
        let uid = self.uid(token).await?;
        self.propia(&uid).await?;
        if cumple.is_some_and(|(dia, mes)| !cumple_valido(dia, mes)) {
            return Err(ErrorAcceso::DatoNoValido("cumple"));
        }
        self.repositorio
            .guardar_cumple(&uid, cumple, AUTORIZACION_VERSION)
            .await?;
        for barberia in self.por_barberia(&uid).await?.into_keys() {
            self.repositorio.copiar_cumple(&uid, barberia).await?;
        }
        Ok(())
    }

    pub async fn corte(&self, token: &str) -> Result<Corte, ErrorAcceso> {
        let uid = self.uid(token).await?;
        self.propia(&uid).await?;
        Ok(self.repositorio.corte(&uid).await?)
    }

    pub async fn cambiar_corte(
        &self,
        token: &str,
        nota: &str,
        mostrar: bool,
    ) -> Result<Corte, ErrorAcceso> {
        let uid = self.uid(token).await?;
        self.propia(&uid).await?;
        let nota = leer_nota_corte(nota).ok_or(ErrorAcceso::DatoNoValido("nota"))?;
        self.repositorio.cambiar_corte(&uid, &nota, mostrar).await?;
        Ok(self.repositorio.corte(&uid).await?)
    }

    pub async fn subir_foto(
        &self,
        token: &str,
        tipo: TipoFoto,
        bytes: &[u8],
    ) -> Result<Corte, ErrorAcceso> {
        let uid = self.uid(token).await?;
        let cuenta = self.propia(&uid).await?;
        let formato = TipoImagen::detectar(bytes)
            .filter(|_| bytes.len() <= MAX_FOTO)
            .ok_or(ErrorAcceso::ImagenNoValida)?;
        let antes = self.repositorio.corte(&uid).await?;
        let iguales: Vec<&FotoCliente> = antes.fotos.iter().filter(|f| f.tipo == tipo).collect();
        if tipo == TipoFoto::Corte && iguales.len() >= MAX_FOTOS_CORTE {
            return Err(ErrorAcceso::FotosLlenas);
        }
        // La de perfil se reemplaza: primero se va la anterior, archivo incluido.
        if tipo == TipoFoto::Perfil {
            for foto in iguales {
                self.fotos.borrar(&foto.archivo).await?;
                self.repositorio.quitar_foto(&uid, foto.id).await?;
            }
        }
        let archivo = self.fotos.guardar(formato, bytes).await?;
        match self
            .repositorio
            .agregar_foto(&uid, cuenta.id, tipo, &archivo)
            .await
        {
            Ok(true) => Ok(self.repositorio.corte(&uid).await?),
            otro => {
                // Si tampoco se puede borrar, queda un archivo que nadie puede pedir.
                let _ = self.fotos.borrar(&archivo).await;
                otro?;
                Err(ErrorAcceso::FotosLlenas)
            }
        }
    }

    pub async fn quitar_foto(&self, token: &str, id: Uuid) -> Result<Corte, ErrorAcceso> {
        let uid = self.uid(token).await?;
        let archivo = self.archivo(&uid, id).await?;
        self.fotos.borrar(&archivo).await?;
        self.repositorio.quitar_foto(&uid, id).await?;
        Ok(self.repositorio.corte(&uid).await?)
    }

    pub async fn foto(&self, token: &str, id: Uuid) -> Result<(TipoImagen, Vec<u8>), ErrorAcceso> {
        let uid = self.uid(token).await?;
        let archivo = self.archivo(&uid, id).await?;
        let foto = self.fotos.leer(&archivo).await?;
        foto.ok_or(ErrorAcceso::NoEncontrada)
    }

    async fn archivo(&self, uid: &str, id: Uuid) -> Result<String, ErrorAcceso> {
        let corte = self.repositorio.corte(uid).await?;
        let foto = corte.fotos.into_iter().find(|f| f.id == id);
        foto.map(|f| f.archivo).ok_or(ErrorAcceso::NoEncontrada)
    }

    async fn por_barberia(&self, uid: &str) -> Result<BTreeMap<Uuid, Vec<Uuid>>, ErrorAcceso> {
        let mut mapa: BTreeMap<Uuid, Vec<Uuid>> = BTreeMap::new();
        for (barberia, cita) in self.repositorio.vinculos(uid).await? {
            mapa.entry(barberia).or_default().push(cita);
        }
        Ok(mapa)
    }

    /// Basta la sesión: el correo sin verificar no da acceso a nada ajeno.
    async fn uid(&self, token: &str) -> Result<String, ErrorAcceso> {
        let identidad = self
            .verificador
            .verificar(token)
            .await
            .map_err(|_| ErrorAcceso::SinSesion)?;
        Ok(identidad.uid)
    }

    async fn propia(&self, uid: &str) -> Result<CuentaCliente, ErrorAcceso> {
        self.repositorio
            .cuenta(uid)
            .await?
            .ok_or(ErrorAcceso::NoEncontrada)
    }
}
