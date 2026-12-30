# Spec 12b: calificaciones

Fecha: 2026-12-30. Reglas y [pantallas](../../prototipos/12b/calificaciones.html) aprobadas por el usuario; la parte técnica está pendiente de su revisión. Entra antes de producción.

Amplía los specs [07f](2026-12-26-07f-perfil-barbero-enlace-cita-design.md) (enlace de la cita), [07d](2026-12-26-07d-agenda-design.md) (agenda) y [12a](2026-12-30-12a-perfil-portafolio-design.md) (página del barbero).

## 1. Requisitos

- **RF-43** El cliente califica su cita atendida desde el enlace, sin cuenta.
- **RF-44** El promedio y los comentarios se ven en la página del barbero, y el promedio al elegir barbero.
- **RF-45** El equipo pide la calificación por WhatsApp desde la agenda.
- **RF-46** El dueño oculta comentarios; el barbero ve sus calificaciones.

## 2. Reglas

- Solo se califica una cita en «Atendida», de 1 a 5 estrellas, con comentario opcional de hasta 280 caracteres.
- Una vez por cita, sin edición. Repetir el envío devuelve la que ya existe, sin error.
- El plazo son 30 días desde la fecha de la cita, en la zona de la barbería.
- Con la barbería suspendida o vencida no se reciben calificaciones nuevas.
- Se publica de una vez, con el primer nombre y el mes. El formulario lo avisa antes de enviar.
- Las estrellas siempre cuentan. El dueño oculta o vuelve a mostrar el comentario; nadie lo edita ni lo borra.
- Si la cita deja de estar «Atendida», su calificación no cuenta ni se ve; si vuelve, cuenta otra vez.
- Si se anonimiza al cliente, se borran su nombre y su comentario y quedan las estrellas.
- El promedio se muestra con un decimal desde la primera calificación. Sin ninguna: «Sin calificaciones todavía».

## 3. Pantallas

| Dónde | Qué cambia |
|---|---|
| Enlace de la cita | Atendida y en plazo: formulario «¿Cómo te fue?». Ya calificada: sus estrellas y su comentario. Fuera de plazo: aviso y «Reservar otra cita» |
| Página del barbero | Promedio, número y comentarios, del más reciente al más antiguo, de 10 en 10 con «Ver más» |
| Reserva | Cada tarjeta de barbero suma «4,8 (23)» |
| Agenda, cita atendida | «Pedir calificación» abre WhatsApp con el mensaje; sin celular, copia el enlace. Ya calificada: sus estrellas |
| «Más» › Calificaciones | Dueño: todas, con filtro por barbero y «Ocultar comentario». Barbero: «Mis calificaciones», sin ocultar |

Las estrellas usan el color de acento de la página (spec 15); en el panel, el amarillo en oscuro y el color del texto en claro. Cada grupo de estrellas lleva su texto para lectores de pantalla.

## 4. Datos

Tabla `calificacion`, una fila por cita: `cita_id` (clave), `barberia_id`, `barbero_id`, `estrellas` (1 a 5), `nombre` (primer nombre), `comentario` (hasta 280), `creada_en`, `oculta_en` y `oculta_por`.

- RLS por barbería. El barbero solo lee las suyas; solo el dueño cambia `oculta_en` y `oculta_por`.
- El rol público inserta únicamente la de la cita cuyo código se presentó, y la base comprueba que esté «Atendida».
- Al anonimizar una cita, la base vacía `nombre` y `comentario`.
- El promedio y el total se calculan al consultar.

## 5. API (`/v1`)

| Método y ruta | Acceso |
|---|---|
| `GET /publico/cita` (suma el estado de la calificación y la calificación hecha) | Con el código |
| `POST /publico/cita/calificacion` | Con el código |
| `GET /publico/barberias/{slug}` (cada barbero suma promedio y total) | Público |
| `GET /publico/barberias/{slug}/barberos/{barbero}/calificaciones` | Público, paginado |
| `GET /barberias/{id}/calificaciones` | Dueño; barbero solo las suyas |
| `PATCH /barberias/{id}/calificaciones/{cita}` | Dueño |
| `GET` de la agenda (la cita atendida suma sus estrellas) | Como hoy |

Errores: `cita_no_calificable` (409), `plazo_vencido` (409) y `dato_no_valido` con su campo. Las rutas públicas tienen límite de frecuencia. Calificar, ocultar y mostrar quedan en la auditoría.

## 6. Pruebas

- No se califica una cita que no está atendida, fuera de plazo, dos veces, ni con un código alterado.
- La página pública no entrega apellido, celular ni comentarios ocultos.
- Un barbero no oculta ni ve las de otro; nadie las de otra barbería (también en RLS).
- Ocultar no cambia el promedio; anonimizar borra nombre y comentario y conserva las estrellas.
- El comentario se muestra como texto, sin interpretar HTML.
- Revisión a 360 px, en claro, oscuro y con color propio.

## 7. Fuera de este spec

Respuestas a los comentarios, promedio de la barbería como conjunto, edición por el cliente y envío automático de la petición (spec 12c).
