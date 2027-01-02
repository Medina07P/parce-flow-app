//! Fichas de clientes (spec 08a).

use std::sync::Arc;

use application::{ClienteFila, Clientes, FichaCliente, Nota, OrdenCliente, OrdenNota};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::header,
    response::IntoResponse,
    routing::get,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::admin::{Clave, Cuerpo};
use crate::errores::ErrorApi;
use crate::identidad::Token;

#[derive(Deserialize)]
pub struct Busqueda {
    #[serde(default)]
    buscar: String,
    #[serde(default)]
    pagina: u32,
}

#[derive(Serialize, ToSchema)]
pub struct ClienteFilaRespuesta {
    id: Uuid,
    nombre: String,
    apellido: String,
    celular: String,
    ultima_visita: Option<String>,
}

impl From<ClienteFila> for ClienteFilaRespuesta {
    fn from(c: ClienteFila) -> Self {
        Self {
            id: c.id,
            nombre: c.nombre,
            apellido: c.apellido,
            celular: c.celular,
            ultima_visita: c.ultima_visita.map(|f| f.to_string()),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct ListaClientesRespuesta {
    clientes: Vec<ClienteFilaRespuesta>,
    hay_mas: bool,
    total: i64,
}

#[derive(Serialize, ToSchema)]
pub struct NotaRespuesta {
    /// Una cita sin celular no tiene ficha ni nota.
    con_ficha: bool,
    texto: String,
    /// El barbero que la cambió; sin él, fue el dueño.
    autor: Option<String>,
    cambiada: Option<String>,
}

impl From<Option<Nota>> for NotaRespuesta {
    fn from(nota: Option<Nota>) -> Self {
        let con_ficha = nota.is_some();
        let nota = nota.unwrap_or_default();
        Self {
            con_ficha,
            texto: nota.texto,
            autor: nota.autor,
            cambiada: nota.cambiada.map(|f| f.to_string()),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct ResumenClienteRespuesta {
    barbero: Option<String>,
    servicio: Option<String>,
    ultima_visita: Option<String>,
    inasistencias: u32,
}

#[derive(Serialize, ToSchema)]
pub struct CitaClienteRespuesta {
    id: Uuid,
    barbero_id: Uuid,
    fecha: String,
    hora: String,
    servicio: String,
    barbero: String,
    precio: i64,
    estado: crate::agenda::EstadoCitaCodigo,
    por_venir: bool,
}

#[derive(Serialize, ToSchema)]
pub struct FichaRespuesta {
    id: Uuid,
    nombre: String,
    apellido: String,
    celular: String,
    nota: NotaRespuesta,
    resumen: ResumenClienteRespuesta,
    citas: Vec<CitaClienteRespuesta>,
}

impl From<FichaCliente> for FichaRespuesta {
    fn from(f: FichaCliente) -> Self {
        Self {
            id: f.cliente.id,
            nombre: f.cliente.nombre,
            apellido: f.cliente.apellido,
            celular: f.cliente.celular,
            nota: Some(f.nota).into(),
            resumen: ResumenClienteRespuesta {
                barbero: f.resumen.barbero,
                servicio: f.resumen.servicio,
                ultima_visita: f.resumen.ultima_visita.map(|d| d.to_string()),
                inasistencias: f.resumen.inasistencias,
            },
            citas: f
                .citas
                .into_iter()
                .map(|c| CitaClienteRespuesta {
                    id: c.id,
                    barbero_id: c.barbero_id,
                    fecha: c.fecha.to_string(),
                    hora: format!("{:02}:{:02}", c.minuto / 60, c.minuto % 60),
                    servicio: c.servicio,
                    barbero: c.barbero,
                    precio: c.precio,
                    estado: c.estado.into(),
                    por_venir: c.por_venir,
                })
                .collect(),
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub struct NotaPeticion {
    /// La que se estaba viendo.
    vista: String,
    nota: String,
}

#[derive(Serialize, ToSchema)]
pub struct AnonimizadoRespuesta {
    anonimizado: bool,
}

fn orden(clave: Clave, p: NotaPeticion) -> OrdenNota {
    OrdenNota {
        clave: clave.0,
        vista: p.vista,
        nueva: p.nota,
    }
}

#[utoipa::path(get, path = "/v1/barberias/{id}/clientes",
    params(("id" = Uuid, Path), ("buscar" = Option<String>, Query), ("pagina" = Option<u32>, Query)),
    responses((status = 200, body = ListaClientesRespuesta)))]
pub async fn lista(
    State(casos): State<Arc<Clientes>>,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Query(q): Query<Busqueda>,
) -> Result<Json<ListaClientesRespuesta>, ErrorApi> {
    let pagina = casos.lista(&token, id, &q.buscar, q.pagina).await?;
    Ok(Json(ListaClientesRespuesta {
        clientes: pagina.clientes.into_iter().map(Into::into).collect(),
        hay_mas: pagina.hay_mas,
        total: pagina.total,
    }))
}

#[utoipa::path(get, path = "/v1/barberias/{id}/clientes/exportar",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = String, content_type = "text/csv")))]
pub async fn exportar(
    State(casos): State<Arc<Clientes>>,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, ErrorApi> {
    let archivo = casos.exportar(&token, id).await?;
    Ok(([(header::CONTENT_TYPE, "text/csv; charset=utf-8")], archivo))
}

#[utoipa::path(get, path = "/v1/barberias/{id}/clientes/{cliente}",
    params(("id" = Uuid, Path), ("cliente" = Uuid, Path)),
    responses((status = 200, body = FichaRespuesta)))]
pub async fn ficha(
    State(casos): State<Arc<Clientes>>,
    Token(token): Token,
    Path((id, cliente)): Path<(Uuid, Uuid)>,
) -> Result<Json<FichaRespuesta>, ErrorApi> {
    Ok(Json(casos.ficha(&token, id, cliente).await?.into()))
}

#[utoipa::path(put, path = "/v1/barberias/{id}/clientes/{cliente}/nota",
    params(("id" = Uuid, Path), ("cliente" = Uuid, Path)),
    request_body = NotaPeticion, responses((status = 200, body = NotaRespuesta)))]
pub async fn guardar_nota(
    State(casos): State<Arc<Clientes>>,
    Token(token): Token,
    clave: Clave,
    Path((id, cliente)): Path<(Uuid, Uuid)>,
    Cuerpo(p): Cuerpo<NotaPeticion>,
) -> Result<Json<NotaRespuesta>, ErrorApi> {
    let nota = casos
        .guardar_nota(&token, id, cliente, orden(clave, p))
        .await?;
    Ok(Json(Some(nota).into()))
}

#[utoipa::path(get, path = "/v1/barberias/{id}/citas/{cita}/nota",
    params(("id" = Uuid, Path), ("cita" = Uuid, Path)),
    responses((status = 200, body = NotaRespuesta)))]
pub async fn nota_de_cita(
    State(casos): State<Arc<Clientes>>,
    Token(token): Token,
    Path((id, cita)): Path<(Uuid, Uuid)>,
) -> Result<Json<NotaRespuesta>, ErrorApi> {
    Ok(Json(casos.nota_de_cita(&token, id, cita).await?.into()))
}

#[utoipa::path(put, path = "/v1/barberias/{id}/citas/{cita}/nota",
    params(("id" = Uuid, Path), ("cita" = Uuid, Path)),
    request_body = NotaPeticion, responses((status = 200, body = NotaRespuesta)))]
