//! Caja (spec 22). Los ajustes y las cifras son solo del dueño.

use std::sync::Arc;

use async_trait::async_trait;
use domain::{
    BaseComision, Fecha, Medio, Rol, Totales, efectivo_esperado, porcentajes_validos, totales,
    valor_de_caja,
};
use uuid::Uuid;

use crate::{ErrorAcceso, ErrorRepositorio, Identidades, Miembro};

#[derive(Debug, Clone, Copy)]
pub struct Porcentaje {
    pub barbero: Uuid,
    /// Sin servicio es el general del barbero.
    pub servicio: Option<Uuid>,
    pub porcentaje: u8,
}

pub struct AjustesCaja {
    pub activa: bool,
    pub base: BaseComision,
    pub porcentajes: Vec<Porcentaje>,
}

/// Una cita atendida con la caja encendida.
#[derive(Debug, Clone)]
pub struct Cobro {
    pub cita: Uuid,
    pub hora: String,
    pub nombre: String,
    pub apellido: String,
    pub servicio: String,
    pub barbero: Uuid,
    pub barbero_nombre: String,
    pub precio: i64,
    pub medio: Option<Medio>,
    pub comision: i64,
}

pub struct CuentaBarbero {
    pub id: Uuid,
    pub nombre: String,
    pub atendidas: u32,
    pub cobrado: i64,
    pub comision: i64,
}

pub struct DiaCaja {
    pub fecha: Fecha,
    pub hoy: Fecha,
    pub totales: Totales,
    /// Con valor y sin medio de pago.
    pub sin_anotar: Vec<Cobro>,
    pub barberos: Vec<CuentaBarbero>,
    pub efectivo_esperado: i64,
    /// Solo en la vista de hoy.
    pub pendientes: Vec<Pendiente>,
    pub movimientos: Vec<Movimiento>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoSalida {
    Vale,
    Gasto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoMovimiento {
    Vale,
    Gasto,
    Pago,
}

pub struct NuevaSalida {
    pub clave: Uuid,
    pub tipo: TipoSalida,
    /// Solo el vale lleva barbero.
    pub barbero: Option<Uuid>,
    pub valor: i64,
    pub medio: Medio,
    pub nota: Option<String>,
}

pub struct NuevoPago {
    pub clave: Uuid,
    pub barbero: Uuid,
    /// Lo que la pantalla mostraba.
    pub comision: i64,
    pub vales: i64,
    pub medio: Medio,
}

#[derive(Debug, Clone)]
pub struct Movimiento {
    pub id: Uuid,
    pub tipo: TipoMovimiento,
    pub barbero: Option<String>,
    pub valor: i64,
    pub medio: Medio,
    pub nota: Option<String>,
    pub fecha: String,
    pub hora: String,
    /// Vale sin descontar, cualquier gasto o el último pago del barbero.
    pub borrable: bool,
}

/// Lo que se le debe a un barbero hoy.
pub struct Pendiente {
    pub barbero: Uuid,
    pub nombre: String,
    pub comision: i64,
    pub vales: i64,
}

pub enum FiltroMovimientos {
    Dia(Fecha),
    ValesPendientes(Uuid),
    UltimosPagos(Uuid),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultadoCaja {
    Hecho,
    /// El saldo ya no es el que se veía.
    Cambio,
    NoExiste,
}

pub struct MiCaja {
    pub comision: i64,
    pub vales: i64,
    pub sin_descontar: Vec<Movimiento>,
    pub pagos: Vec<Movimiento>,
}

#[async_trait]
pub trait RepositorioCaja: Send + Sync {
    async fn ajustes_de_caja(&self, m: &Miembro) -> Result<AjustesCaja, ErrorRepositorio>;
    /// `false` si algún barbero o servicio no es de la barbería.
    async fn guardar_caja(
        &self,
        m: &Miembro,
        ajustes: &AjustesCaja,
        recalcular: bool,
    ) -> Result<bool, ErrorRepositorio>;
    /// Por hora.
    async fn cobros(&self, m: &Miembro, dia: Fecha) -> Result<Vec<Cobro>, ErrorRepositorio>;
    async fn movimientos(
        &self,
        m: &Miembro,
        filtro: FiltroMovimientos,
    ) -> Result<Vec<Movimiento>, ErrorRepositorio>;
    /// Un renglón por barbero, o solo el pedido.
    async fn pendientes(
        &self,
        m: &Miembro,
        barbero: Option<Uuid>,
    ) -> Result<Vec<Pendiente>, ErrorRepositorio>;
    /// `false` si el barbero no es de la barbería. Reenviarlo no crea otro.
    async fn anotar_salida(&self, m: &Miembro, s: &NuevaSalida) -> Result<bool, ErrorRepositorio>;
    /// `Cambio` si es un vale que ya se descontó.
    async fn borrar_salida(&self, m: &Miembro, id: Uuid)
    -> Result<ResultadoCaja, ErrorRepositorio>;
    async fn pagar(&self, m: &Miembro, p: &NuevoPago) -> Result<ResultadoCaja, ErrorRepositorio>;
    async fn anular_pago(&self, m: &Miembro, id: Uuid) -> Result<ResultadoCaja, ErrorRepositorio>;
    /// La ficha de barbero de quien pregunta.
    async fn mi_ficha(&self, m: &Miembro) -> Result<Option<Uuid>, ErrorRepositorio>;
}

pub struct Caja {
    identidades: Arc<Identidades>,
    repositorio: Arc<dyn RepositorioCaja>,
}

impl Caja {
    pub fn new(identidades: Arc<Identidades>, repositorio: Arc<dyn RepositorioCaja>) -> Self {
        Self {
            identidades,
            repositorio,
        }
    }

    async fn del_dueno(&self, token: &str, barberia: Uuid) -> Result<Miembro, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        match m.rol {
            Rol::Dueno => Ok(m),
            Rol::Barbero => Err(ErrorAcceso::SinPermiso),
        }
    }

    pub async fn ajustes(&self, token: &str, barberia: Uuid) -> Result<AjustesCaja, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        Ok(self.repositorio.ajustes_de_caja(&m).await?)
    }

    pub async fn guardar(
        &self,
        token: &str,
        barberia: Uuid,
        ajustes: AjustesCaja,
        recalcular: bool,
    ) -> Result<AjustesCaja, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        let claves = ajustes
            .porcentajes
            .iter()
            .map(|p| ((p.barbero, p.servicio), p.porcentaje));
        if !porcentajes_validos(claves)
            || !self
                .repositorio
                .guardar_caja(&m, &ajustes, recalcular)
                .await?
        {
            return Err(ErrorAcceso::DatoNoValido("porcentajes"));
        }
        Ok(self.repositorio.ajustes_de_caja(&m).await?)
    }

