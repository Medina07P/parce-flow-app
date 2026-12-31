use utoipa::OpenApi;

use crate::{
    admin, agenda, avisos, calificaciones, catalogo, clientes, cuentas, enlace, identidad, pagina,
    permisos, portafolio, publico,
};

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
        catalogo::servicios,
        catalogo::crear_servicio,
        catalogo::cambiar_servicio,
        catalogo::barberos,
        catalogo::crear_barbero,
        catalogo::cambiar_barbero,
        catalogo::dar_acceso,
        catalogo::quitar_acceso,
        catalogo::cambiar_perfil,
        catalogo::poner_foto,
        catalogo::quitar_foto,
        catalogo::foto,
        catalogo::ajustes,
        catalogo::cambiar_ajustes,
        catalogo::cambiar_horario,
        permisos::listar,
        permisos::crear,
        permisos::responder,
        agenda::dia,
        agenda::solicitudes,
        agenda::afectadas,
        agenda::cambiar_estado,
        agenda::crear,
        agenda::mover,
        agenda::permisos,
        agenda::guardar_permisos,
        agenda::senal,
        clientes::lista,
        clientes::ficha,
        clientes::guardar_nota,
        clientes::nota_de_cita,
        clientes::guardar_nota_de_cita,
        clientes::anonimizar,
        portafolio::album,
        portafolio::publicar,
        portafolio::quitar,
        calificaciones::listar,
        calificaciones::ocultar,
        pagina::ver,
        pagina::guardar,
        pagina::poner_logo,
        pagina::poner_portada,
        pagina::quitar_logo,
        pagina::quitar_portada,
        publico::portada,
        publico::trabajos,
        publico::opiniones,
        publico::disponibilidad,
        publico::crear_cita,
        enlace::ver,
        enlace::asistencia,
        enlace::cancelacion,
        enlace::calificacion,
        avisos::activar,
        avisos::quitar,
        avisos::activar_del_equipo,
        avisos::quitar_del_equipo,
        cuentas::ver,
        cuentas::guardar,
        cuentas::eliminar,
        cuentas::guardar_cita,
        cuentas::citas,
        cuentas::quitar_cita,
        cuentas::barberias,
        cuentas::marcar,
        cuentas::desmarcar,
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
