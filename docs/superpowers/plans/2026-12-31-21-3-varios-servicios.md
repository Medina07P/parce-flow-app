# Spec 21, tanda 3: varios servicios en una cita

Origen: [spec 21 §4](../specs/2026-12-31-21-cambios-cliente-design.md). El usuario pidió el 2026-12-31 programar esta tanda y revisar después todo; este plan recoge las decisiones, sin copiar el código.

## Decisiones

- `cita_servicio` guarda cada servicio con su orden, precio y duración. `cita.precio` y `cita.duracion_min` son los totales; `cita.servicio_id` es el primero.
- La función `servicios_de_cita` arma «Corte + Barba». La usan todas las lecturas; si una cita no tiene filas (la escribió la API anterior), cae a `cita.servicio_id`.
- El público solo inserta filas de una cita creada en la misma transacción.
- Al reprogramar, los servicios que siguen conservan su precio y duración; los nuevos entran con los del catálogo. Sin cambiar de barbero solo se comprueba que haga los nuevos.
- Cambiar la hora desde el enlace conserva los servicios y ofrece solo barberos que hacen todos.
- Las rutas aceptan `servicios` y también `servicio` (público) o `servicio_id` (panel) solo. En la consulta de disponibilidad, `servicios` va separado por comas.

## Tareas (un commit cada una, con sus pruebas primero)

1. **Datos:** reglas en `domain` (1 a 4 distintos, suma de máximo 480 min), migración `0025_varios_servicios.sql` (tabla, RLS, copia de las citas existentes, función y `avisos_de_equipo`) y lecturas con los nombres juntos.
2. **Panel:** crear y mover con varios; la agenda entrega la lista con precio y duración.
3. **Reserva y enlace:** disponibilidad, reserva y cambio de hora con varios.
4. **Web:** casillas en la reserva y el panel, «Corte + 1 más» en la tarjeta, total en la hoja, pasar a otro barbero y «Reservar de nuevo».

Verificación de cada tarea: `cargo test --locked`, `clippy -D warnings`, `fmt --check`; en `web/`, `npm test`, `typecheck`, `lint` y `build`.
