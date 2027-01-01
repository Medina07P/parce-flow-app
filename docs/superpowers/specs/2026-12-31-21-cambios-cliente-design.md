# Spec 21: Cambios del cliente

**Fecha:** 2026-12-31 · **Estado:** diseño aprobado en conversación el 2026-12-31; falta revisar este texto.

Parte de la [investigación de mejoras](../2026-12-31-investigacion-mejoras.md). Amplía los specs [07c](2026-12-26-07c-reservas-design.md), [07d](2026-12-26-07d-agendar-mover-design.md), [07e](2026-12-25-07e-sin-conexion-design.md), [07f](2026-12-26-07f-perfil-barbero-enlace-cita-design.md), [12c](2026-12-30-12c-notificaciones-design.md) y [16](2026-12-31-16-cuenta-cliente-design.md).

## 1. Alcance y tandas

Tres tandas, cada una con su plan, de la más pequeña a la más grande:

1. **Inasistencias visibles** en la agenda y al agendar.
2. **Cambiar la hora** desde el enlace de la cita.
3. **Varios servicios en una cita.** Reemplaza la exclusión del spec 07c §1 (el «servicio combinado»).

## 2. Inasistencias visibles

El cliente no ve nada de esto ni cambia su forma de reservar.

| Dónde | Qué se ve |
|---|---|
| Tarjeta de la agenda | En citas reservadas o confirmadas, badge con icono «No asistió 2» |
| Hoja de la cita | «No asistió 2 veces» |
| Solicitudes por confirmar | «No asistió 2 veces», que es donde se decide |
| Al agendar desde el panel | Al completar el celular, debajo: «Este cliente no asistió 2 veces». No impide guardar |
| Ficha del cliente | Ya existe, sin cambios |

### Reglas

1. Se cuentan todas las citas en `no_asistio` de ese cliente en esa barbería. Deshacer la marca la descuenta.
2. El barbero ve el total de la barbería, no solo el de sus citas. Recibe únicamente el número: ni fechas, ni barberos, ni nombre.
3. La consulta por celular exige el permiso de agendar. Un celular desconocido y un cliente sin faltas responden igual: cero.
4. Sin conexión, la badge sale de la copia guardada del día y el aviso al agendar no aparece.

### API

- Cada cita de la agenda suma `inasistencias` (entero).
- `POST /v1/barberias/{id}/clientes/inasistencias` con `{ "celular" }`. Es `POST` para que el celular no quede en los registros de acceso.

## 3. Cambiar la hora

### Lo que ve el cliente

En la página de su cita (`/c`), también si llega desde su cuenta, aparece «Cambiar hora» junto a confirmar y cancelar. Elige barbero, día y hora con la misma pantalla de la reserva, compara «antes» y «después» y confirma.

Cambian el barbero, el día y la hora. El servicio, el precio, la duración y sus datos quedan como estaban, aunque el catálogo haya cambiado.

### Reglas

1. Solo antes del plazo de cancelación de la barbería. Pasado el plazo se ofrece escribir por WhatsApp.
2. Solo citas reservadas o confirmadas.
3. La hora nueva cumple lo mismo que una reserva (spec 07c §4): horario, descanso, permisos, anticipación mínima y 45 días. Solo aparecen barberos que hacen el servicio; «Cualquiera» sigue disponible.
4. La propia cita no bloquea huecos, así que se puede correr 30 minutos.
5. Si la barbería confirma sola, queda `confirmada`; si no, vuelve a `reservada`.
6. Se borra la asistencia confirmada por el cliente y el recordatorio se mueve a la hora nueva.
7. Si otra persona toma la hora, se avisa, se actualizan las horas y **la cita anterior se conserva**.
8. No hay límite de cambios; rige el límite de peticiones de las rutas del enlace.
9. Con la barbería suspendida o vencida se puede confirmar y cancelar, pero no cambiar la hora (`no_recibe_reservas`).
10. El cambio queda auditado como hecho por el cliente.

### Lo que ve el equipo

El panel se actualiza y llega un aviso push «{Nombre} cambió la hora», con el antes y el después, al dueño y a los barberos involucrados.

### API

| Método y ruta | Acceso |
|---|---|
| `GET /v1/publico/cita/disponibilidad?barbero&fecha` | Público, con el código. Sin `barbero` es «Cualquiera» |
| `PUT /v1/publico/cita/horario` | Público, con el código |

El `PUT` envía la hora nueva y lo que la pantalla veía (barbero, día y hora). Si la cita ya cambió responde `cita_cambio`; si ya está en la hora pedida, responde bien sin avisar otra vez. Los demás errores son los que ya existen: `franja_ocupada`, `fuera_de_horario`, `plazo_vencido`, `no_recibe_reservas` y `cita_no_encontrada`.

El rol `parce_publico` suma solo el permiso de modificar las columnas que cambian.

## 4. Varios servicios en una cita

### Reglas

1. De 1 a 4 servicios distintos por cita, atendidos por **un solo barbero** en un bloque seguido.
2. Precio y duración son la suma. La suma no pasa de 480 minutos.
3. El servidor toma precios y duraciones del catálogo; nada de eso llega del navegador.
4. Solo se ofrecen barberos que hacen todos los elegidos, y las horas se calculan con la duración total. Si nadie hace la combinación: «Ningún barbero hace esos servicios juntos. Resérvalos por separado».
5. Cambiar la hora (§3) conserva los servicios, y el barbero nuevo debe hacerlos todos.

### Pantallas

| Dónde | Cambio |
|---|---|
| Reserva en línea | Casillas en vez de una sola opción; el resumen fijo suma precio y duración |
| Agendar y reprogramar en el panel | También permiten marcar varios |
| Tarjeta de la agenda | «Corte + 1 más» |
| Hoja de la cita | Cada servicio con su precio, y el total |
| Pasar a otro barbero | Solo quienes hacen todos |
| Enlace de la cita, calendario, WhatsApp, avisos y cuenta del cliente | «Corte + Barba» |
| «Reservar de nuevo» | Marca los mismos que sigan activos |

La calificación sigue siendo una por cita.

### Datos

- Tabla nueva `cita_servicio`: `barberia_id`, cita, servicio, orden, precio y duración del momento. Con RLS por barbería, como `cita`.
- `cita.precio` y `cita.duracion_min` pasan a ser los totales, así que `cita_sin_cruce` y los ingresos no cambian. `cita.servicio_id` se conserva como el primer servicio.
- La migración copia cada cita existente a `cita_servicio` con su único servicio.

### Compatibilidad

Las rutas que hoy reciben `servicio` aceptan además `servicios` (lista), y siguen aceptando `servicio` solo. Así no se pierde una cita anotada sin conexión antes de actualizar, ni falla una página abierta con la versión vieja.

## 5. Pruebas

- El barbero recibe el número de faltas y ningún otro dato; sin permiso de agendar no puede consultar por celular.
- No se cambia la hora fuera de plazo ni con un código alterado, aunque se llame a la API directamente.
- De dos cambios simultáneos a la misma hora entra uno, y el otro conserva su cita.
- Repetir un cambio no falla ni avisa dos veces.
- No se reserva una combinación que el barbero no hace completa, ni más de 4 servicios.
- Precio y duración de la cita son la suma de `cita_servicio`.
- Una operación sin conexión con el formato anterior se sube bien.
- Aislamiento: ninguna ruta nueva entrega datos de otra barbería.

## 6. Fuera de este spec

- Un barbero distinto por servicio.
- Que las faltas cambien cómo reserva el cliente (dejar pendiente o bloquear).
- Que el cliente cambie los servicios de una cita ya creada.
- Límite de cambios de hora.
