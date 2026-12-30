use std::sync::Arc;

use domain::{
    Jornada, MAX_FOTO, Red, Rol, TipoImagen, anticipacion_valida, color_valido, descripcion_valida,
    duracion_valida, intervalo_valido, leer_enlace_de_red, leer_especialidades, leer_whatsapp,
    nombre_valido, plazo_valido, precio_valido, semana_valida,
};
use uuid::Uuid;

use crate::admin::leer_correo;
use crate::puertos_catalogo::*;
use crate::{ErrorAcceso, Identidades, Miembro};

fn enlace(
    red: Red,
    valor: Option<String>,
    campo: &'static str,
) -> Result<Option<String>, ErrorAcceso> {
    leer_enlace_de_red(red, valor.as_deref().unwrap_or_default())
        .ok_or(ErrorAcceso::DatoNoValido(campo))
}

fn exigir(condicion: bool, campo: &'static str) -> Result<(), ErrorAcceso> {
    condicion
        .then_some(())
        .ok_or(ErrorAcceso::DatoNoValido(campo))
}

fn nombre(texto: &str) -> Result<String, ErrorAcceso> {
    nombre_valido(texto)
        .map(str::to_owned)
        .ok_or(ErrorAcceso::DatoNoValido("nombre"))
}

fn servicio_limpio(mut d: DatosServicio) -> Result<DatosServicio, ErrorAcceso> {
    d.nombre = nombre(&d.nombre)?;
    exigir(duracion_valida(d.duracion_min), "duracion")?;
    exigir(precio_valido(d.precio), "precio")?;
    Ok(d)
}

fn barbero_limpio(mut d: DatosBarbero) -> Result<DatosBarbero, ErrorAcceso> {
    d.nombre = nombre(&d.nombre)?;
    exigir(color_valido(d.color), "color")?;
    d.servicios.sort_unstable();
    d.servicios.dedup();
    Ok(d)
}

/// Casos de uso de servicios, barberos, su perfil y los ajustes. Niegan por defecto.
pub struct Catalogo {
    identidades: Arc<Identidades>,
    repositorio: Arc<dyn RepositorioCatalogo>,
    pub(crate) almacen: Arc<dyn AlmacenDeImagenes>,
}

impl Catalogo {
    pub fn new(
        identidades: Arc<Identidades>,
        repositorio: Arc<dyn RepositorioCatalogo>,
        almacen: Arc<dyn AlmacenDeImagenes>,
    ) -> Self {
        Self {
            identidades,
            repositorio,
            almacen,
        }
    }

    async fn dueno(&self, token: &str, barberia: Uuid) -> Result<Miembro, ErrorAcceso> {
        let miembro = self.identidades.miembro(token, barberia).await?;
        match miembro.rol {
            Rol::Dueno => Ok(miembro),
            Rol::Barbero => Err(ErrorAcceso::SinPermiso),
        }
    }

