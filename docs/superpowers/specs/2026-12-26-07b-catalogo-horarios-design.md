# Spec 07b: Catálogo, horarios y permisos

**Fecha:** 2026-12-26 · **Estado:** aprobado el 2026-12-26. Cubre la historia 4 del backlog (RF-04, RF-06 a RF-09, RF-26 y RF-29 a RF-31).

Parte del [Núcleo](2026-12-25-plan-maestro-design.md). Se apoya en los specs [04](2026-12-25-04-dominio-diseno-design.md), [05](2026-12-25-05-experiencia-usuario-design.md), [07a](2026-12-25-07a-identidad-barberias-design.md) y [07f](2026-12-26-07f-perfil-barbero-enlace-cita-design.md).

## 1. Alcance

**Entra:** servicios, barberos, su acceso y su perfil, horarios, días libres y permisos, ajustes de la barbería, cálculo de horas libres y la lista guiada del primer uso.

**No entra:** reservar (07c); citas, y con ellas la reasignación (07d); avisos push (spec 12); R2 en producción (historia de despliegue).

## 2. Requisitos nuevos

- **RF-29** El dueño registra días libres y permisos de un barbero o de toda la barbería, por rango de horas o por días completos, sin límite de cantidad.
- **RF-30** El barbero pide permisos desde su perfil y el dueño los aprueba o rechaza, con historial de quién y cuándo.
- **RF-31** Al aprobar un permiso, el dueño ve las citas afectadas y las reasigna, reprograma o cancela. Se construye en 07d.

## 3. Quién hace qué

| Qué | Contenido | Dueño | Barbero |
|---|---|---|---|
| Servicios | Nombre, duración, precio y visibilidad | Administra | Consulta |
| Barberos | Nombre, color, servicios y si está activo | Administra | Consulta el suyo |
| Perfil (07f) | Foto y descripción | Los de todos | El suyo |
| Horario | Por día: entrada, salida y un descanso | Administra | Consulta el suyo |
| Ajustes | Nombre, WhatsApp, intervalo, confirmación automática y plazo para cancelar | Administra | — |
| Acceso | Invitar y quitar | Administra | — |
| Permisos | Ver sección 5 | Registra, responde y anula | Pide y retira los suyos |

Cada caso de uso comprueba el permiso y niega por defecto.

## 4. Catálogo, barberos y ajustes

- Un servicio o un barbero no se borra, se desactiva.
- El precio y la duración son del servicio, iguales para todos los barberos.
- Un barbero puede existir sin acceso: recibe reservas aunque nunca entre.
- El dueño puede crear su propia ficha de barbero y ligarla a su cuenta. No necesita otra.
- El acceso funciona como el de los dueños: se guarda el correo y se copia el enlace. Quitarlo no borra la ficha.
- Valores iniciales: intervalo de 30 minutos (de 10 a 120), confirmación automática y 2 horas para cancelar (de 0 a 48).

| Dato | Límite |
|---|---|
| Nombre de servicio o barbero | 1 a 80 caracteres |
| Duración | 5 a 480 minutos, de 5 en 5 |
| Precio | Entero, 0 o más, en la moneda de la barbería |
| Color del barbero | Uno de una paleta fija, legible en ambos temas |
| Horario | Salida después de entrada; descanso dentro del horario |

## 5. Días libres y permisos

Cada permiso guarda a quién aplica (un barbero o toda la barbería), cuándo (uno o varios días completos, o un rango de horas de un día), un motivo opcional de hasta 200 caracteres y quién lo pidió, quién respondió y cuándo. El campo del motivo advierte que no se escriban datos de salud (spec 03).

| Estado | Cómo se llega | Bloquea la agenda |
|---|---|---|
| Pendiente | El barbero lo pide | No |
| Aprobado | El dueño lo aprueba o lo registra él mismo | Sí |
| Rechazado | El dueño lo rechaza, con una respuesta opcional | No |
| Anulado | El barbero retira uno pendiente, o el dueño anula uno aprobado | No |

- Nada se borra y cada cambio queda en `auditoria`.
- El barbero solo pide permisos para sí, desde hoy en adelante. El dueño puede registrar fechas pasadas.
- El barbero ve los suyos y los de toda la barbería.
- El dueño ve una badge con las solicitudes pendientes. Sin avisos push, el barbero consulta la respuesta al entrar.

### Citas afectadas (07d)

Aprobar o registrar un permiso no cancela nada. El dueño ve las citas que caen dentro y, para cada una, elige:

