//! Rutas de la cuenta del cliente (spec 16). Con sesión; confirmar, cancelar y calificar se
//! hacen con el código de cada cita, en las rutas del enlace.

use std::sync::Arc;
use std::time::{Duration, Instant};

use application::{
    CitaGuardada, CuentaCliente, Cuentas, DatosCuenta, ErrorAcceso, MiBarberia, TipoFoto,
};
use axum::{
    Json, Router,
    body::Bytes,
    extract::{
        DefaultBodyLimit, Path, Query, State,
        rejection::{BytesRejection, QueryRejection},
    },
    http::{Extensions, HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{delete, get, put},
};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::admin::Cuerpo;
use crate::corte::{CorteRespuesta, privada};
use crate::enlace::{self, EnlaceRespuesta};
use crate::errores::ErrorApi;
use crate::fidelidad::{AvanceDato, CortesiaDato, CumpleDato};
use crate::identidad::Token;
use crate::limite::Limitador;
use crate::publico::ip_de;

const MINUTO: Duration = Duration::from_secs(60);

pub struct Rutas {
    casos: Arc<Cuentas>,
    cabecera_ip: Option<String>,
    consultas: Limitador,
    cambios: Limitador,
    /// «Mi corte»: subir y guardar, y pedir sus imágenes.
    subidas: Limitador,
    imagenes: Limitador,
}

type Estado = State<Arc<Rutas>>;

impl Rutas {
    fn contar(
        &self,
        limite: &Limitador,
        cabeceras: &HeaderMap,
        extensiones: &Extensions,
    ) -> Result<(), ErrorApi> {
        let ip = ip_de(self.cabecera_ip.as_deref(), cabeceras, extensiones);
        if limite.permitir(&ip, Instant::now()) {
            Ok(())
        } else {
            Err(ErrorAcceso::DemasiadasPeticiones.into())
        }
    }
}

pub fn cuentas(casos: Arc<Cuentas>, cabecera_ip: Option<String>) -> Router {
    Router::new()
        .route("/v1/mi/cuenta", get(ver).put(guardar).delete(eliminar))
        .route("/v1/mi/citas", get(citas).post(guardar_cita))
        .route("/v1/mi/citas/{cita}", delete(quitar_cita))
        .route("/v1/mi/corte", get(corte).put(cambiar_corte))
        // Al subir es el tipo y en lo demás el id: axum no admite dos nombres en ese sitio.
        .route(
            "/v1/mi/fotos/{ref}",
            get(foto)
                .post(subir_foto)
                .delete(quitar_foto)
                .layer(DefaultBodyLimit::max(crate::MAX_CUERPO_FOTO)),
        )
        .route("/v1/mi/barberias", get(barberias))
        .route("/v1/mi/cumple", get(cumple).put(cambiar_cumple))
        .route(
            "/v1/mi/barberias/{id}/favorita",
            put(marcar).delete(desmarcar),
        )
        .with_state(Arc::new(Rutas {
            casos,
            cabecera_ip,
            consultas: Limitador::new(60, MINUTO),
            cambios: Limitador::new(10, 10 * MINUTO),
            subidas: Limitador::new(20, 10 * MINUTO),
            imagenes: Limitador::new(120, MINUTO),
        }))
}

#[derive(Serialize, ToSchema)]
pub struct CuentaRespuesta {
    nombre: String,
    celular: Option<String>,
}

impl From<CuentaCliente> for CuentaRespuesta {
    fn from(c: CuentaCliente) -> Self {
        Self {
            nombre: c.nombre,
            celular: c.celular,
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub struct CuentaPeticion {
    nombre: String,
    /// Vacío lo quita.
    #[serde(default)]
    celular: String,
    /// La política de datos; se exige al crearla.
    #[serde(default)]
    acepta: bool,
}

#[derive(Serialize, ToSchema)]
pub struct MiCita {
    cita: Uuid,
    /// El de su enlace.
    codigo: String,
    #[serde(flatten)]
    datos: EnlaceRespuesta,
}

impl From<CitaGuardada> for MiCita {
    fn from(c: CitaGuardada) -> Self {
        Self {
            cita: c.cita,
            codigo: c.codigo,
            datos: c.vista.into(),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct MisCitasRespuesta {
    /// Todas, de la más cercana a la más lejana.
    proximas: Vec<MiCita>,
    /// De la más reciente a la más antigua.
    historial: Vec<MiCita>,
    hay_mas: bool,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Pagina {
    #[serde(default)]
    pagina: u32,
}

#[utoipa::path(get, path = "/v1/mi/cuenta", responses((status = 200, body = CuentaRespuesta)))]
pub async fn ver(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
) -> Result<Json<CuentaRespuesta>, ErrorApi> {
    r.contar(&r.consultas, &cabeceras, &extensiones)?;
    Ok(Json(r.casos.ver(&token).await?.into()))
}

#[utoipa::path(put, path = "/v1/mi/cuenta", request_body = CuentaPeticion,
    responses((status = 200, body = CuentaRespuesta)))]
pub async fn guardar(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
    Cuerpo(c): Cuerpo<CuentaPeticion>,
) -> Result<Json<CuentaRespuesta>, ErrorApi> {
    r.contar(&r.cambios, &cabeceras, &extensiones)?;
    let datos = DatosCuenta {
        nombre: c.nombre,
        celular: c.celular,
        acepta: c.acepta,
    };
    Ok(Json(r.casos.guardar(&token, datos).await?.into()))
}

#[utoipa::path(delete, path = "/v1/mi/cuenta", responses((status = 204)))]
pub async fn eliminar(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
) -> Result<StatusCode, ErrorApi> {
    r.contar(&r.cambios, &cabeceras, &extensiones)?;
    r.casos.eliminar(&token).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/v1/mi/citas", params(("X-Codigo-Cita" = String, Header)),
    responses((status = 204)))]
pub async fn guardar_cita(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
) -> Result<StatusCode, ErrorApi> {
    r.contar(&r.cambios, &cabeceras, &extensiones)?;
    r.casos
        .guardar_cita(&token, enlace::codigo(&cabeceras)?)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(get, path = "/v1/mi/citas", params(Pagina),
    responses((status = 200, body = MisCitasRespuesta)))]
pub async fn citas(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
    consulta: Result<Query<Pagina>, QueryRejection>,
) -> Result<Json<MisCitasRespuesta>, ErrorApi> {
    r.contar(&r.consultas, &cabeceras, &extensiones)?;
    let Query(c) = consulta.map_err(|_| ErrorAcceso::DatoNoValido("pagina"))?;
    let mias = r.casos.citas(&token, c.pagina).await?;
    Ok(Json(MisCitasRespuesta {
        proximas: mias.proximas.into_iter().map(Into::into).collect(),
        historial: mias.historial.into_iter().map(Into::into).collect(),
        hay_mas: mias.hay_mas,
    }))
}

#[utoipa::path(delete, path = "/v1/mi/citas/{cita}", params(("cita" = Uuid, Path)),
    responses((status = 204)))]
pub async fn quitar_cita(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
    Path(cita): Path<Uuid>,
) -> Result<StatusCode, ErrorApi> {
    r.contar(&r.cambios, &cabeceras, &extensiones)?;
    r.casos.quitar_cita(&token, cita).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Serialize, ToSchema)]
pub struct MiBarberiaRespuesta {
    id: Uuid,
    nombre: String,
    slug: String,
    visitas: u32,
    promedio: Option<f64>,
    /// `AAAA-MM-DD`.
    ultima_visita: Option<String>,
    favorita: bool,
    /// Los de la última visita, para volver a marcarlos.
    servicios: Vec<Uuid>,
    fidelidad: Option<AvanceDato>,
    /// El de su cita guardada más reciente.
    codigo: String,
}

impl From<MiBarberia> for MiBarberiaRespuesta {
    fn from(b: MiBarberia) -> Self {
        Self {
            codigo: b.codigo,
            id: b.id,
            nombre: b.nombre,
            slug: b.slug,
            visitas: b.visitas,
            promedio: b.promedio,
            ultima_visita: b.ultima_visita.map(|f| f.to_string()),
            favorita: b.favorita,
            servicios: b.servicios,
            fidelidad: b.fidelidad.map(Into::into),
        }
    }
}

#[utoipa::path(get, path = "/v1/mi/barberias",
    responses((status = 200, body = [MiBarberiaRespuesta])))]
