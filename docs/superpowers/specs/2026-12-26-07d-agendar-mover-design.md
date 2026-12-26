# Spec 07d, tanda 2: agendar y mover

**Fecha:** 2026-12-26 · **Estado:** diseño aprobado en conversación; pendiente la revisión de este documento. Cubre RF-17 (crear y reprogramar), RF-18 y RF-31.

Completa el [spec 07d](2026-12-26-07d-agenda-design.md). Se apoya en los specs [07b](2026-12-26-07b-catalogo-horarios-design.md) (horarios y permisos), [07c](2026-12-26-07c-reservas-design.md) (citas y clientes), [07e](2026-12-25-07e-sin-conexion-design.md) y [03](2026-12-25-03-seguridad-cumplimiento-design.md).

## 1. Alcance

Dos entregas, cada una con su plan y pull request:

1. **Crear y reprogramar** citas desde el panel, con el permiso nuevo del barbero.
2. **Citas afectadas por un permiso:** pasarlas a otro barbero, reprogramarlas o cancelarlas.

**No entra:** trabajar sin conexión (07e), fichas e historial de clientes (historia 7), el enlace de la cita (07f) ni avisos push (spec 12).

## 2. Quién puede

| Acción | Dueño | Barbero |
|---|---|---|
| Crear y reprogramar | Cualquier agenda | Solo la suya, con **Agendar y mover sus citas** |
| Pasar una cita a otro barbero | Sí | No |
| Resolver citas afectadas | Sí | No |

El permiso es el tercer interruptor de la ficha del barbero, junto a los dos del spec 07d. Empieza apagado. Sin él, el barbero no ve «Nueva cita», «Reprogramar» ni puede tocar los huecos.

## 3. Pantallas

### Nueva cita

- Se entra con «Nueva cita» en la agenda o tocando un hueco «Libre», que ya trae barbero y hora.
- Un solo formulario en pantalla completa: servicio, barbero (lo elige el dueño), día, hora, nombre, apellido, celular y nota.
- Solo se ofrecen barberos activos que hacen el servicio.
- La hora se sugiere con «Ahora» (el múltiplo de 5 minutos anterior) y los huecos libres donde cabe el servicio. También se escribe otra, de 5 en 5 minutos.
- Obligatorios: servicio, barbero, día, hora y nombre.
- Si se escribe un celular, es obligatorio marcar «El cliente autoriza guardar sus datos».
- Al guardar vuelve a la agenda de ese día, con el aviso «Cita agendada».

### Cuando la hora tiene un problema

| Situación | Qué pasa |
|---|---|
| Se cruza con otra cita del barbero | No se guarda y se dice con cuál: «Se cruza con Julián, 11:30 a 12:00» |
| Fuera del horario, en el descanso o en un permiso aprobado | Advertencia; se puede «Agendar de todas formas» (RF-18) |

### Reprogramar

- Botón en la hoja de las citas por confirmar o confirmadas.
- El mismo formulario, ya lleno. Los datos del cliente no se editan.
- La cita conserva su estado. Si no cambia el servicio, conserva precio y duración; si cambia, toma los del catálogo.
- Al terminar se ofrece «Avisar el cambio por WhatsApp», a quien puede ver el celular y si la cita lo tiene. Texto: «Hola {nombre}, tu cita de {servicio} quedó para el {día} a las {hora}. {barbería}».

### Citas afectadas por un permiso

- Afectada: cita por confirmar o confirmada, que aún no empieza, y que se cruza con un permiso aprobado de su barbero o de toda la barbería.
- Al aprobar o registrar un permiso, el dueño ve la lista. Cada cita se puede pasar a otro barbero, reprogramar o cancelar. La lista se vuelve a abrir desde el detalle del permiso.
- «Pasar a otro barbero» solo ofrece a quienes hacen el servicio y están libres a esa hora, dentro de su horario. Conserva día, hora, precio y duración, y ofrece el mensaje de WhatsApp.
- Aprobar un permiso no cancela nada. Las citas sin resolver llevan la badge «En permiso» en la agenda.

## 4. Reglas

1. La restricción `cita_sin_cruce` sigue impidiendo dos citas cruzadas de un barbero.
2. Una cita creada desde el panel nace `confirmada`.
3. Los límites de la reserva en línea (anticipación mínima, 45 días y tres citas por celular) no aplican al equipo.
4. Se agenda desde hoy hasta 365 días adelante. Hoy se admiten horas que ya pasaron, para anotar a quien ya fue atendido; en días anteriores, no.
5. La cita empieza y termina el mismo día.
6. Precio y duración salen del catálogo. El servidor no los recibe del navegador.
7. El servidor comprueba horario y permisos. Fuera de ellos solo guarda si la petición dice que se aceptó la advertencia.
8. Reprogramar o reasignar envía lo que la pantalla veía (estado, barbero, día y hora). Si ya cambió, responde `cita_cambio`.

## 5. Datos del cliente

- Con celular, la cita se une a la ficha de ese número en la barbería o crea una. Una ficha existente no se modifica.
- Sin celular no hay ficha: el nombre queda solo en la cita.
- Queda registrado quién marcó la autorización y cuándo, con la versión `panel-1`.
- La auditoría, los registros y la señal de cambios no llevan datos personales.

**Pendiente antes del piloto:** un abogado debe confirmar que la casilla marcada por el equipo basta como prueba de autorización (Ley 1581), y qué aplica cuando solo se anota el nombre.

## 6. Datos

Migración nueva:

| Tabla | Cambio |
|---|---|
| `membresia` | `puede_agendar`, falso por defecto |
| `cliente` | `apellido` puede ir vacío |
| `cita` | `cliente_id` opcional y `apellido` puede ir vacío; `autorizada_en` y `autorizacion_version` opcionales; `autorizada_por` |

`parce_app` recibe solo lo necesario para insertar citas y clientes y cambiar de una cita el barbero, el servicio, el periodo, el precio y la duración. RLS limita al barbero a sus propias citas.

## 7. API

| Ruta | Quién | Para qué |
|---|---|---|
| `POST /v1/barberias/{id}/citas` | Según §2 | Crear, con `Idempotency-Key` |
| `PUT /v1/barberias/{id}/citas/{cita}` | Según §2 | Reprogramar o reasignar, con `Idempotency-Key` |
| `GET /v1/barberias/{id}/permisos/{permiso}/citas` | Dueño | Citas afectadas |

La agenda agrega `en_permiso` a cada cita, y los permisos del barbero agregan `agendar`. Las horas sugeridas salen de `GET .../agenda?fecha=`.

Errores nuevos o reutilizados: `franja_ocupada` (409), `cita_cambio` (409), `fuera_de_horario` (422), `dato_no_valido` (422) y `sin_permiso` (403).

Crear y mover avisan la señal de cambios (spec 07d, §8).

## 8. Pruebas

- De dos altas simultáneas a la misma hora entra una sola.
- Repetir una petición no crea dos citas.
- Un barbero sin permiso no crea ni mueve; con permiso, solo en su agenda; nunca reasigna.
- Fuera del horario solo se guarda con la advertencia aceptada; una cita cruzada no se guarda nunca.
- Un alta sin celular no crea cliente; con celular y sin autorización no se guarda.
- Las pantallas nuevas caben desde 320 px, en horizontal y con letra grande.

## 9. Antes de programar

Prototipo navegable en `docs/prototipos/07d/`, aprobado antes del plan.
