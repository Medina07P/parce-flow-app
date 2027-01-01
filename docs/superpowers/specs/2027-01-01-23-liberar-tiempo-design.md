# Spec 23: liberar el tiempo al terminar antes

Origen: un barbero que prueba la app preguntó qué pasa si un servicio de 30 minutos termina a los
15 y quiere anotar a otro cliente en ese instante. Hoy no puede: la cita atendida sigue ocupando
su horario completo.

## 1. Decisiones

- «Atendida» y «No asistió» liberan el tiempo que sobró. No hay botón ni pregunta nueva.
- El tiempo liberado es solo para el equipo. En la reserva en línea la cita sigue ocupando el
  horario acordado.
- Ninguna otra cita se mueve. No se permiten citas encimadas.

## 2. Reglas

Al pasar una cita a «Atendida» o a «No asistió», el nuevo fin es la hora del toque, redondeada hacia abajo de 5 en
5 (igual que la opción «Ahora»), con dos límites:

- nunca antes del inicio más 5 minutos;
- nunca después del inicio más la duración acordada.

Ejemplo: cita de 10:00 a 10:30, tocada a las 10:17, queda de 10:00 a 10:15. Con otra cita a las
10:30, en el hueco solo cabe un servicio de hasta 15 minutos. Si el cliente no llega y se marca
«No asistió» a las 10:10, queda libre desde las 10:10.

El servicio, la duración acordada, el precio, la caja, las comisiones y los sellos no cambian.
La inasistencia se sigue contando igual.

## 3. Deshacer

Al quitar «Atendida» o «No asistió», la cita recupera su duración acordada. Si ya hay otra cita en ese rato, el
cambio se rechaza con «franja ocupada» y se explica que primero hay que mover la otra.

## 4. Sin conexión

El pedido de cambio de estado lleva un dato opcional: cuántos minutos hace del toque. Así no
depende del reloj ni de la zona del celular, y no puede quedar en el futuro. Si el dato no llega
(el toque fue con señal, o es una pantalla anterior), cuenta la hora en que llega el pedido.

## 5. Cómo se construye

- Sin migración: se recorta el fin de `cita.periodo`. La restricción `cita_sin_cruce` no cambia.
- La regla del nuevo fin es una función pura en `domain`.
- La agenda recibe, además de `duracion_min`, los minutos que la cita ocupa de verdad. La pantalla
  usa ese dato para la hora de fin, los huecos y el aviso de cruce. El hueco que sale de terminar
  antes se muestra desde 10 minutos; los demás, desde 20. Una copia guardada sin el dato
  usa `duracion_min`.
- La disponibilidad en línea calcula el fin de una cita atendida o sin asistencia con la duración acordada, no con
  el fin recortado.
- Cambia el contrato de la API: actualizarlo y regenerar los tipos de `web/`.

Una versión anterior de la API funciona con los datos nuevos: ve el hueco como libre.

## 6. Pruebas

- Dominio, para los dos estados: antes del fin, después del fin, recién empezada y redondeo.
- Base de datos: anotar en el hueco, cruce con la siguiente, deshacer con y sin cita encima.
- Reserva en línea: el hueco liberado no se ofrece.
- Web: la agenda muestra el fin real y el hueco; el envío sin conexión dice cuánto hace del toque.
- `e2e/pantallas.spec.ts`, porque cambia la agenda.

## 7. Fuera de alcance

- Ofrecer en línea el tiempo liberado.
- Empezar una cita antes de su hora.
