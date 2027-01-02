//! Fichas de clientes (spec 08a). El dueño todo; el barbero, la nota de sus citas.

use std::sync::Arc;

use domain::{Rol, Visita, leer_celular, leer_nota, lista_csv, nombre_valido, resumir};
use uuid::Uuid;

use crate::{
    Borrado, ClienteFila, ErrorAcceso, FichaCliente, Identidades, Miembro, Nota, OrdenCliente,
    OrdenNota, RegistroDeBorrados, RepositorioClientes, ResultadoEdicion, ResultadoNota,
};

const POR_PAGINA: usize = 50;

pub struct PaginaClientes {
    pub clientes: Vec<ClienteFila>,
    pub hay_mas: bool,
    pub total: i64,
}

pub struct Clientes {
    identidades: Arc<Identidades>,
    repositorio: Arc<dyn RepositorioClientes>,
    borrados: Arc<dyn RegistroDeBorrados>,
}

impl Clientes {
    pub fn new(
        identidades: Arc<Identidades>,
        repositorio: Arc<dyn RepositorioClientes>,
        borrados: Arc<dyn RegistroDeBorrados>,
    ) -> Self {
        Self {
            identidades,
            repositorio,
            borrados,
        }
    }

    async fn del_dueno(&self, token: &str, barberia: Uuid) -> Result<Miembro, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        match m.rol {
            Rol::Dueno => Ok(m),
            Rol::Barbero => Err(ErrorAcceso::SinPermiso),
        }
    }

    pub async fn lista(
        &self,
        token: &str,
        barberia: Uuid,
        buscar: &str,
        pagina: u32,
    ) -> Result<PaginaClientes, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        let buscar = buscar.trim();
        if buscar.chars().count() > 80 {
            return Err(ErrorAcceso::DatoNoValido("buscar"));
        }
        let salto = i64::from(pagina.max(1) - 1) * POR_PAGINA as i64;
        let mut clientes = self
            .repositorio
            .lista(&m, buscar, salto, POR_PAGINA as i64 + 1)
            .await?;
        let hay_mas = clientes.len() > POR_PAGINA;
        clientes.truncate(POR_PAGINA);
        let total = self.repositorio.total(&m).await?;
        Ok(PaginaClientes {
            clientes,
            hay_mas,
            total,
        })
    }

    pub async fn ficha(
        &self,
        token: &str,
        barberia: Uuid,
        cliente: Uuid,
    ) -> Result<FichaCliente, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        let fila = self.repositorio.cliente(&m, cliente).await?;
        let fila = fila.ok_or(ErrorAcceso::NoEncontrada)?;
        let nota = self
            .repositorio
            .nota(&m, cliente)
            .await?
            .unwrap_or_default();
        let citas = self.repositorio.historial(&m, cliente).await?;
        let visitas: Vec<Visita> = citas
            .iter()
            .map(|c| Visita {
                estado: c.estado,
                barbero: &c.barbero,
                servicio: &c.servicio,
                fecha: c.fecha,
            })
            .collect();
        let resumen = resumir(&visitas);
        Ok(FichaCliente {
            cliente: fila,
            nota,
            resumen,
            citas,
        })
    }

    /// La ficha detrás de una cita; el barbero, solo si la cita es suya.
    async fn de_cita(&self, m: &Miembro, cita: Uuid) -> Result<Option<Uuid>, ErrorAcceso> {
        let fila = self.repositorio.de_cita(m, cita).await?;
        let fila = fila.ok_or(ErrorAcceso::NoEncontrada)?;
        if m.rol != Rol::Dueno && fila.usuario_del_barbero != Some(m.usuario_id) {
            return Err(ErrorAcceso::NoEncontrada);
        }
        Ok(fila.cliente)
    }

    pub async fn nota_de_cita(
        &self,
        token: &str,
        barberia: Uuid,
        cita: Uuid,
    ) -> Result<Option<Nota>, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        match self.de_cita(&m, cita).await? {
            Some(cliente) => Ok(self.repositorio.nota(&m, cliente).await?),
            None => Ok(None),
        }
    }

    pub async fn guardar_nota(
        &self,
        token: &str,
        barberia: Uuid,
        cliente: Uuid,
        orden: OrdenNota,
    ) -> Result<Nota, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        self.anotar(&m, cliente, orden).await
    }

    pub async fn guardar_nota_de_cita(
        &self,
        token: &str,
        barberia: Uuid,
        cita: Uuid,
        orden: OrdenNota,
    ) -> Result<Nota, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let cliente = self.de_cita(&m, cita).await?;
        let cliente = cliente.ok_or(ErrorAcceso::NoEncontrada)?;
        self.anotar(&m, cliente, orden).await
    }

    async fn anotar(
        &self,
        m: &Miembro,
        cliente: Uuid,
        mut orden: OrdenNota,
    ) -> Result<Nota, ErrorAcceso> {
        orden.nueva = leer_nota(&orden.nueva).ok_or(ErrorAcceso::DatoNoValido("nota"))?;
        match self.repositorio.guardar_nota(m, cliente, &orden).await? {
            ResultadoNota::Hecho | ResultadoNota::Repetido => {}
            ResultadoNota::Cambio => return Err(ErrorAcceso::NotaCambio),
            ResultadoNota::NoExiste => return Err(ErrorAcceso::NoEncontrada),
        }
        let nota = self.repositorio.nota(m, cliente).await?;
        nota.ok_or(ErrorAcceso::NoEncontrada)
    }

    /// El archivo con todos los clientes (spec 29).
    pub async fn exportar(&self, token: &str, barberia: Uuid) -> Result<String, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        Ok(lista_csv(&self.repositorio.exportar(&m).await?))
    }

    pub async fn editar(
        &self,
        token: &str,
        barberia: Uuid,
        cliente: Uuid,
        mut orden: OrdenCliente,
    ) -> Result<(), ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        orden.nombre = nombre_valido(&orden.nombre)
            .ok_or(ErrorAcceso::DatoNoValido("nombre"))?
            .to_owned();
        orden.apellido = match orden.apellido.trim() {
            "" => String::new(),
            escrito => nombre_valido(escrito)
                .ok_or(ErrorAcceso::DatoNoValido("apellido"))?
                .to_owned(),
        };
        orden.celular =
            leer_celular(orden.celular.trim()).ok_or(ErrorAcceso::DatoNoValido("celular"))?;
        match self.repositorio.editar(&m, cliente, &orden).await? {
            ResultadoEdicion::Hecho | ResultadoEdicion::Repetido => Ok(()),
            ResultadoEdicion::CelularDe(otro) => Err(ErrorAcceso::CelularRepetido(otro)),
            ResultadoEdicion::NoExiste => Err(ErrorAcceso::NoEncontrada),
        }
    }

    pub async fn anonimizar(
        &self,
        token: &str,
        barberia: Uuid,
        cliente: Uuid,
        clave: Uuid,
    ) -> Result<(), ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        match self.repositorio.anonimizar(&m, cliente, clave).await? {
            Borrado::Hecho => {}
            // Un reintento: si la marca falló la primera vez, se deja ahora. La clave la
            // pone quien llama, así que se comprueba que la ficha de verdad ya no esté.
            Borrado::Repetido => {
                if self.repositorio.cliente(&m, cliente).await?.is_some() {
                    return Ok(());
                }
            }
            Borrado::ConCitas => return Err(ErrorAcceso::ClienteConCitas),
            Borrado::NoExiste => return Err(ErrorAcceso::NoEncontrada),
        }
        self.borrados.anotar(m.barberia_id, cliente).await?;
        Ok(())
    }
}
