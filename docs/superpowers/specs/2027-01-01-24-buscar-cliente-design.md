# Spec 24: buscar un cliente al agendar

Origen: al anotar una cita, quien agenda tiene que volver a escribir nombre y celular de un cliente
que va siempre. La lista de clientes existe, pero no está conectada al formulario.

## 1. Quién busca y a quién encuentra

| Quién | Encuentra |
|---|---|
| Dueño | Todos los clientes de la barbería |
| Barbero con permiso de agendar y de ver celulares | Solo los clientes que han tenido cita con él |
| Los demás | No ven la búsqueda |

Es la misma regla de lectura que ya aplica la base de datos.

## 2. En «Nueva cita»

- Los campos de nombre y celular sugieren al escribir: desde 3 letras del nombre o 3 números del
  celular.
- Salen hasta 5 coincidencias, con nombre, apellido y celular, en filas de al menos 44 px.
- Al tocar una se llenan nombre, apellido, celular y la autorización, y la lista se cierra.
- Si después se cambia el celular, la autorización se desmarca.
- El aviso de inasistencias funciona igual que al escribir a mano.
- Sin coincidencias no se muestra nada y se sigue escribiendo.
- No aparece al reprogramar ni sin conexión. Si la búsqueda falla, no se muestra error.

## 3. La búsqueda

- Por nombre y apellido juntos, sin distinguir mayúsculas, tildes ni la `ñ` de la `n`; por cualquier parte del
  celular.
- Orden: primero los nombres en los que una palabra empieza por lo escrito; después, la visita más
  reciente.
- El pedido es un `POST` con lo escrito en el cuerpo, para que nombres y celulares no queden en las
  direcciones que se registran.

## 4. Velocidad

- La consulta recorre solo los clientes de una barbería, por el índice `(barberia_id, celular)`, y
  la última visita sale del índice `cita_cliente`.
- La pantalla espera 300 ms sin escribir antes de pedir, y descarta las respuestas de un texto que
  ya cambió.
- Una prueba carga 5.000 clientes en una barbería y exige que la búsqueda responda en menos de
  300 ms, como dueño y como barbero.
- Las pruebas con datos masivos corren solo en la base local y en la temporal del CI. Nunca en las
  bases de pruebas ni de producción en la nube, para no agotar el plan gratis.
- Un índice de texto (`pg_trgm`) queda fuera: la seguridad por filas impide usarlo con estas
  condiciones. Si la prueba no cumple, se revisa el diseño antes de seguir.

## 5. Cómo se construye

- Sin migración.
- Una ruta nueva; cambia el contrato de la API.
- Pruebas: qué ve cada rol, tildes, orden, tope de 5, velocidad, llenado del formulario y
  `e2e/pantallas.spec.ts`.

## 6. Fuera de alcance

- Que un barbero encuentre clientes que nunca han pasado por él.
- Buscar sin conexión.
- Sugerir el servicio que suele pedir.
