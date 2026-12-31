# Spec 01: Visión y requisitos del MVP

**Fecha:** 2026-12-25 · **Estado:** aprobado el 2026-12-25

## 1. Visión

Para barberías que agendan por mensajes o en papel, parce-flow permite que sus clientes reserven solos y que el equipo vea la agenda al instante, sin citas cruzadas.

**Meta del MVP:** reemplazar la aplicación anterior en una barbería real, sobre una base que admita muchas.

**Éxito:** esa barbería trabaja cuatro semanas seguidas solo con parce-flow, sin citas cruzadas ni datos perdidos.

## 2. Actores

| Actor | Acceso | Puede |
|---|---|---|
| Cliente | Sin cuenta | Reservar y, con el enlace de su cita, confirmar o cancelar |
| Barbero | Con cuenta | Ver su horario y sus citas |
| Dueño | Con cuenta | Administrar su barbería |
| Superadministrador | Con cuenta | Crear y suspender barberías y asignar dueños |

## 3. Requisitos funcionales

### Plataforma y acceso

- **RF-01** El superadministrador crea una barbería con nombre, enlace único y al menos un dueño.
- **RF-02** El superadministrador suspende y reactiva barberías. Una suspendida no recibe reservas ni deja entrar a su equipo.
- **RF-03** Solo el superadministrador agrega o quita dueños.
- **RF-04** El dueño da y quita acceso a sus barberos.
- **RF-05** El equipo inicia sesión con Google o con correo y contraseña.

- **RF-25** El superadministrador registra el pago de una barbería (fecha, valor y medio) y hasta cuándo queda paga. Pasado ese plazo y 5 días de gracia, deja de recibir reservas, pero su equipo puede entrar.

### Catálogo

- **RF-06** El dueño administra servicios: nombre, duración, precio y visibilidad.
- **RF-07** El dueño administra barberos: nombre, color, servicios que realiza y si está activo.
- **RF-08** Cada barbero tiene horario semanal con un descanso por día.
- **RF-09** El dueño define nombre, WhatsApp, intervalo de agenda (10 a 120 minutos) y si las reservas se confirman solas.
- **RF-29 a RF-31** Días libres y permisos, pedidos por el barbero y aprobados por el dueño (agregado el 2026-12-26; [spec 07b](2026-12-26-07b-catalogo-horarios-design.md)).

### Reserva en línea

- **RF-10** El cliente elige servicio, barbero (o cualquiera), día y hora desde un enlace o QR.
- **RF-11** Solo se ofrecen horas futuras, dentro del horario, fuera del descanso y libres, hasta 45 días adelante. Después del descanso los intervalos se cuentan desde que este termina.
- **RF-12** Con "cualquier barbero" se asigna el que tenga menos citas ese día.
- **RF-13** El cliente deja nombre, apellido, celular y una nota opcional, y autoriza el tratamiento de sus datos.
- **RF-14** La cita queda confirmada o pendiente según el ajuste de la barbería.
- **RF-15** El cliente puede agregar la cita a su calendario y escribir a la barbería por WhatsApp.
- **RF-32** La barbería define la anticipación mínima para reservar en línea (agregado el 2026-12-26; [spec 07c](2026-12-26-07c-reservas-design.md)).

### Perfil del barbero y enlace de la cita

Agregado el 2026-12-26; detalle en el [spec 07f](2026-12-26-07f-perfil-barbero-enlace-cita-design.md).

- **RF-26** Cada barbero tiene un perfil con foto y descripción, que el cliente ve al elegirlo.
- **RF-27** Cada cita tiene un enlace privado para consultarla sin cuenta.
- **RF-28** Desde ese enlace el cliente confirma que asiste o cancela, dentro del plazo de la barbería.

### Agenda