pub async fn guardar_nota_de_cita(
    State(casos): State<Arc<Clientes>>,
    Token(token): Token,
    clave: Clave,
    Path((id, cita)): Path<(Uuid, Uuid)>,
    Cuerpo(p): Cuerpo<NotaPeticion>,
) -> Result<Json<NotaRespuesta>, ErrorApi> {
    let nota = casos
        .guardar_nota_de_cita(&token, id, cita, orden(clave, p))
        .await?;
    Ok(Json(Some(nota).into()))
}

#[derive(Deserialize, ToSchema)]
pub struct ClientePeticion {
    nombre: String,
    apellido: String,
    celular: String,
}

#[derive(Serialize, ToSchema)]
pub struct EditadoRespuesta {
    editado: bool,
}

#[utoipa::path(put, path = "/v1/barberias/{id}/clientes/{cliente}",
    params(("id" = Uuid, Path), ("cliente" = Uuid, Path)),
    request_body = ClientePeticion, responses((status = 200, body = EditadoRespuesta)))]
pub async fn editar(
    State(casos): State<Arc<Clientes>>,
    Token(token): Token,
    clave: Clave,
    Path((id, cliente)): Path<(Uuid, Uuid)>,
    Cuerpo(p): Cuerpo<ClientePeticion>,
) -> Result<Json<EditadoRespuesta>, ErrorApi> {
    let orden = OrdenCliente {
        clave: clave.0,
        nombre: p.nombre,
        apellido: p.apellido,
        celular: p.celular,
    };
    casos.editar(&token, id, cliente, orden).await?;
    Ok(Json(EditadoRespuesta { editado: true }))
}

#[utoipa::path(delete, path = "/v1/barberias/{id}/clientes/{cliente}",
    params(("id" = Uuid, Path), ("cliente" = Uuid, Path)),
    responses((status = 200, body = AnonimizadoRespuesta)))]
pub async fn anonimizar(
    State(casos): State<Arc<Clientes>>,
    Token(token): Token,
    clave: Clave,
    Path((id, cliente)): Path<(Uuid, Uuid)>,
) -> Result<Json<AnonimizadoRespuesta>, ErrorApi> {
    casos.anonimizar(&token, id, cliente, clave.0).await?;
    Ok(Json(AnonimizadoRespuesta { anonimizado: true }))
}

/// Se une a la aplicación aparte, como las rutas públicas.
pub fn clientes(casos: Arc<Clientes>) -> Router {
    Router::new()
        .route("/v1/barberias/{id}/clientes", get(lista))
        .route("/v1/barberias/{id}/clientes/exportar", get(exportar))
        .route(
            "/v1/barberias/{id}/clientes/{cliente}",
            get(ficha).put(editar).delete(anonimizar),
        )
        .route(
            "/v1/barberias/{id}/clientes/{cliente}/nota",
            axum::routing::put(guardar_nota),
        )
        .route(
            "/v1/barberias/{id}/citas/{cita}/nota",
            get(nota_de_cita).put(guardar_nota_de_cita),
        )
        .with_state(casos)
}
