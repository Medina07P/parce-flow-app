# Spec 12c: notificaciones push

Fecha: 2026-12-30. Aprobado completo por el usuario el 2026-12-30. Entra antes de producción.

Amplía los specs [07f](2026-12-26-07f-perfil-barbero-enlace-cita-design.md) (enlace de la cita), [07c](2026-12-26-07c-reservas-design.md) (reserva) y [07d](2026-12-26-07d-agenda-design.md) (agenda). Usa los [ADR 002](../../adr/002-firebase.md) y [014](../../adr/014-cloud-tasks.md).

## 1. Requisitos

- **RF-47** El cliente activa, para su cita y en ese celular, un recordatorio antes de que venza el plazo de cancelación.
- **RF-48** El cliente que activó los avisos se entera si la barbería reprograma o cancela su cita.
- **RF-49** El barbero recibe las reservas nuevas y cancelaciones de sus citas, y el dueño las de todas.
- **RF-50** La web se puede instalar en la pantalla de inicio.

## 2. Avisos al cliente

| Aviso | Cuándo |
|---|---|
| Recordatorio | 1 hora antes de que venza el plazo de cancelación (con plazo de 2 h, 3 h antes de la cita) |
| Cita reprogramada | Al guardar el cambio |
| Cita cancelada por la barbería | Al cancelar |

- Al tocar el aviso se abre el enlace de la cita.
- El botón «Avisarme antes de mi cita» está al terminar la reserva y en el enlace. El permiso del navegador se pide solo al tocarlo.
- Si al activar ya pasó la hora del recordatorio, no se envía; los cambios sí se avisan.
- Si ya confirmó su asistencia, el recordatorio no pide confirmar.
- Una cita cancelada no recibe recordatorio. Al reprogramar, el recordatorio sale según la hora nueva, aunque el anterior ya se hubiera enviado.
- Si cancela el propio cliente, no recibe aviso.
- El plazo que cuenta es el que tenga la barbería al programar el recordatorio.
- Una barbería suspendida o vencida no cambia nada: el cliente con cita sigue recibiendo sus avisos.

## 3. Avisos al equipo

- Reserva nueva y cancelación, sea del cliente o del equipo. Quien hizo el cambio no recibe aviso.
- Se activan en «Más», por dispositivo. Al cerrar sesión, ese dispositivo deja de recibir.
- Al tocar el aviso se abre la agenda en el día de la cita.
- Un barbero desactivado o un usuario retirado deja de recibir.

## 4. Texto y privacidad

- El aviso se ve con la pantalla bloqueada: nunca lleva celular, apellido ni nota. Al cliente: barbería, día y hora. Al equipo: primer nombre, servicio, día y hora.
- El código de la cita no viaja en la tarea programada ni en el aviso, ni se escribe en registros. El celular lo guarda al activar.
- Anonimizar un cliente borra las suscripciones de sus citas. Las suscripciones de citas ya pasadas se borran al registrar una nueva en la misma barbería.
- La política de `/privacidad` debe informar del identificador del dispositivo y de que los avisos pasan por Google.

## 5. Datos

Tabla `suscripcion_aviso`: `barberia_id`, `token` (Firebase), `cita_id` (cliente) o `usuario_id` (equipo), exactamente uno de los dos, `recordatorio_enviado_de` (inicio de la cita ya recordada) y `creada_en`. Una fila por token y cita, o por token y usuario.

- RLS por barbería. El rol público solo crea, lee y borra las de la cita cuyo código se presentó. Un miembro solo las suyas.
- Máximo 3 dispositivos por cita y 5 por usuario; al pasarse se borra el más antiguo.

## 6. API (`/v1`)

| Método y ruta | Acceso |
|---|---|
| `PUT`, `DELETE /publico/cita/avisos` | Con el código |
| `PUT`, `DELETE /barberias/{id}/avisos` | Dueño y barbero, sus propios dispositivos |
| `POST /interno/recordatorios` | Solo Cloud Tasks |

- `PUT` es idempotente. La respuesta de la reserva ya trae el código con el que se activa al terminar.
- La ruta interna exige un token OIDC de Google con la audiencia y la cuenta de servicio configuradas. La tarea llama a la dirección pública, así que pasa por el Worker como las demás.
- Las rutas públicas tienen límite de frecuencia. Errores: `cita_no_encontrada`, `dato_no_valido` y `aviso_no_programado` (503).

## 7. Arquitectura

Dos puertos nuevos:

| Puerto | Producción | Local y pruebas |
|---|---|---|
| `EnviadorDeAvisos` | Firebase Cloud Messaging (HTTP v1) con la cuenta de servicio actual | En memoria, anota lo enviado |
| `ProgramadorDeRecordatorios` | Cloud Tasks | En memoria, anota las tareas |

Sin las variables configuradas, la API arranca igual y los botones de avisos no aparecen.

### Recordatorio

1. Al activarlo se crea la tarea. Sin suscripción no hay tarea.
2. La tarea lleva la barbería, la cita y el inicio esperado.
3. Al ejecutarse, la API comprueba que la cita siga en pie, que el inicio coincida y que no se haya enviado. Si no, responde bien y no hace nada.
4. Envía a cada dispositivo de la cita y anota `recordatorio_enviado_de`.
5. Al reprogramar se crea otra tarea; la vieja no coincide y se descarta.

Cloud Tasks programa como máximo 30 días adelante. Si falta más, la tarea se programa a 29 días y, al ejecutarse, se vuelve a programar.

### Fallos

- Un aviso que no sale nunca bloquea reservar, cancelar ni reprogramar. Se registra sin datos personales.
- Si Firebase dice que el token ya no existe, se borra la suscripción.
- Si no se puede programar al activar, la suscripción no se guarda y el botón permite reintentar (`aviso_no_programado`).
- Si el envío falla por algo temporal, la ruta interna responde error y Cloud Tasks reintenta, con un máximo de intentos en la cola. Puede repetirse el aviso en un dispositivo que ya lo había recibido; se acepta.

## 8. Web

- Manifiesto con nombre e iconos de parce-flow, y un service worker propio para recibir los mensajes de Firebase Messaging. El service worker no guarda páginas para usar sin conexión (spec 07e).
- La CSP suma los dominios de registro de Firebase Messaging.
- Estados del botón: activar, activados (con «Quitar»), permiso bloqueado (cómo desbloquearlo), navegador sin soporte (no se muestra) y, en iPhone sin instalar, los pasos para agregar a la pantalla de inicio.
- El enlace instalado en iPhone debe conservar la cita: al abrir desde el icono no puede quedar en una página vacía.

## 9. Pruebas

- La hora del recordatorio, incluido el plazo de 0 horas, una reserva cercana y una cita a más de 30 días.
- Una tarea vieja, repetida o de una cita cancelada no envía.
- Nadie se suscribe con un código alterado ni a otra barbería (también en RLS).
- La ruta interna rechaza tokens ausentes, ajenos o con otra audiencia.
- Reservar y cancelar funcionan con el envío caído.
- Quien hace el cambio no recibe aviso; el barbero solo recibe lo suyo.
- A mano: envío real en Android y en iPhone instalado.

## 10. Entrega

Dos tandas: primero el cliente (con la web instalable) y después el equipo. En pruebas y producción hay que activar las API de Cloud Tasks y Messaging, crear la cola, dar permisos a la cuenta de servicio y generar la clave web.

## 11. Fuera de este spec

Segundo recordatorio, elegir la anticipación, pedir la calificación por push, WhatsApp o SMS automáticos y avisos en la app móvil (spec 09).
