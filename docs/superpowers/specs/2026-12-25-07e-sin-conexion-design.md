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

## Por definir en su ciclo

- Cuántos días de agenda se guardan en el dispositivo.
- Qué pasa con lo pendiente al cerrar sesión, y cómo se protegen los datos de clientes guardados en el celular.
- Cómo se resuelve un cambio a la misma cita hecho desde dos dispositivos.

## Aspecto

El [prototipo de 07a](../../prototipos/07a/index.html) muestra la vista previa: «agenda sin conexión» y «hora ya tomada».
