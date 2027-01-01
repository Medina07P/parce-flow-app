# Spec 31: lista de espera

Origen: quien entra a reservar y ve el día lleno se va, y el cupo que después se libera queda
vacío.

## 1. Decisiones

- El cliente se anota desde la página de reservas y el equipo le avisa por WhatsApp.
- No hay aviso automático al cliente ni reserva automática.

## 2. Lo que ve el cliente

Si el día elegido no tiene cupo para su servicio y su barbero (o «cualquiera»), aparece
«Avísenme si se libera». Deja nombre y celular y acepta el tratamiento de datos, como al
reservar. Se le dice que la barbería le escribirá si hay cupo, sin garantía.

## 3. Lo que ve el equipo

En la agenda de ese día, «En espera (2)»: nombre, servicio, barbero pedido y los botones
«WhatsApp» y «Quitar», en orden de llegada.

| Quién | Qué ve |
|---|---|
| Dueño | Todos |
| Barbero | Los que lo pidieron a él o a «cualquiera»; el celular y «WhatsApp», solo con permiso de ver celulares |

Cuando un cliente cancela, el aviso que ya llega al equipo añade cuántos hay en espera.

## 4. Reglas

- Solo se anota en un día que se atiende y no tiene cupo; lo comprueba el servidor.
- La lista no aparta horas: el equipo reserva el cupo como cualquier cita.
- Un celular se anota una vez por día, en hasta 3 días por barbería.
- La entrada se borra al pasar el día, y también al anonimizar al cliente.
- La ruta es pública y lleva la misma protección contra abusos que la reserva.

## 5. Cómo se construye

- Una migración con una tabla nueva y sus políticas. La versión anterior de la API no la usa.
- Rutas para anotarse, ver y quitar. Cambia el contrato: actualizarlo y regenerar los tipos.
- `/privacidad` dice qué se guarda en la lista y por cuánto tiempo.

## 6. Pruebas

- No se anota si hay cupos ni en un día sin atención.
- El barbero no ve lo que no le toca, y nada cruza entre barberías.
- Se borra al pasar el día y al anonimizar.
- La reserva y la agenda con lista entran en `e2e/pantallas.spec.ts`.

## 7. Fuera de alcance

- Aviso automático al cliente: solo llegaría a quien acepta avisos.
- Pedir un rango de horas: alarga el formulario.
- Fila para quien llega sin cita: es el turno en el local, otro problema.
