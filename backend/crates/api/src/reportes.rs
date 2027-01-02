//! Reportes de ingresos (spec 30).

use std::sync::Arc;

use application::{Cifras, ErrorAcceso, Reporte, Reportes};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::get,
};
use domain::{Fecha, TipoPeriodo};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::errores::ErrorApi;
use crate::identidad::Token;

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ReportePedido {
    /// `semana` (valor inicial) o `mes`.
    periodo: Option<String>,
    /// Cualquier día del periodo; sin ella, el actual.
    fecha: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct CifrasDato {
    total: i64,
    citas: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    variacion: Option<i64>,
}

impl From<Cifras> for CifrasDato {
    fn from(c: Cifras) -> Self {
        Self {
            total: c.total,
            citas: c.citas,
            variacion: c.variacion,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct BarberoReporteDato {
    id: Uuid,
    nombre: String,
    cifras: CifrasDato,
}

#[derive(Serialize, ToSchema)]
pub struct ReporteRespuesta {
    desde: String,
    /// Último día del periodo entero, aunque no haya llegado.
    hasta: String,
    en_curso: bool,
    total: CifrasDato,
    barberos: Vec<BarberoReporteDato>,
}

impl From<Reporte> for ReporteRespuesta {
    fn from(r: Reporte) -> Self {
        Self {
            desde: r.comparacion.periodo.desde.to_string(),
            hasta: r.comparacion.periodo.hasta.to_string(),
            en_curso: r.comparacion.en_curso,
            total: r.total.into(),
            barberos: r
                .barberos
                .into_iter()
                .map(|(id, nombre, cifras)| BarberoReporteDato {
                    id,
                    nombre,
                    cifras: cifras.into(),
                })
                .collect(),
        }
    }
}

#[utoipa::path(get, path = "/v1/barberias/{id}/reportes",
    params(("id" = Uuid, Path), ReportePedido),
    responses((status = 200, body = ReporteRespuesta)))]
pub async fn reporte(
    State(casos): State<Arc<Reportes>>,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Query(pedido): Query<ReportePedido>,
) -> Result<Json<ReporteRespuesta>, ErrorApi> {
    let tipo = match pedido.periodo.as_deref() {
        None | Some("semana") => TipoPeriodo::Semana,
        Some("mes") => TipoPeriodo::Mes,
        Some(_) => return Err(ErrorAcceso::DatoNoValido("periodo").into()),
    };
    let fecha = pedido
        .fecha
        .map(|f| Fecha::desde_iso(&f).ok_or(ErrorAcceso::DatoNoValido("fecha")))
        .transpose()?;
    Ok(Json(casos.ingresos(&token, id, tipo, fecha).await?.into()))
}

/// Se une a la aplicación aparte, como la de la caja.
pub fn reportes(casos: Arc<Reportes>) -> Router {
    Router::new()
        .route("/v1/barberias/{id}/reportes", get(reporte))
        .with_state(casos)
}