- **Reasignar** a un barbero que haga ese servicio y esté libre a esa hora.
- **Reprogramar** o **cancelar**, con el mensaje de WhatsApp preparado (RF-21).

## 6. Horas libres

`CalculadorDisponibilidad` es una regla del dominio. Recibe el horario del día, los permisos aprobados, la duración del servicio, el intervalo, los periodos ocupados y la hora actual, y devuelve las franjas libres.

- Las franjas se cuentan desde la entrada y, después del descanso, desde que este termina (RF-11).
- Una franja es válida si el servicio completo cabe en el horario y no toca el descanso, un permiso ni un periodo ocupado.
- En 07b no hay citas: los periodos ocupados llegan vacíos.
- Las horas son las de la zona de la barbería.

## 7. Datos

| Tabla | Campos principales |
|---|---|
| `barberia` | Suma `whatsapp`, `intervalo_min`, `confirma_sola`, `plazo_cancelacion_h` |
| `servicio` | `nombre`, `duracion_min`, `precio`, `visible`, `activo` |
| `barbero` | `sede_id`, `membresia_id` (opcional), `nombre`, `color`, `descripcion`, `foto`, `activo` |
| `barbero_servicio` | `barbero_id`, `servicio_id` |
| `jornada` | `barbero_id`, `dia`, `entrada`, `salida`, `descanso_desde`, `descanso_hasta` |
| `permiso` | `barbero_id` (vacío = toda la barbería), `desde`, `hasta`, `hora_desde`, `hora_hasta`, `motivo`, `estado`, `solicitado_por`, `respondido_por`, `respuesta` y sus fechas |

Todas llevan `barberia_id` y Row Level Security.

## 8. API (`/v1/barberias/{id}`)

| Método y ruta | Acceso |
|---|---|
| `GET`, `POST /servicios`; `PATCH /servicios/{sid}` | Dueño; el barbero consulta |
| `GET`, `POST /barberos`; `PATCH /barberos/{bid}` | Dueño; el barbero consulta el suyo |
| `PUT /barberos/{bid}/horario` | Dueño |
| `PUT`, `DELETE /barberos/{bid}/acceso` | Dueño |
| `PATCH /barberos/{bid}/perfil`; `PUT`, `DELETE /barberos/{bid}/foto` | Dueño; el barbero el suyo |
| `GET`, `PATCH /ajustes` | Dueño |
| `GET`, `POST /permisos` | Dueño y barbero |
| `PATCH /permisos/{pid}` | Dueño responde o anula; el barbero retira |

Errores nuevos: `permiso_ya_respondido` (409) e `imagen_no_valida` (422). Los datos no válidos usan `dato_no_valido`.

## 9. Pantallas

- **Dueño:** servicios, barberos (ficha, horario y acceso), permisos y ajustes.
- **Barbero:** mi perfil, mi horario y mis permisos.
- **Primer uso:** el panel muestra lo que falta (servicios, barberos y horarios) hasta completarlo.

Antes de programar se hace un prototipo navegable y se aprueba.

El [prototipo de la primera tanda](../../prototipos/07b/index.html) se aprobó el 2026-12-26. Fija además:

- El inicio del dueño lleva a servicios, barberos y ajustes por renglones, sin pestañas inferiores.
- El intervalo se elige entre 15, 20, 30, 45 y 60 minutos. La API sigue aceptando de 10 a 120.

El [prototipo de la segunda tanda](../../prototipos/07b/horarios.html) se aprobó el 2026-12-26. Fija además:

- El horario se abre desde la ficha del barbero; cada día muestra el turno y el descanso en una barra sobre la misma escala.
- Las horas se muestran en formato de 12 horas.
- El permiso que registra el dueño queda aprobado sin paso de confirmación.
- El inicio del dueño suma «Permisos» con las solicitudes por responder.

## 10. Pruebas

- Franjas: bordes del horario, descanso, permiso por horas y por días, servicio que no cabe.
- Un barbero no cambia nada de otro ni de otra barbería, y no puede aprobar su permiso.
- Un permiso ya respondido no se responde otra vez, tampoco con dos peticiones a la vez.
- RLS en cada tabla nueva y, por cada ruta, ninguna barbería accede a otra.
- Carga de foto según el spec 07f.

## 11. Entrega

Dos planes, cada uno en su rama y con su pull request:

1. Servicios, barberos, acceso, perfil con foto y ajustes.
2. Horarios, permisos y cálculo de horas libres.
