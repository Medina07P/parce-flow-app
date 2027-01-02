//! Entidades y reglas de negocio. Sin dependencias externas.

mod admin;
mod agendar;
mod aviso;
mod caja;
mod calificacion;
mod catalogo;
mod cita;
mod cliente;
mod contacto;
mod corte;
mod disponibilidad;
mod enlace;
mod estado;
mod exportar;
mod fecha;
mod fidelidad;
mod horario;
mod imagen;
mod pagina;
mod perfil;
mod permiso;
mod portafolio;
mod reportes;
mod reserva;
mod rol;
mod servicios;
mod slug;
mod tachar;
mod volver;
mod web;

pub use admin::{DIAS_DE_PRUEBA, Hechos, MedioPago, Paso, fin_de_prueba, siguiente_paga_hasta};
pub use agendar::{
    DIAS_AGENDA, afectada, en_horario, fecha_agendable, fecha_atrasada_agendable, hora_agendable,
    minutos_ocupados,
};
pub use aviso::{
    MAX_DIAS_TAREA, Programado, cuando_en_palabras, programar_recordatorio, token_valido,
};
pub use caja::{
    BaseComision, Medio, Totales, efectivo_esperado, porcentajes_validos, totales, valor_de_caja,
};
pub use calificacion::{
    Calificable, MAX_COMENTARIO, PLAZO_CALIFICAR_DIAS, POR_PAGINA_PANEL, POR_PAGINA_PUBLICA,
    calificable, estrellas_validas, leer_comentario,
};
pub use catalogo::{
    WhatsappInvalido, celular_colombiano, color_valido, descripcion_valida, duracion_valida,
    intervalo_valido, leer_whatsapp, nombre_valido, plazo_valido, precio_valido,
};
pub use cita::{Cambio, EstadoCita, Momento, PermisosBarbero, QuienCancela, cambiar_cita};
pub use cliente::{MAX_NOTA, ResumenCliente, Visita, leer_nota, resumir};
pub use contacto::siguiente_hora_de_contacto;
pub use corte::{MAX_FOTOS_CORTE, leer_nota_corte};
pub use disponibilidad::{Consulta, franjas_libres, turnos};
pub use enlace::*;
pub use estado::{DIAS_DE_GRACIA, EstadoBarberia};
pub use exportar::{FilaExportada, lista_csv};
pub use fecha::Fecha;
pub use fidelidad::{
    Cortesia, MAX_CORTESIA, Programa, cumple_valido, leer_cortesia, programa_invalido,
};
pub use horario::{Jornada, leer_hora, semana_valida, texto_hora};
pub use imagen::{MAX_FOTO, TipoImagen};
pub use pagina::{
    MAX_DESCRIPCION_LOCAL, MAX_DIRECCION, MAX_MAPA, PALETAS, leer_fondo, leer_mapa,
    leer_texto_local, paleta_valida,
};
pub use perfil::{
    MAX_ESPECIALIDAD, MAX_ESPECIALIDADES, Red, leer_enlace_de_red, leer_especialidades,
};
pub use permiso::{AccionPermiso, EstadoPermiso, Periodo, nota_valida, tras};
pub use portafolio::{
    MAX_PORTADA, MAX_PUBLICACIONES, RedVideo, enlace_de_tiktok, enlace_directo, es_corto,
    id_de_drive, leer_texto, leer_video, portada_permitida, reproductor,
};
pub use reportes::{Comparacion, Rango, TipoPeriodo, comparacion, variacion};
pub use reserva::{
    DIAS_ADELANTE, Libre, MAX_CITAS_FUTURAS, MAX_DIAS_EN_ESPERA, anticipacion_valida, candidatos,
    fecha_reservable, leer_celular, union_de_horas,
};
pub use rol::Rol;
pub use servicios::{MAX_SERVICIOS, servicios_elegidos_validos, total_de_servicios};
pub use slug::{Slug, SlugInvalido};
pub use tachar::tachar;
pub use volver::{
    Bloqueo, Historial, Invitacion, Paso as PasoDeVolver, bloqueo, intervalo_de_volver, invitacion,
    semanas_validas, siguiente_paso,
};
pub use web::{
    Anuncio, MAX_ENLACE_WEB, direccion_publica, es_archivo_de_video, leer_anuncio, leer_web,
};
