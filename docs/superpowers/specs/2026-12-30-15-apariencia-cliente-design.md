# Spec 15: apariencia de las páginas del cliente

Fecha: 2026-12-30. Diseño aprobado por el usuario en la conversación; pendiente de su revisión por escrito.

Cambia los specs [13](2026-12-30-13-pagina-barberia-design.md) (franja, muestras y color libre, que §7 dejaba fuera) y [14](2026-12-30-14-rediseno-panel-design.md) (logo en la agenda y franja en las páginas del cliente).

## 1. Requisitos

- **RF-41** La marca de parce-flow se ve en las páginas del cliente y en la agenda.
- **RF-42** El dueño puede poner su propio color de fondo en las páginas de sus clientes, y el texto se sigue leyendo.

## 2. Marca y franja

- Reserva, página del barbero, cita y privacidad llevan al pie «Reservas con» y el logo de parce-flow, pequeño. Arriba sigue la marca de la barbería. No es un enlace.
- La agenda vuelve a llevar el encabezado con el logo y el control de tema, como el resto del panel.
- La franja de colores se quita de todas las páginas del cliente.
- En «Mi página», cada paleta muestra su nombre y un recuadro de su color de acento, sin rayas.

## 3. Color de fondo

En «Mi página», solo el dueño, **«Fondo de tu página»**:

| Opción | Qué ve el cliente |
|---|---|
| Claro y oscuro (predeterminada) | Como hoy: elige el cliente |
| Mi color | El color del dueño, sin botón de claro y oscuro |

El color se elige con el selector del navegador. La paleta sigue eligiendo el color de los botones.

Aplica a la reserva, la página del barbero y la cita. El panel, el acceso, la administración y privacidad no cambian. El claro u oscuro del panel sigue siendo de cada persona en su dispositivo; no hay color propio por persona.

### Colores derivados

Se calculan en el navegador a partir del fondo, en una función sin efectos:

| Token | Regla |
|---|---|
| Texto | Negro o blanco, el de mayor contraste con el fondo (siempre llega a 4,5 : 1) |
| Superficies | El fondo mezclado hacia el texto si sigue dando 4,5 : 1; si no, hacia el lado contrario |
| Bordes | El fondo mezclado hacia el texto |
| Texto suave, correcto, aviso y error | Su color habitual o atenuado si llega a 4,5 : 1 sobre el fondo y las superficies; si no, el del texto |
| Acento | El de la paleta (versión clara u oscura según el texto) si llega a 4,5 : 1; si no, el del texto |
| Sobre el acento | El que corresponda al acento elegido, con 4,5 : 1 |

El navegador usa el tema claro u oscuro que corresponda al texto calculado. Al salir de la página, vuelven los colores y el tema de la persona.

## 4. Datos y API

- Columna `fondo` en `barberia`: `text` nulo o `#rrggbb`, con `CHECK` y permisos por columna para los roles de la API y público. Nulo significa claro y oscuro.
- `GET` y `PATCH /v1/barberias/{id}/pagina` suman `fondo`. Un valor con otro formato responde `dato_no_valido`.
- `GET /v1/publico/barberias/{slug}`, la página del barbero y `GET /v1/publico/cita` entregan `fondo`.
- El cambio queda en la auditoría, como los demás de «Mi página».

## 5. Pruebas

- Con una rejilla de fondos, incluidos tonos medios, y las ocho paletas, todos los pares de texto y fondo llegan a 4,5 : 1.
- Se rechaza un color mal formado y un barbero no lo cambia.
- Sin color propio, las páginas del cliente conservan el claro y oscuro.
- Al salir de una página con color propio, el panel vuelve a su tema.
- Las páginas del cliente muestran el pie y no la franja; la agenda muestra el logo.
- Revisión a 360 px.

## 6. Fuera de este spec

Color libre en el panel o por persona, color libre del acento, imagen de fondo y degradados.
