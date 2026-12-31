//! Estados de la cita y quién puede cambiarlos (spec 07d, §3 y §4).

use crate::{Fecha, Rol};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoCita {
    Reservada,
    Confirmada,
    Completada,
    NoAsistio,
    Cancelada,
}

/// Lo que el dueño le activa a un barbero sobre sus propias citas. Empieza apagado.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PermisosBarbero {
    pub confirmar: bool,
    pub ver_celular: bool,
    pub agendar: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuienCancela {
    Dueno,
    Barbero,
    /// Desde el enlace de la cita.
    Cliente,
}

impl QuienCancela {
    pub fn codigo(self) -> &'static str {
        match self {
            Self::Dueno => "dueno",
            Self::Barbero => "barbero",
            Self::Cliente => "cliente",
        }
    }

    pub fn desde_codigo(codigo: &str) -> Option<Self> {
        [Self::Dueno, Self::Barbero, Self::Cliente]
            .into_iter()
            .find(|q| q.codigo() == codigo)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cambio {
    Permitido,
    SinPermiso,
    NoValido,
}

/// Fecha y minuto de la cita y de ahora, en la zona de la barbería.
#[derive(Debug, Clone, Copy)]
pub struct Momento {
    pub cita: (Fecha, u16),
    pub ahora: (Fecha, u16),
}

impl EstadoCita {
    pub fn codigo(self) -> &'static str {
        match self {
            Self::Reservada => "reservada",
            Self::Confirmada => "confirmada",
            Self::Completada => "completada",
            Self::NoAsistio => "no_asistio",
            Self::Cancelada => "cancelada",
        }
    }

    pub fn desde_codigo(codigo: &str) -> Option<Self> {
        [
            Self::Reservada,
            Self::Confirmada,
            Self::Completada,
            Self::NoAsistio,
            Self::Cancelada,
        ]
        .into_iter()
        .find(|e| e.codigo() == codigo)
    }
}

/// Que la cita sea del barbero lo comprueba quien llama.
pub fn cambiar_cita(
    desde: EstadoCita,
    hacia: EstadoCita,
    momento: &Momento,
    rol: Rol,
    permisos: PermisosBarbero,
) -> Cambio {
    use EstadoCita::{Cancelada, Completada, Confirmada, NoAsistio, Reservada};
    let empezo = momento.ahora >= momento.cita;
    let mismo_dia = momento.ahora.0 == momento.cita.0;
    // Marcar la asistencia es de quien atiende; lo demás pide permiso.
    let pide_permiso = match (desde, hacia) {
        (Reservada | Cancelada, Confirmada) | (Reservada | Confirmada, Cancelada) => true,
        (Reservada | Confirmada, Completada | NoAsistio) if empezo => false,
        (Completada | NoAsistio, Confirmada) if mismo_dia => false,
        _ => return Cambio::NoValido,
    };
    if pide_permiso && rol == Rol::Barbero && !permisos.confirmar {
        Cambio::SinPermiso
    } else {
        Cambio::Permitido
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use EstadoCita::*;

    const TODOS: [EstadoCita; 5] = [Reservada, Confirmada, Completada, NoAsistio, Cancelada];

    fn dia(fecha: &str) -> Fecha {
        Fecha::desde_iso(fecha).unwrap()
    }

    /// La cita es el 28 a las 10:00.
    fn momento(fecha: &str, minuto: u16) -> Momento {
        Momento {
            cita: (dia("2026-12-28"), 600),
            ahora: (dia(fecha), minuto),
        }
    }

    const SIN: PermisosBarbero = PermisosBarbero {
        confirmar: false,
        ver_celular: false,
        agendar: false,
    };
    const CON: PermisosBarbero = PermisosBarbero {
        confirmar: true,
        ver_celular: false,
        agendar: false,
    };

    /// La tabla del spec, escrita aparte de la implementación.
    fn esperado(
        desde: EstadoCita,
        hacia: EstadoCita,
        m: &Momento,
        rol: Rol,
        p: PermisosBarbero,
    ) -> Cambio {
        let empezo = m.ahora >= m.cita;
        let mismo_dia = m.ahora.0 == m.cita.0;
        let (valido, pide_permiso) = match (desde, hacia) {
            (Reservada, Confirmada) => (true, true),
            (Reservada | Confirmada, Cancelada) => (true, true),
            (Reservada | Confirmada, Completada | NoAsistio) => (empezo, false),
            (Cancelada, Confirmada) => (true, true),
            (Completada | NoAsistio, Confirmada) => (mismo_dia, false),
            _ => (false, false),
        };
        if !valido {
            Cambio::NoValido
        } else if pide_permiso && rol == Rol::Barbero && !p.confirmar {
            Cambio::SinPermiso
        } else {
            Cambio::Permitido
        }
    }

    #[test]
    fn cada_cambio_sigue_la_tabla() {
        let momentos = [
            momento("2026-12-27", 700),
            momento("2026-12-28", 599),
            momento("2026-12-28", 600),
            momento("2026-12-29", 0),
        ];
        let actores = [(Rol::Dueno, SIN), (Rol::Barbero, SIN), (Rol::Barbero, CON)];
        for desde in TODOS {
            for hacia in TODOS {
                for m in &momentos {
                    for (rol, p) in actores {
                        assert_eq!(
                            cambiar_cita(desde, hacia, m, rol, p),
                            esperado(desde, hacia, m, rol, p),
                            "{desde:?} → {hacia:?}, {rol:?}, {p:?}, {m:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn el_codigo_va_y_vuelve() {
        for estado in TODOS {
            assert_eq!(EstadoCita::desde_codigo(estado.codigo()), Some(estado));
        }
        assert_eq!(EstadoCita::desde_codigo("otra"), None);
    }

    #[test]
    fn quien_cancela_va_y_vuelve() {
        for quien in [
            QuienCancela::Dueno,
            QuienCancela::Barbero,
            QuienCancela::Cliente,
        ] {
            assert_eq!(QuienCancela::desde_codigo(quien.codigo()), Some(quien));
        }
        assert_eq!(QuienCancela::desde_codigo("otro"), None);
    }
}