pub async fn barberias(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
) -> Result<Json<Vec<MiBarberiaRespuesta>>, ErrorApi> {
    r.contar(&r.consultas, &cabeceras, &extensiones)?;
    let lista = r.casos.barberias(&token).await?;
    Ok(Json(lista.into_iter().map(Into::into).collect()))
}

#[utoipa::path(put, path = "/v1/mi/barberias/{id}/favorita", params(("id" = Uuid, Path)),
    responses((status = 204)))]
pub async fn marcar(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ErrorApi> {
    r.contar(&r.cambios, &cabeceras, &extensiones)?;
    r.casos.marcar_favorita(&token, id, true).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path = "/v1/mi/barberias/{id}/favorita", params(("id" = Uuid, Path)),
    responses((status = 204)))]
pub async fn desmarcar(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ErrorApi> {
    r.contar(&r.cambios, &cabeceras, &extensiones)?;
    r.casos.marcar_favorita(&token, id, false).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, ToSchema)]
pub struct CortePeticion {
    nota: String,
    mostrar: bool,
}

#[utoipa::path(get, path = "/v1/mi/corte", responses((status = 200, body = CorteRespuesta)))]
pub async fn corte(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
) -> Result<Json<CorteRespuesta>, ErrorApi> {
    r.contar(&r.consultas, &cabeceras, &extensiones)?;
    Ok(Json(r.casos.corte(&token).await?.into()))
}