- **RF-16** Vista por día con una columna por barbero; el barbero solo ve la suya.
- **RF-17** El dueño crea, reprograma, confirma, cancela y marca citas como atendidas o inasistencia.
- **RF-18** El dueño puede agendar fuera del horario tras confirmar una advertencia, pero nunca cruzar citas.
- **RF-19** Resumen del día: citas, por confirmar, atendidas e ingresos.
- **RF-20** La agenda abierta refleja las reservas nuevas sin recargar, en menos de 30 segundos.
- **RF-21** El dueño dispone de mensajes de WhatsApp preparados para confirmar, recordar y cancelar.

### Clientes

- **RF-22** Se crea la ficha del cliente al reservar o agendar, identificada por su celular dentro de cada barbería.
- **RF-23** El dueño busca clientes y ve sus datos, preferencias e historial.
- **RF-24** El dueño puede eliminar o anonimizar un cliente que lo solicite.

## 4. Requisitos de calidad (ISO/IEC 25010)

Metas propuestas para el MVP.

| ID | Atributo | Meta verificable |
|---|---|---|
| RNF-01 | Adecuación funcional | Ninguna cita solapada en una prueba de reservas simultáneas |
| RNF-02 | Rendimiento | 95 % de respuestas en menos de 500 ms con el servicio activo; primera respuesta tras inactividad en menos de 5 s |
| RNF-03 | Seguridad | Pruebas automáticas demuestran que una barbería no accede a datos de otra |
| RNF-04 | Seguridad | Reservas anónimas con límite de frecuencia y verificación antiabuso |
| RNF-05 | Capacidad de interacción | Un cliente reserva en menos de 2 minutos desde el celular; WCAG 2.2 nivel AA |
| RNF-06 | Fiabilidad | Disponibilidad mensual de 99 % |
| RNF-07 | Fiabilidad | Respaldo diario; pérdida máxima de 24 h y recuperación en 8 h, probada |
| RNF-08 | Mantenibilidad | Cobertura de pruebas del dominio de 90 % o más; dependencias entre capas verificadas |
| RNF-09 | Compatibilidad | Dos últimas versiones de Chrome, Safari, Edge y Firefox |
| RNF-10 | Flexibilidad | Moneda y zona horaria configurables por barbería; modelo con varias sedes |

## 5. Fuera del MVP

Bonos prepagados, fidelidad, pedidos de cambio del barbero distintos de los permisos, accesos temporales, notificaciones push, portafolio de cortes, calificaciones, aplicación móvil, registro autónomo, cobro automático de suscripciones, datos de ejemplo y exportación desde la interfaz.

## 6. Backlog inicial

| Orden | Historia | Requisitos | Se considera hecha cuando |
|---|---|---|---|
| 1 | Base del proyecto y CI | RNF-08 | Cada push compila y corre las pruebas |
| 2 | Iniciar sesión con rol | RF-05 | Cada rol ve solo lo suyo |
| 3 | Crear barbería y dueño | RF-01 a 03, RF-25 | El dueño entra a su panel |
| 4 | Configurar catálogo y horarios | RF-06 a 09 | Se calculan las horas libres |
| 5 | Reservar en línea | RF-10 a 15 | Dos reservas simultáneas a la misma franja: solo una entra |
| 6 | Gestionar la agenda | RF-16 a 21 | El dueño atiende un día completo |
| 7 | Consultar clientes | RF-22 a 24 | Historial visible y borrado funcionando |
| 8 | Piloto | RNF-01 a 07 | Cuatro semanas sin incidentes graves |

Trabajo en iteraciones de dos semanas, con un tablero Kanban y el perfil Básico de ISO/IEC 29110 como guía.

## 7. Supuestos confirmados

1. El equipo entra con Google o correo y contraseña. Para iOS habrá que sumar Sign in with Apple.
2. El cliente cancela desde el enlace de su cita hasta el plazo de la barbería; después, escribiéndole (cambiado el 2026-12-26).
3. Cada barbero trabaja en una sola sede.
4. La barbería piloto empieza con agenda vacía; no se migran datos de la aplicación anterior.