    /// Sin `fecha`, el día de hoy.
    pub async fn dia(
        &self,
        token: &str,
        barberia: Uuid,
        fecha: Option<Fecha>,
    ) -> Result<DiaCaja, ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        let fecha = fecha.unwrap_or(m.hoy);
        let cobros = self.repositorio.cobros(&m, fecha).await?;
        let mut barberos: Vec<CuentaBarbero> = Vec::new();
        for c in &cobros {
            let i = barberos
                .iter()
                .position(|b| b.id == c.barbero)
                .unwrap_or_else(|| {
                    barberos.push(CuentaBarbero {
                        id: c.barbero,
                        nombre: c.barbero_nombre.clone(),
                        atendidas: 0,
                        cobrado: 0,
                        comision: 0,
                    });
                    barberos.len() - 1
                });
            barberos[i].atendidas += 1;
            barberos[i].cobrado += c.precio;
            barberos[i].comision += c.comision;
        }
        barberos.sort_by(|a, b| a.nombre.cmp(&b.nombre));
        let movimientos = self
            .repositorio
            .movimientos(&m, FiltroMovimientos::Dia(fecha))
            .await?;
        let pendientes = if fecha == m.hoy {
            let mut todos = self.repositorio.pendientes(&m, None).await?;
            todos.retain(|p| p.comision > 0 || p.vales > 0);
            todos
        } else {
            Vec::new()
        };
        let totales = totales(cobros.iter().map(|c| (c.medio, c.precio)));
        let esperado = efectivo_esperado(
            totales.de(Medio::Efectivo),
            movimientos.iter().map(|x| (x.medio, x.valor)),
        );
        Ok(DiaCaja {
            fecha,
            hoy: m.hoy,
            totales,
            efectivo_esperado: esperado,
            pendientes,
            movimientos,
            sin_anotar: cobros
                .into_iter()
                .filter(|c| c.medio.is_none() && c.precio > 0)
                .collect(),
            barberos,
        })
    }

    pub async fn anotar_salida(
        &self,
        token: &str,
        barberia: Uuid,
        mut salida: NuevaSalida,
    ) -> Result<(), ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        if !valor_de_caja(salida.valor) {
            return Err(ErrorAcceso::DatoNoValido("valor"));
        }
        salida.nota = salida
            .nota
            .map(|n| n.trim().to_owned())
            .filter(|n| !n.is_empty());
        if salida
            .nota
            .as_ref()
            .is_some_and(|n| n.chars().count() > 100)
        {
            return Err(ErrorAcceso::DatoNoValido("nota"));
        }
        if salida.barbero.is_some() != (salida.tipo == TipoSalida::Vale)
            || !self.repositorio.anotar_salida(&m, &salida).await?
        {
            return Err(ErrorAcceso::DatoNoValido("barbero_id"));
        }
        Ok(())
    }

    fn resuelto(resultado: ResultadoCaja) -> Result<(), ErrorAcceso> {
        match resultado {
            ResultadoCaja::Hecho => Ok(()),
            ResultadoCaja::Cambio => Err(ErrorAcceso::SaldoCambio),
            ResultadoCaja::NoExiste => Err(ErrorAcceso::NoEncontrada),
        }
    }

    pub async fn borrar_salida(
        &self,
        token: &str,
        barberia: Uuid,
        id: Uuid,
    ) -> Result<(), ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        Self::resuelto(self.repositorio.borrar_salida(&m, id).await?)
    }

    pub async fn pagar(
        &self,
        token: &str,
        barberia: Uuid,
        pago: NuevoPago,
    ) -> Result<(), ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        Self::resuelto(self.repositorio.pagar(&m, &pago).await?)
    }

    pub async fn anular_pago(
        &self,
        token: &str,
        barberia: Uuid,
        id: Uuid,
    ) -> Result<(), ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        Self::resuelto(self.repositorio.anular_pago(&m, id).await?)
    }

    /// Lo de quien pregunta; sin ficha de barbero no hay nada que mostrar.
    pub async fn mia(&self, token: &str, barberia: Uuid) -> Result<MiCaja, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let ficha = self
            .repositorio
            .mi_ficha(&m)
            .await?
            .ok_or(ErrorAcceso::NoEncontrada)?;
        let pendiente = self.repositorio.pendientes(&m, Some(ficha)).await?.pop();
        let (comision, vales) = pendiente.map_or((0, 0), |p| (p.comision, p.vales));
        Ok(MiCaja {
            comision,
            vales,
            sin_descontar: self
                .repositorio
                .movimientos(&m, FiltroMovimientos::ValesPendientes(ficha))
                .await?,
            pagos: self
                .repositorio
                .movimientos(&m, FiltroMovimientos::UltimosPagos(ficha))
                .await?,
        })
    }
}
