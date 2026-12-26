//! Entidades y reglas de negocio. Sin dependencias externas.

mod admin;
mod estado;
mod fecha;
mod rol;
mod slug;

pub use admin::{DIAS_DE_PRUEBA, MedioPago, siguiente_paga_hasta};
pub use estado::{DIAS_DE_GRACIA, EstadoBarberia};
pub use fecha::Fecha;
pub use rol::Rol;
pub use slug::{Slug, SlugInvalido};
