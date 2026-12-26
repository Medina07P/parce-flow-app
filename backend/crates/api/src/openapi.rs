use utoipa::OpenApi;

use crate::{admin, identidad};

#[derive(OpenApi)]
#[openapi(
    info(title = "parce-flow"),
    paths(
        identidad::yo,
        identidad::panel,
        admin::listar,
        admin::crear,
        admin::ver,
        admin::cambiar,
        admin::agregar_dueno,
        admin::quitar_dueno,
        admin::registrar_pago,
    )
)]
struct Contrato;

/// El contrato versionado en `backend/openapi.json`; la web genera sus tipos de él.
pub fn contrato() -> String {
    Contrato::openapi()
        .to_pretty_json()
        .expect("el contrato siempre se puede escribir en JSON")
        + "\n"
}
