//! Entidades y reglas de negocio. Sin dependencias externas.

mod admin;
mod catalogo;
mod disponibilidad;
mod estado;
mod fecha;
mod horario;
mod imagen;
mod permiso;
mod rol;
mod slug;

pub use admin::{DIAS_DE_PRUEBA, MedioPago, siguiente_paga_hasta};
pub use catalogo::{
    WhatsappInvalido, color_valido, descripcion_valida, duracion_valida, intervalo_valido,
    leer_whatsapp, nombre_valido, plazo_valido, precio_valido,
};
pub use disponibilidad::{Consulta, franjas_libres};
pub use estado::{DIAS_DE_GRACIA, EstadoBarberia};
pub use fecha::Fecha;
pub use horario::{Jornada, leer_hora, semana_valida, texto_hora};
pub use imagen::{MAX_FOTO, TipoImagen};
pub use permiso::{AccionPermiso, EstadoPermiso, Periodo, nota_valida, tras};
pub use rol::Rol;
pub use slug::{Slug, SlugInvalido};
