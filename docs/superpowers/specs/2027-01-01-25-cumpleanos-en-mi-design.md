# Spec 25: el cumpleaños desde la cuenta del cliente

Origen: el cliente solo puede anotar su cumpleaños mientras reserva
([spec 17](2026-12-31-17-fidelidad-design.md) §5 y §6). En `/mi` no tiene dónde.

## 1. Qué ve el cliente

- Un solo campo de día y mes, sin año y opcional, en «Mi cuenta».
- Aparece solo si al menos una de «Mis barberías» tiene activada la cortesía de cumpleaños.
- Dice qué barberías son, qué regalo da cada una y que hay que anotarlo al menos 7 días antes.
- Avisa que, si una barbería ya tenía una fecha, vale la de ella y solo su equipo la corrige.

## 2. A dónde va la fecha

- Se guarda en la cuenta, con el momento en que se anotó.
- Al guardarla se copia a la ficha del cliente en cada una de sus barberías con cortesía activa que
  todavía no tenga fecha.
- Si después se guarda una cita de otra barbería con cortesía, se copia también allí, con la misma
  condición.
- Nunca reemplaza la fecha de una ficha. Cambiar o borrar la de la cuenta no toca las fichas que ya
  la tienen.
- La regla de los 7 días cuenta desde que el cliente la anotó en su cuenta, no desde la copia.

## 3. Datos y privacidad

- Migración nueva; debe funcionar también con la versión anterior de la API.
- `/privacidad` informa que el cumpleaños se guarda además en la cuenta, y sube su versión.
- Eliminar la cuenta borra la fecha de la cuenta. Las fichas conservan la suya, como el resto de los
  datos de las reservas.
- La pantalla no muestra la fecha que tenga una ficha.

## 4. Pruebas

- El campo no aparece sin barberías con cortesía.
- Se copia solo a fichas sin fecha y con cortesía activa; no reemplaza.
- La cita guardada después recibe la fecha.
- La regla de los 7 días con la fecha de la cuenta.
- Una cuenta no toca fichas que no son suyas.
- `e2e/pantallas.spec.ts` con el campo visible.

## 5. Fuera de alcance

- Un cumpleaños distinto por barbería.
- Que el cliente corrija la fecha de una ficha.
- Avisos de cumpleaños.