#[utoipa::path(put, path = "/v1/mi/corte", request_body = CortePeticion,
    responses((status = 200, body = CorteRespuesta)))]
pub async fn cambiar_corte(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
    Cuerpo(c): Cuerpo<CortePeticion>,
) -> Result<Json<CorteRespuesta>, ErrorApi> {
    r.contar(&r.subidas, &cabeceras, &extensiones)?;
    let corte = r.casos.cambiar_corte(&token, &c.nota, c.mostrar).await?;
    Ok(Json(corte.into()))
}

#[derive(Serialize, ToSchema)]
pub struct BarberiaCumple {
    nombre: String,
    #[serde(flatten)]
    regalo: CortesiaDato,
}

#[derive(Serialize, ToSchema)]
pub struct MiCumpleRespuesta {
    cumple: Option<CumpleDato>,
    /// Las suyas que dan cortesía de cumpleaños.
    barberias: Vec<BarberiaCumple>,
}

#[derive(Deserialize, ToSchema)]
pub struct MiCumplePeticion {
    /// `null` lo borra.
    cumple: Option<CumpleDato>,
}

#[utoipa::path(get, path = "/v1/mi/cumple",
    responses((status = 200, body = MiCumpleRespuesta)))]
pub async fn cumple(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
) -> Result<Json<MiCumpleRespuesta>, ErrorApi> {
    r.contar(&r.consultas, &cabeceras, &extensiones)?;
    let mio = r.casos.cumple(&token).await?;
    Ok(Json(MiCumpleRespuesta {
        cumple: mio.cumple.map(|(dia, mes)| CumpleDato { dia, mes }),
        barberias: mio
            .barberias
            .into_iter()
            .map(|(nombre, regalo)| BarberiaCumple {
                nombre,
                regalo: regalo.into(),
            })
            .collect(),
    }))
}

#[utoipa::path(put, path = "/v1/mi/cumple", request_body = MiCumplePeticion,
    responses((status = 204)))]
pub async fn cambiar_cumple(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
    Cuerpo(c): Cuerpo<MiCumplePeticion>,
) -> Result<StatusCode, ErrorApi> {
    r.contar(&r.cambios, &cabeceras, &extensiones)?;
    let cumple = c.cumple.map(|c| (c.dia, c.mes));
    r.casos.cambiar_cumple(&token, cumple).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn id_de(texto: &str) -> Result<Uuid, ErrorApi> {
    texto.parse().map_err(|_| ErrorAcceso::NoEncontrada.into())
}

#[utoipa::path(post, path = "/v1/mi/fotos/{ref}",
    params(("ref" = String, Path, description = "`perfil` o `corte`")),
    responses((status = 201, body = CorteRespuesta)))]
pub async fn subir_foto(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
    Path(tipo): Path<String>,
    archivo: Result<Bytes, BytesRejection>,
) -> Result<(StatusCode, Json<CorteRespuesta>), ErrorApi> {
    r.contar(&r.subidas, &cabeceras, &extensiones)?;
    let tipo = match tipo.as_str() {
        "perfil" => TipoFoto::Perfil,
        "corte" => TipoFoto::Corte,
        _ => return Err(ErrorAcceso::DatoNoValido("tipo").into()),
    };
    // Pasada del límite llega vacía y se rechaza como las demás.
    let bytes = archivo.unwrap_or_default();
    let corte = r.casos.subir_foto(&token, tipo, &bytes).await?;
    Ok((StatusCode::CREATED, Json(corte.into())))
}

#[utoipa::path(get, path = "/v1/mi/fotos/{ref}", params(("ref" = String, Path)),
    responses((status = 200, description = "La imagen")))]
pub async fn foto(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ErrorApi> {
    r.contar(&r.imagenes, &cabeceras, &extensiones)?;
    Ok(privada(r.casos.foto(&token, id_de(&id)?).await?))
}

#[utoipa::path(delete, path = "/v1/mi/fotos/{ref}", params(("ref" = String, Path)),
    responses((status = 200, body = CorteRespuesta)))]
pub async fn quitar_foto(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
    Path(id): Path<String>,
) -> Result<Json<CorteRespuesta>, ErrorApi> {
    r.contar(&r.subidas, &cabeceras, &extensiones)?;
    let corte = r.casos.quitar_foto(&token, id_de(&id)?).await?;
    Ok(Json(corte.into()))
}
