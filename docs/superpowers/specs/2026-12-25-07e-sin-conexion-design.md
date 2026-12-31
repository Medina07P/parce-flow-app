# 07e. Trabajar sin conexión

Aprobado el 2026-12-25. Depende de 07d (agenda). Su plan y su código vienen después de 07d.

## Objetivo

Si se va el internet o no hay datos, el dueño y el barbero siguen trabajando y lo que hagan se sube solo cuando vuelva la conexión.

## Reglas

| Quién | Sin conexión |
|---|---|
| Dueño y barbero | Ven la agenda guardada en el dispositivo. Pueden crear citas, marcarlas atendidas y cobrar |
| Cliente que reserva por enlace | No puede confirmar; conserva lo que escribió |

- Lo hecho sin conexión queda en una cola en el dispositivo y se muestra como «por subir».
- Al volver la conexión, la cola se envía en el orden en que se creó.
- El servidor decide. Una cita hecha sin conexión no está confirmada hasta que el servidor la acepta.
- Si la hora ya estaba tomada, la app lo muestra y deja elegir otra. Nada se borra ni se sobrescribe en silencio.
- Reenviar una misma operación no la duplica.

## Qué obliga desde ya

- 07c y 07d: cada operación que crea o cambia datos lleva un identificador generado en el dispositivo, y el servidor la acepta una sola vez.
- 10 (Cobros): un cobro hecho sin conexión sigue la misma regla.

## Decidido en su ciclo (2026-12-30)

- En el dispositivo se guardan hoy y los 7 días siguientes.
- Sin conexión se puede crear citas, marcar «atendida» y «no asistió», y deshacerlo. Confirmar, cancelar, reactivar y reprogramar piden señal. No hay un cobro aparte: «atendida» suma el valor a los ingresos.
- Si la misma cita se cambió desde dos dispositivos, gana el cambio que llegó primero al servidor; el otro se muestra y la persona decide.
- Al salir se borran los datos guardados. Si hay cambios por subir, se avisa cuántos se pierden y se puede volver.
- El servidor acepta una cita anotada sin conexión hasta 7 días después de su fecha.
- La copia vive en el almacenamiento del navegador, sin cifrar: la protegen el bloqueo del celular, el borrado al salir y el borrado al entrar otra cuenta. Si a un barbero le quitan un permiso, la copia se actualiza la siguiente vez que haya señal.

## Aspecto

El [prototipo de 07a](../../prototipos/07a/index.html) muestra la vista previa: «agenda sin conexión» y «hora ya tomada».
