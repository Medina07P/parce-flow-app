//! Casos de uso y puertos.

mod admin;
mod agenda;
mod agendar;
mod avisos;
mod avisos_equipo;
mod caja;
mod calificaciones;
mod catalogo;
mod clientes;
mod corte;
mod cuentas;
mod enlace;
mod errores_navegador;
mod espera;
mod fidelidad;
mod fidelidad_publica;
mod identidad;
mod invitar;
mod negocio;
mod pagina;
mod permisos;
mod portafolio;
mod premios;
mod puertos;
mod puertos_agenda;
mod puertos_avisos;
mod puertos_calificaciones;
mod puertos_catalogo;
mod puertos_clientes;
mod puertos_pagina;
mod puertos_permisos;
mod puertos_portafolio;
mod puertos_registro;
mod puertos_reservas;
mod puertos_volver;
mod registro;
mod reportes;
mod reservas;
mod volver;

pub use admin::{Administracion, Detalle, Resumen, SolicitudBarberia, SolicitudPago};
pub use agenda::{Agenda, DiaAgenda, ResumenDia};
pub use agendar::{PedidoCita, PedidoMover, Turno};
pub use avisos::Avisos;
pub use avisos_equipo::AvisosEquipo;
pub use caja::{
    AjustesCaja, Caja, Cobro, CuentaBarbero, DiaCaja, FiltroMovimientos, MiCaja, Movimiento,
    NuevaSalida, NuevoPago, Pendiente, Porcentaje, RepositorioCaja, ResultadoCaja, TipoMovimiento,
    TipoSalida,
};
pub use calificaciones::Calificaciones;
pub use catalogo::Catalogo;
pub use clientes::{Clientes, PaginaClientes};
pub use corte::{CorteDeCita, RepositorioCorte};
pub use cuentas::{
    CitaGuardada, Corte, CuentaCliente, Cuentas, DatosCuenta, FotoCliente, MiBarberia, MiCumple,
    MisCitas, RepositorioCuentas, TipoFoto,
};
pub use enlace::{
    AccionEnlace, CalificacionHecha, CitaEnlace, Enlaces, FirmaDeEnlaces, RepositorioEnlace,
    VistaEnlace,
};
pub use errores_navegador::{
    AvisaErrores, ErrorAnotado, ErrorNuevo, ErroresDelNavegador, RepositorioDeAnotacion,
    RepositorioDeErrores,
};
pub use fidelidad::{
    Beneficio, Configuracion, CumpleDeCita, Cumpleanero, Fidelidad, FidelidadDeCita,
    FidelidadDeCliente, PremioDeCliente, RepositorioFidelidad, ResultadoPremio,
};
pub use fidelidad_publica::{Anuncio, Avance, FidelidadPublica};
pub use identidad::{ErrorAcceso, Identidades, Miembro, Panel, Yo};
pub use invitar::*;
pub use negocio::{
    AvisosDeNegocio, DestinoAdmin, DestinoPrueba, Novedades, ProgramadorDeFinDePrueba,
    RepositorioNegocio, RepositorioPrueba, SinNovedades,
};
pub use pagina::PaginaLocal;
pub use permisos::Permisos;
pub use portafolio::{Envio, Portafolio};
pub use premios::{DestinoDePremio, ProgramadorDePremios, RepositorioPremios};
pub use puertos::{
    Alta, BarberiaDeUsuario, Cambios, DatosBarberia, Dueno, EnEmbudo, ErrorRepositorio, Expediente,
    IdentidadExterna, Membresia, NuevaBarberia, Pago, PagoNuevo, Reloj, RepositorioAdmin,
    RepositorioIdentidad, Retiro, SenalDeCambios, SinSenal, TokenInvalido, Usuario,
    VerificadorIdentidad,
};
pub use puertos_agenda::{
    AltaPanel, CitaAgenda, ClienteSugerido, Columna, EnEspera, LineaServicio, Movida,
    NuevaCitaPanel, OrdenCambio, RepositorioAgenda, Resultado, ServicioDeCita, Visto,
};
pub use puertos_avisos::{
    AlEquipo, Aviso, AvisosDeCambios, CambioDeCita, CitaAviso, Entrega, EnviadorDeAvisos,
    ErrorAviso, NovedadDeEquipo, ProgramadorDeRecordatorios, RepositorioAvisos,
    RepositorioAvisosEquipo, SinAvisos, Suscrito, Tarea,
};
pub use puertos_calificaciones::{
    CalificacionEquipo, PaginaCalificaciones, RepositorioCalificaciones,
};
pub use puertos_catalogo::{
    Acceso, Ajustes, AlmacenDeImagenes, Barbero, DatosBarbero, DatosPerfil, DatosServicio,
    Guardado, Ligado, Redes, RepositorioCatalogo, Servicio,
};
pub use puertos_clientes::{
    Borrado, CitaCliente, CitaConFicha, ClienteFila, FichaCliente, Nota, OrdenCliente, OrdenNota,
    RegistroDeBorrados, RepositorioClientes, ResultadoEdicion, ResultadoNota,
};
pub use puertos_pagina::{DatosPagina, ImagenLocal, MiPagina, RepositorioPagina};
pub use puertos_permisos::{DatosPermiso, Permiso, RepositorioPermisos};
pub use puertos_portafolio::{
    Album, AltaPublicacion, DeLaWeb, Medio, ObtenedorDePortadas, Publicacion,
    RepositorioPortafolio, Reproductor,
};
pub use puertos_registro::{NuevoRegistro, RepositorioRegistro, ResultadoRegistro};
pub use puertos_reservas::{
    AltaDeCita, AltaDeEspera, BarberoPublico, CambioDeHorario, Cita, Local, NuevaCita, NuevaEspera,
    NuevoHorario, Ocupacion, Oferta, Opinion, Opiniones, RepositorioReservas, ServicioPublico,
    VerificadorHumano,
};
pub use puertos_volver::{
    DestinoDeVolver, EstadoVolver, Preferencia, ProgramadorDeVolver, RepositorioVolver,
};
pub use registro::{Registro, SolicitudRegistro, TERMINOS_VERSION};
pub use reportes::{Cifras, IngresoBarbero, Reporte, Reportes, RepositorioReportes};
pub use reservas::{
    AUTORIZACION_VERSION, Disponibles, HorarioVisto, Portada, Reservas, SolicitudCambio,
    SolicitudCita, SolicitudEspera,
};
pub use volver::Volver;
