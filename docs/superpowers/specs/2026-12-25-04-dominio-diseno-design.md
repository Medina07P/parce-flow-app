# Spec 04: Modelo de dominio y diseño

**Fecha:** 2026-12-25 · **Estado:** borrador para revisión. Cubre el MVP.

## 1. Lenguaje común

| Término | Significado |
|---|---|
| Barbería | Negocio cliente de parce-flow; es la unidad de aislamiento |
| Sede | Local de una barbería |
| Membresía | Rol de un usuario en una barbería |
| Franja | Hora de inicio que se puede ofrecer |
| Cita | Reserva de un servicio con un barbero en un periodo |

En el código, los términos del negocio van en español y sin tildes (`Cita`, `Barberia`).

## 2. Modelo de dominio

```mermaid
classDiagram
  class Barberia {
    +Slug slug
    +ZonaHoraria zona
    +Moneda moneda
    +bool confirmaSola
    +int intervaloMin
    +puedeRecibirReservas() bool
  }
  class Sede {
    +String nombre
  }
  class Barbero {
    +String nombre
    +bool activo
    +realiza(servicio) bool
    +jornada(dia) Jornada
  }
  class Jornada {
    +Hora inicio
    +Hora fin
    +Periodo descanso
  }
  class Servicio {
    +String nombre
    +Duracion duracion
    +Dinero precio
  }
  class Cita {
    +Periodo periodo
    +Dinero precio
    +EstadoCita estado
    +Origen origen
    +confirmar()
    +cancelar()
    +completar()
    +marcarInasistencia()
    +reprogramar(periodo)
  }
  class Cliente {
    +String nombre
    +Celular celular
    +anonimizar()
  }
  Barberia "1" --> "1..*" Sede
  Sede "1" --> "*" Barbero
  Barbero "1" --> "*" Jornada
  Barbero "*" --> "*" Servicio
  Cita "*" --> "1" Barbero
  Cita "*" --> "1" Servicio
  Cita "*" --> "1" Cliente
```

Cada caja grande (Barberia, Barbero, Servicio, Cita, Cliente) es un agregado y se guarda por separado.

**Objetos de valor:** `Dinero` (entero y moneda), `Celular` (formato E.164), `Periodo` (inicio menor que fin), `Slug` (3 a 40 caracteres, sin palabras reservadas). No se pueden construir inválidos.

**Servicios de dominio:** `CalculadorDisponibilidad` (franjas libres) y `AsignadorBarbero` (estrategia "el de menos citas ese día").

## 3. Reglas que no se pueden romper

1. Las citas no canceladas de un barbero no se cruzan.
2. La cita copia el precio y la duración del servicio al crearse; cambiar el catálogo no altera el historial.
3. Una reserva en línea solo cae en una franja ofrecida (RF-11).
4. El equipo puede agendar fuera del horario con confirmación explícita.
5. Las transiciones de estado son las del spec 02.
6. Una reserva anónima nunca modifica la ficha de un cliente existente; el nombre escrito queda en la cita.
7. Un celular tiene como máximo 3 citas futuras activas por barbería (valor propuesto).

## 4. Puertos

| Puerto | Para qué |
|---|---|
| `RepositorioCitas`, `RepositorioCatalogo`, `RepositorioClientes`, `RepositorioBarberias` | Persistencia |
| `VerificadorIdentidad` | Validar el token |
| `VerificadorHumano` | Turnstile |
| `SenalDeCambios` | Avisar al panel |
| `EnviadorDeCorreo` | Invitaciones y avisos |
| `Reloj` | Probar reglas que dependen de la hora |

## 5. Casos de uso

`ReservarEnLinea`, `ConsultarDisponibilidad`, `AgendarCita`, `ReprogramarCita`, `CambiarEstadoCita`, `ConfigurarCatalogo`, `InvitarBarbero`, `CrearBarberia`, `SuspenderBarberia`, `AnonimizarCliente`.

## 6. Contrato de la API (`/v1`)

| Método y ruta | Acceso |
|---|---|
| `GET /publico/barberias/{slug}` | Público: nombre, servicios y barberos |
| `GET /publico/barberias/{slug}/disponibilidad` | Público: solo horas |
| `POST /publico/barberias/{slug}/citas` | Público, con Turnstile |
| `GET /yo` | Usuario: sus barberías y roles |
| `GET /barberias/{id}/citas?fecha=` | Dueño; barbero solo las suyas |
| `POST`, `PATCH /barberias/{id}/citas` | Dueño |
| `/barberias/{id}/servicios` y `/barberos` | Dueño; lectura para barbero |
| `POST /barberias/{id}/invitaciones` | Dueño |
| `GET`, `PATCH`, `DELETE /barberias/{id}/clientes` | Dueño |
| `POST /admin/barberias`, `PATCH /admin/barberias/{id}` | Superadministrador |

- Errores en formato `application/problem+json` (RFC 9457) con un código estable, por ejemplo `franja_ocupada` (409), `fuera_de_horario` (422) o `limite_de_citas` (429).
- La creación de citas acepta `Idempotency-Key` para que un reintento no duplique.
- Fechas en ISO 8601 con zona.

## 7. Concurrencia

La API valida las reglas y la base de datos tiene la última palabra con la restricción de exclusión. Si dos reservas compiten, una recibe `franja_ocupada`. Las ediciones del panel usan un número de versión para no sobrescribir cambios ajenos.

## 8. Cómo se prueba

| Nivel | Qué | Herramienta |
|---|---|---|
| Dominio | Disponibilidad, estados y objetos de valor | `cargo test`, sin base de datos |
| Casos de uso | Permisos y flujos con puertos simulados | `cargo test` |
| Integración | Exclusión, RLS y repositorios | PostgreSQL real en CI |
| Extremo a extremo | Reservar y atender | Playwright |

Desarrollo guiado por pruebas en dominio y casos de uso.
