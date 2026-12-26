# Spec 07d: Agenda del equipo

Diseño aprobado el 2026-12-26. Historia 6.

Parte del [Núcleo](2026-12-25-plan-maestro-design.md). Se apoya en los specs [01](2026-12-25-01-vision-requisitos-design.md), [02](2026-12-25-02-arquitectura-design.md), [04](2026-12-25-04-dominio-diseno-design.md), [05](2026-12-25-05-experiencia-usuario-design.md) §4, [07c](2026-12-26-07c-reservas-design.md), [07e](2026-12-25-07e-sin-conexion-design.md) y en el [ADR 009](../../adr/009-senal-de-cambios.md).

## 1. Alcance

Se construye en dos tandas, cada una con su prototipo, plan y pull request:

1. **Ver y atender:** agenda del día, solicitudes, cambios de estado, mensajes de WhatsApp, permisos del barbero y reservas que aparecen solas (RF-16, RF-17 en parte, RF-19 a 21).
2. **Agendar y mover:** crear citas desde el panel (también fuera del horario, RF-18), reprogramar y resolver las citas afectadas por un permiso (RF-31). Se diseña antes de su prototipo.

**No entra en la tanda 1:** el badge de asistencia y el enlace de la cita en los mensajes (spec 07f), que dependen de la tanda 2 de 07c; las fichas de clientes (historia 7); avisos push (spec 12).

Mientras no exista la tanda 2, quien llega sin reserva no queda anotado y esa hora sigue apareciendo libre en línea.

## 2. Pantallas

### Agenda del día

- Se cambia de día con flechas; un botón vuelve a hoy. «Hoy» es el día en la zona de la barbería.
- Resumen: citas (sin contar canceladas), por confirmar, atendidas e ingresos (suma del precio de las atendidas).
- En el celular, una pestaña por barbero; en pantalla ancha, una columna por barbero.
- Las citas van en orden, con los huecos libres del horario de cada barbero marcados. En esta tanda los huecos no se pueden tocar.
- Las canceladas siguen visibles ese día, con quién las canceló.
- El barbero solo ve lo suyo y no ve ingresos.

### Solicitudes

Citas futuras por confirmar, ordenadas por fecha, con la cantidad en una badge. La ve el dueño; el barbero con permiso para confirmar ve las suyas. Una cita sin confirmar cuya hora ya pasó se ve solo en la agenda de ese día.

## 3. Estados y acciones

| Estado | Acción | Pasa a | Cuándo |
|---|---|---|---|
| Reservada | Confirmar | Confirmada | Siempre |
| Reservada o confirmada | Cancelar | Cancelada | Siempre |
| Reservada o confirmada | Atendida | Completada | Desde la hora de inicio |
| Reservada o confirmada | No asistió | No asistió | Desde la hora de inicio |
| Cancelada | Reactivar | Confirmada | Si la hora sigue libre |
| Completada o no asistió | Deshacer | Confirmada | Solo el día de la cita |

Esto cambia el diagrama del spec 02: desde «reservada» se puede marcar la asistencia sin confirmar antes, y «completada» y «no asistió» dejan de ser definitivas durante el día de la cita, para corregir un toque equivocado.

Cancelar pide confirmación, libera la hora y ofrece el mensaje de WhatsApp para avisar al cliente.

## 4. Permisos

Cambia RF-17: el barbero también actúa sobre sus propias citas. Nunca sobre las de otro.

| Acción | Dueño | Barbero |
|---|---|---|
| Ver citas | Todas | Las suyas |
| Atendida, no asistió, deshacer | Sí | Las suyas |
| Confirmar, cancelar, reactivar, ver solicitudes | Sí | Con el permiso **Confirmar y cancelar sus citas** |
| Ver el celular y escribir por WhatsApp | Sí | Con el permiso **Ver el celular y escribir por WhatsApp** |
| Dar permisos, servicios, horarios, ajustes y accesos | Sí | No |

