//! Entidades y reglas de negocio. Sin dependencias externas.

mod admin;
mod catalogo;
mod estado;
mod fecha;
mod imagen;
mod rol;
mod slug;

pub use admin::{DIAS_DE_PRUEBA, MedioPago, siguiente_paga_hasta};
pub use catalogo::{
    WhatsappInvalido, color_valido, descripcion_valida, duracion_valida, intervalo_valido,
    leer_whatsapp, nombre_valido, plazo_valido, precio_valido,
};
pub use estado::{DIAS_DE_GRACIA, EstadoBarberia};
pub use fecha::Fecha;
pub use imagen::{MAX_FOTO, TipoImagen};
pub use rol::Rol;
pub use slug::{Slug, SlugInvalido};
