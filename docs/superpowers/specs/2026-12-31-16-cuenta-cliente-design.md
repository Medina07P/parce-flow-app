# Spec 16: cuenta del cliente

**Fecha:** 2026-12-31 · **Estado:** diseño aprobado por el usuario en conversación el 2026-12-31; falta que revise este texto. Primera parte de la versión 2.0.

Amplía los specs [07c](2026-12-26-07c-reservas-design.md) (reserva), [07f](2026-12-26-07f-perfil-barbero-enlace-cita-design.md) (enlace de la cita), [08a](2026-12-26-08a-clientes-design.md) (clientes), [12b](2026-12-30-12b-calificaciones-design.md) (calificaciones) y [12c](2026-12-30-12c-notificaciones-design.md) (web instalable). Usa el [ADR 002](../../adr/002-firebase.md).

## 1. Requisitos

- **RF-51** El cliente puede crear una cuenta opcional, con Google o con correo. Reservar sin cuenta sigue igual.
- **RF-52** El cliente guarda sus citas en su cuenta y ve las próximas y el historial de todas las barberías.
- **RF-53** El cliente ve sus barberías con visitas y sus calificaciones, marca favoritas y vuelve a reservar.
- **RF-54** La app instalada por un cliente abre en su perfil.
- **RF-55** El cliente puede eliminar su cuenta.

## 2. Decisiones

| Decisión | Motivo |
|---|---|
| Una sola cuenta de parce-flow para todas las barberías | El cliente compara y sabe cuál le gustó más. Deja listo el camino del mapa (3.0) |
| Sin SMS; el celular no se verifica | Sin costo por mensaje |
| Las citas nunca se buscan por celular | Cualquiera podría escribir un número ajeno y ver su historial |
| El vínculo va en una tabla aparte, no en la cita | Ninguna barbería sabe quién tiene cuenta ni cruza a un cliente con otras |

## 3. Entrar

- La opción aparece al terminar una reserva («Guardar en mi perfil»), en el enlace de la cita y en la página de inicio («Mi cuenta»).
- Google o correo, con el mismo proyecto de Firebase del equipo. Con correo, la contraseña se confirma al crearla y se puede ver u ocultar.
- La primera vez pide el nombre y la aceptación de la política. El celular es opcional y solo sirve para llenar la reserva.
- La cuenta de cliente no da acceso al panel. Una persona puede ser a la vez cliente y parte de un equipo.

## 4. Cómo llegan las citas

| Caso | Cómo se guarda |
|---|---|
| Reserva con la sesión iniciada | Sola |
| Reserva sin sesión | Al entrar desde «Guardar en mi perfil» |
| Otra cita (agendada por la barbería o anterior) | Abriendo su enlace y tocando «Guardar» |

- Una cita pertenece a una sola cuenta: la primera que la guarda. Repetir no es un error.
- Quien tiene el enlace puede guardarla, igual que hoy puede cancelarla. Desde el perfil se puede quitar.
- Una cita antigua cuyo enlace se perdió no se recupera.
- Si no se puede guardar al reservar, la reserva queda hecha y el botón permite reintentar.

## 5. El perfil (`/mi`)

| Sección | Contenido |
|---|---|
| Próximas | Citas por venir: confirmar o cancelar, con las mismas reglas y plazo del enlace |
| Mis barberías | Favoritas primero y luego por última visita. Visitas (citas atendidas), promedio de las estrellas que dio, última visita y «Reservar de nuevo» |
| Historial | Fecha, barbería, barbero, servicio, valor, estado y su calificación. Una cita atendida y en plazo se califica desde aquí |
| Mi cuenta | Nombre, celular, cerrar sesión y eliminar la cuenta |

- Una barbería aparece cuando hay al menos una cita guardada de ella.
- Sin calificaciones se muestran solo las visitas.
- Con la barbería suspendida o vencida, sus citas se siguen viendo y cancelando (spec 07f §3).
- El perfil no funciona sin conexión; lo dice y ofrece reintentar.

## 6. Eliminar la cuenta

- Borra el perfil, los vínculos y las favoritas. Pide confirmación.
- Las citas y calificaciones quedan en cada barbería: son parte de sus registros.
- El usuario de Firebase se borra solo si no pertenece a ningún equipo.
- Si la barbería anonimiza a un cliente, se borran los vínculos de sus citas y desaparecen del perfil.

## 7. Datos

| Tabla | Columnas |
|---|---|
| `cuenta_cliente` | `id`, `firebase_uid` (único), `nombre`, `celular` (opcional), `politica_version`, `aceptada_en`, `creada_en` |
| `cuenta_cita` | `cita_id` (clave), `barberia_id`, `cuenta_id`, `creada_en` |
| `cuenta_favorita` | `cuenta_id`, `barberia_id`, `creada_en` |

- RLS con un contexto nuevo, `app.cuenta_id`: una cuenta solo lee y escribe lo suyo, y solo lee las citas que tiene vinculadas.
- Los roles de barbería no leen ninguna de las tres tablas.

## 8. API (`/v1/mi`, con sesión)

| Método y ruta | Qué hace |
|---|---|
| `GET`, `PUT`, `DELETE /mi/cuenta` | Ver, crear o cambiar, y eliminar |
| `POST /mi/citas` | Guardar una cita; exige también el código de su enlace |
| `GET /mi/citas?pagina=` | Próximas e historial |
| `DELETE /mi/citas/{cita}` | Quitar del perfil; no cancela |
| `POST /mi/citas/{cita}/asistencia`, `/cancelacion`, `/calificacion` | Las acciones del enlace |
| `GET /mi/barberias` | Resumen por barbería |
| `PUT`, `DELETE /mi/barberias/{id}/favorita` | Marcar o quitar |

- El código viaja en una cabecera y no se registra, como hoy.
- Las acciones reutilizan los casos de uso del enlace: una sola regla de plazo y de calificación.
- Los cambios llevan `Idempotency-Key`. Las rutas tienen límite de frecuencia.
- Una cita ajena o inexistente responde `cita_no_encontrada`. Guardar una que ya es de otra cuenta responde `cita_de_otra_cuenta` (409).

## 9. Web y app instalada

- Rutas bajo `/mi`, con su propio inicio de sesión, separado de `/entrar` (equipo).
- Un manifiesto propio para el cliente con `start_url` en `/mi`.
- Revisión a 360 px, en claro y oscuro, con la marca de parce-flow.

## 10. Privacidad

parce-flow pasa a ser responsable de los datos de la cuenta; cada barbería sigue siéndolo de sus citas. Hay que actualizar `/privacidad` y `/terminos` y subir su versión. Lo debe revisar un abogado.

## 11. Pruebas

- Una cuenta no ve ni cambia citas de otra, ni por la API ni por la base de datos.
- Una barbería no puede saber qué clientes tienen cuenta.
- No se guarda una cita sin código válido.
- Quien entra como cliente no accede al panel.
- Después de eliminar la cuenta no queda nada en las tres tablas y las citas siguen en la agenda.
- Anonimizar quita la cita del perfil.
- Reservar sin cuenta funciona como hoy.
- A mano: instalar en Android y en iPhone y comprobar que abre en el perfil.

## 12. Entrega

1. Entrar, guardar citas, próximas, historial y eliminar la cuenta.
2. Mis barberías, favoritas, «Reservar de nuevo» y la app instalada.

## 13. Fuera de este spec

Fidelidad y cumpleaños (spec 17), recordatorios y promociones ([spec 18](2026-12-31-18-recordatorios-notas.md)), mapa de barberías (3.0), perfil sin conexión y nota privada por cita.
