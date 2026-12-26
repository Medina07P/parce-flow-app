//! Casos de uso y puertos.

mod admin;
mod identidad;
mod puertos;

pub use admin::{Administracion, Detalle, Resumen, SolicitudBarberia, SolicitudPago};
pub use identidad::{ErrorAcceso, Identidades, Panel, Yo};
pub use puertos::{
    Alta, BarberiaDeUsuario, Cambios, DatosBarberia, Dueno, ErrorRepositorio, Expediente,
    IdentidadExterna, Membresia, NuevaBarberia, Pago, PagoNuevo, Reloj, RepositorioAdmin,
    RepositorioIdentidad, Retiro, TokenInvalido, Usuario, VerificadorIdentidad,
};