- El dueño ajusta los dos permisos en la pantalla del barbero, junto a su acceso. Empiezan apagados.
- Pertenecen al acceso: al quitarlo se borran.
- Un cambio vale desde la siguiente acción, sin volver a iniciar sesión.
- El servidor los comprueba en cada petición. Sin el permiso del celular, el número no se envía.
- El barbero ve de sus citas: nombre, apellido, servicio, hora, valor y nota.
- Si puede cancelar y no ve el celular, el diálogo le dice «Avísale al dueño para que le escriba al cliente», y el dueño tiene el botón de WhatsApp en la cita cancelada.
- Ninguno de estos permisos toca los del superadministrador.

## 5. Mensajes de WhatsApp (RF-21)

Se abren en WhatsApp con el texto escrito; no se envían solos.

| Mensaje | Texto |
|---|---|
| Confirmar | Hola {nombre}, tu cita de {servicio} quedó confirmada para el {día} a las {hora}. {barbería} |
| Recordar | Hola {nombre}, te recordamos tu cita de {servicio} el {día} a las {hora}. {barbería} |
| Cancelar | Hola {nombre}, tu cita de {servicio} del {día} a las {hora} quedó cancelada. {barbería} |

## 6. Datos

- `membresia` gana `puede_confirmar` y `puede_ver_celular`, falsos por defecto.
- `operacion`: `barberia_id` y clave única del dispositivo, para aplicar cada cambio una sola vez (spec 07e).
- `barberia` gana el identificador aleatorio de su señal.
- Las citas usan los estados que ya existen. RLS sigue aislando cada barbería.

## 7. API

| Ruta | Quién | Para qué |
|---|---|---|
| `GET /v1/barberias/{id}/agenda?fecha=` | Dueño y barbero | Citas, horario del día y resumen |
| `GET /v1/barberias/{id}/solicitudes` | Dueño; barbero con permiso | Citas futuras por confirmar |
| `POST /v1/barberias/{id}/citas/{cita}/estado` | Según §4 | Cambiar el estado, con `Idempotency-Key` |
| `PUT /v1/barberias/{id}/barberos/{barbero}/permisos` | Dueño | Guardar los permisos |

El cambio de estado envía el estado que la pantalla veía. Si ya cambió, la API responde `cita_cambio` y la pantalla recarga. Si la hora ya no está libre al reactivar, responde `franja_ocupada`.

Cada cambio de estado y de permisos queda en `auditoria`, sin datos personales.

## 8. Reservas que aparecen solas (RF-20)

Según el ADR 009: después de guardar un cambio de cita (también una reserva en línea), la API sube un número de versión en un documento de Firestore con identificador aleatorio y sin datos personales. El panel lo escucha y solo entonces pide los datos. Las reglas permiten leer ese documento, no listarlos ni escribir.

- Si no se puede avisar, el cambio se guarda igual.
- El panel actualiza también al volver a primer plano y con un botón.
- Sin la cuenta de servicio configurada (desarrollo), la API no envía la señal.

## 9. Móvil

Requisito de todas las pantallas de la agenda:

- Sin desplazamiento horizontal de 320 px a pantallas anchas, también en horizontal y con la letra del sistema ampliada. Las pestañas de barberos son lo único que se desliza de lado.
- Controles de 44 px como mínimo.
- El menú inferior y las hojas respetan el área segura del teléfono.
- Una hoja más alta que la pantalla se desplaza por dentro.
- Las columnas por barbero aparecen desde 900 px; antes, pestañas.

## 10. Pruebas

- Dominio: la tabla de estados y la de permisos.
- API: un barbero no ve ni cambia citas ajenas, no actúa sin permiso ni recibe el celular; repetir una operación no la aplica dos veces.
- Extremo a extremo: un cliente reserva y la cita aparece en la agenda, en una pantalla de celular.
- Antes de cerrar cada tanda, revisar las pantallas a 320, 360, 430 y 768 px y en horizontal.

## 11. Antes de programar

- Prototipo navegable en `docs/prototipos/07d/`, aprobado antes del plan.
- El usuario crea la base Firestore, publica sus reglas y genera la cuenta de servicio de la API. La clave no se guarda en el repositorio.
