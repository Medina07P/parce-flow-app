//! Reportes de ingresos (spec 30).

use std::sync::Arc;

use async_trait::async_trait;
use domain::{Comparacion, Fecha, Rango, Rol, TipoPeriodo, comparacion, variacion};
use uuid::Uuid;

use crate::{ErrorAcceso, ErrorRepositorio, Identidades, Miembro};

/// Lo atendido a un barbero en los dos rangos.
pub struct IngresoBarbero {
    pub id: Uuid,
    pub nombre: String,
    pub total: i64,
    pub citas: i64,
    pub anterior: i64,
}

pub struct Cifras {
    pub total: i64,
    pub citas: i64,
    pub variacion: Option<i64>,
}

impl Cifras {
    fn de(total: i64, citas: i64, anterior: i64) -> Self {
        Self {
            total,
            citas,
            variacion: variacion(total, anterior),
        }
    }
}

pub struct Reporte {
    pub comparacion: Comparacion,
    pub total: Cifras,
    /// Solo para el dueño.
    pub barberos: Vec<(Uuid, String, Cifras)>,
}

#[async_trait]
pub trait RepositorioReportes: Send + Sync {
    /// Por nombre; el barbero solo recibe lo suyo.
    async fn ingresos(
        &self,
        m: &Miembro,
        actual: Rango,
        anterior: Rango,
    ) -> Result<Vec<IngresoBarbero>, ErrorRepositorio>;
}

pub struct Reportes {
    identidades: Arc<Identidades>,
    repositorio: Arc<dyn RepositorioReportes>,
}

impl Reportes {
    pub fn new(identidades: Arc<Identidades>, repositorio: Arc<dyn RepositorioReportes>) -> Self {
        Self {
            identidades,
            repositorio,
        }
    }

    /// Sin `fecha`, el periodo actual.
    pub async fn ingresos(
        &self,
        token: &str,
        barberia: Uuid,
        tipo: TipoPeriodo,
        fecha: Option<Fecha>,
    ) -> Result<Reporte, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        let comparacion = comparacion(tipo, fecha.unwrap_or(m.hoy), m.hoy);
        let filas = self
            .repositorio
            .ingresos(&m, comparacion.actual, comparacion.anterior)
            .await?;
        let total = Cifras::de(
            filas.iter().map(|f| f.total).sum(),
            filas.iter().map(|f| f.citas).sum(),
            filas.iter().map(|f| f.anterior).sum(),
        );
        let barberos = match m.rol {
            Rol::Dueno => filas
                .into_iter()
                .map(|f| (f.id, f.nombre, Cifras::de(f.total, f.citas, f.anterior)))
                .collect(),
            Rol::Barbero => Vec::new(),
        };
        Ok(Reporte {
            comparacion,
            total,
            barberos,
        })
    }
}