    pub async fn servicios(
        &self,
        token: &str,
        barberia: Uuid,
    ) -> Result<Vec<Servicio>, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let mut lista = self.repositorio.servicios(&m).await?;
        if m.rol == Rol::Barbero {
            lista.retain(|s| s.activo);
        }
        Ok(lista)
    }

    pub async fn crear_servicio(
        &self,
        token: &str,
        barberia: Uuid,
        datos: DatosServicio,
    ) -> Result<Servicio, ErrorAcceso> {
        let m = self.dueno(token, barberia).await?;
        let datos = servicio_limpio(datos)?;
        let id = self.repositorio.crear_servicio(&m, &datos).await?;
        self.servicio(&m, id).await
    }

    pub async fn cambiar_servicio(
        &self,
        token: &str,
        barberia: Uuid,
        id: Uuid,
        datos: DatosServicio,
    ) -> Result<Servicio, ErrorAcceso> {
        let m = self.dueno(token, barberia).await?;
        let datos = servicio_limpio(datos)?;
        if !self.repositorio.cambiar_servicio(&m, id, &datos).await? {
            return Err(ErrorAcceso::NoEncontrada);
        }
        self.servicio(&m, id).await
    }

    async fn servicio(&self, m: &Miembro, id: Uuid) -> Result<Servicio, ErrorAcceso> {
        self.repositorio
            .servicios(m)
            .await?
            .into_iter()
            .find(|s| s.id == id)
            .ok_or(ErrorAcceso::NoEncontrada)
    }

    /// El barbero solo recibe su propia ficha.
    pub async fn barberos(&self, token: &str, barberia: Uuid) -> Result<Vec<Barbero>, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let mut lista = self.repositorio.barberos(&m).await?;
        if m.rol == Rol::Barbero {
            lista.retain(|b| b.es_mio);
        }
        Ok(lista)
    }

    async fn barbero(&self, m: &Miembro, id: Uuid) -> Result<Barbero, ErrorAcceso> {
        self.repositorio
            .barberos(m)
            .await?
            .into_iter()
            .find(|b| b.id == id)
            .ok_or(ErrorAcceso::NoEncontrada)
    }

    pub async fn crear_barbero(
        &self,
        token: &str,
        barberia: Uuid,
        datos: DatosBarbero,
        soy_yo: bool,
    ) -> Result<Barbero, ErrorAcceso> {
        let m = self.dueno(token, barberia).await?;
        let datos = barbero_limpio(datos)?;
        let guardado = self.repositorio.crear_barbero(&m, &datos, soy_yo).await?;
        self.tras_guardar(&m, guardado).await
    }

    pub async fn cambiar_barbero(
        &self,
        token: &str,
        barberia: Uuid,
        id: Uuid,
        datos: DatosBarbero,
    ) -> Result<Barbero, ErrorAcceso> {
        let m = self.dueno(token, barberia).await?;
        let datos = barbero_limpio(datos)?;
        let guardado = self.repositorio.cambiar_barbero(&m, id, &datos).await?;
        self.tras_guardar(&m, guardado).await
    }

    async fn tras_guardar(&self, m: &Miembro, g: Guardado) -> Result<Barbero, ErrorAcceso> {
        match g {
            Guardado::Hecho(id) => self.barbero(m, id).await,
            Guardado::NoExiste => Err(ErrorAcceso::NoEncontrada),
            Guardado::ServicioAjeno => Err(ErrorAcceso::DatoNoValido("servicios")),
            Guardado::YaTieneFicha => Err(ErrorAcceso::DatoNoValido("soy_yo")),
        }
    }

    pub async fn cambiar_horario(
        &self,
        token: &str,
        barberia: Uuid,
        id: Uuid,
        semana: Vec<Jornada>,
    ) -> Result<Barbero, ErrorAcceso> {
        let m = self.dueno(token, barberia).await?;
        exigir(semana_valida(&semana), "horario")?;
        if !self.repositorio.cambiar_horario(&m, id, &semana).await? {
            return Err(ErrorAcceso::NoEncontrada);
        }
        self.barbero(&m, id).await
    }

    pub async fn dar_acceso(
        &self,
        token: &str,
        barberia: Uuid,
        id: Uuid,
        correo: &str,
    ) -> Result<Barbero, ErrorAcceso> {
        let m = self.dueno(token, barberia).await?;
        let correo = leer_correo(correo)?;
        match self.repositorio.dar_acceso(&m, id, &correo).await? {
            Ligado::Hecho => self.barbero(&m, id).await,
            Ligado::NoExiste => Err(ErrorAcceso::NoEncontrada),
            Ligado::CorreoOcupado | Ligado::ConAcceso => Err(ErrorAcceso::DatoNoValido("correo")),
        }
    }

    pub async fn quitar_acceso(
        &self,
        token: &str,
        barberia: Uuid,
        id: Uuid,
    ) -> Result<Barbero, ErrorAcceso> {
        let m = self.dueno(token, barberia).await?;
        if !self.repositorio.quitar_acceso(&m, id).await? {
            return Err(ErrorAcceso::NoEncontrada);
        }
        self.barbero(&m, id).await
    }

    /// El dueño edita cualquier perfil; el barbero, solo el suyo.
    pub(crate) async fn del_perfil(
        &self,
        token: &str,
        barberia: Uuid,
        id: Uuid,
    ) -> Result<Miembro, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let ficha = self.barbero(&m, id).await;
        match m.rol {
            Rol::Dueno => ficha.map(|_| m),
            Rol::Barbero => match ficha {
                Ok(b) if b.es_mio => Ok(m),
                Ok(_) | Err(ErrorAcceso::NoEncontrada) => Err(ErrorAcceso::SinPermiso),
                Err(otro) => Err(otro),
            },
        }
    }

    pub async fn cambiar_perfil(
        &self,
        token: &str,
        barberia: Uuid,
        id: Uuid,
        d: DatosPerfil,
    ) -> Result<Barbero, ErrorAcceso> {
        let m = self.del_perfil(token, barberia, id).await?;
        let datos = DatosPerfil {
            descripcion: descripcion_valida(&d.descripcion)
                .ok_or(ErrorAcceso::DatoNoValido("descripcion"))?
                .to_owned(),
            especialidades: leer_especialidades(&d.especialidades)
                .ok_or(ErrorAcceso::DatoNoValido("especialidades"))?,
            redes: Redes {
                instagram: enlace(Red::Instagram, d.redes.instagram, "instagram")?,
                tiktok: enlace(Red::TikTok, d.redes.tiktok, "tiktok")?,
                youtube: enlace(Red::YouTube, d.redes.youtube, "youtube")?,
                facebook: enlace(Red::Facebook, d.redes.facebook, "facebook")?,
            },
        };
        if !self.repositorio.cambiar_perfil(&m, id, &datos).await? {
            return Err(ErrorAcceso::NoEncontrada);
        }
        self.barbero(&m, id).await
    }

    pub async fn poner_foto(
        &self,
        token: &str,
        barberia: Uuid,
        id: Uuid,
        bytes: &[u8],
    ) -> Result<Barbero, ErrorAcceso> {
        let m = self.del_perfil(token, barberia, id).await?;
        let tipo = TipoImagen::detectar(bytes)
            .filter(|_| bytes.len() <= MAX_FOTO)
            .ok_or(ErrorAcceso::ImagenNoValida)?;
        let nueva = self.almacen.guardar(tipo, bytes).await?;
        match self.repositorio.cambiar_foto(&m, id, Some(&nueva)).await {
            Ok(Some(anterior)) => self.olvidar(anterior).await,
            Ok(None) => {
                self.olvidar(Some(nueva)).await;
                return Err(ErrorAcceso::NoEncontrada);
            }
            Err(error) => {
                self.olvidar(Some(nueva)).await;
                return Err(error.into());
            }
        }
        self.barbero(&m, id).await
    }

    pub async fn quitar_foto(
        &self,
        token: &str,
        barberia: Uuid,
        id: Uuid,
    ) -> Result<Barbero, ErrorAcceso> {
        let m = self.del_perfil(token, barberia, id).await?;
        let anterior = self
            .repositorio
            .cambiar_foto(&m, id, None)
            .await?
            .ok_or(ErrorAcceso::NoEncontrada)?;
        self.olvidar(anterior).await;
        self.barbero(&m, id).await
    }

    /// El cambio ya está guardado: si el borrado falla, queda un archivo suelto y se anota.
    pub(crate) async fn olvidar(&self, foto: Option<String>) {
        if let Some(nombre) = foto
            && let Err(error) = self.almacen.borrar(&nombre).await
        {
            eprintln!("no se borró una foto: {error}");
        }
    }

    /// Pública: el cliente la verá al reservar. El nombre es aleatorio.
    pub async fn foto(&self, nombre: &str) -> Result<(TipoImagen, Vec<u8>), ErrorAcceso> {
        self.almacen
            .leer(nombre)
            .await?
            .ok_or(ErrorAcceso::NoEncontrada)
    }

    pub async fn ajustes(&self, token: &str, barberia: Uuid) -> Result<Ajustes, ErrorAcceso> {
        let m = self.dueno(token, barberia).await?;
        Ok(self.repositorio.ajustes(&m).await?)
    }

    pub async fn cambiar_ajustes(
        &self,
        token: &str,
        barberia: Uuid,
        mut a: Ajustes,
    ) -> Result<Ajustes, ErrorAcceso> {
        let m = self.dueno(token, barberia).await?;
        a.nombre = nombre(&a.nombre)?;
        a.whatsapp = leer_whatsapp(a.whatsapp.as_deref().unwrap_or_default())
            .map_err(|_| ErrorAcceso::DatoNoValido("whatsapp"))?;
        exigir(intervalo_valido(a.intervalo_min), "intervalo")?;
        exigir(plazo_valido(a.plazo_cancelacion_h), "plazo")?;
        exigir(anticipacion_valida(a.anticipacion_min), "anticipacion")?;
        self.repositorio.cambiar_ajustes(&m, &a).await?;
        Ok(self.repositorio.ajustes(&m).await?)
    }
}
