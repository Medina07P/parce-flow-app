//! Casos de uso y puertos.

mod admin;
mod catalogo;
mod identidad;
mod puertos;
mod puertos_catalogo;

pub use admin::{Administracion, Detalle, Resumen, SolicitudBarberia, SolicitudPago};
pub use catalogo::Catalogo;
pub use identidad::{ErrorAcceso, Identidades, Miembro, Panel, Yo};
pub use puertos::{
    Alta, BarberiaDeUsuario, Cambios, DatosBarberia, Dueno, ErrorRepositorio, Expediente,
    IdentidadExterna, Membresia, NuevaBarberia, Pago, PagoNuevo, Reloj, RepositorioAdmin,
    RepositorioIdentidad, Retiro, TokenInvalido, Usuario, VerificadorIdentidad,
};
pub use puertos_catalogo::{
    Acceso, Ajustes, AlmacenDeImagenes, Barbero, DatosBarbero, DatosServicio, Guardado, Ligado,
    RepositorioCatalogo, Servicio,
};
