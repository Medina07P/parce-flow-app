# Spec 28: registrar los errores del navegador

Origen: si la aplicación falla en el celular de alguien, solo se sabe si esa persona avisa.

## 1. Decisiones

- Los errores se ven en «Administración», sin servicios externos.
- El superadministrador recibe un aviso push cuando aparece un error nuevo.

## 2. Qué se anota

Los fallos inesperados: los que llegan a «Algo falló» ([spec 26](2027-01-01-26-paginas-error-design.md)),
los errores no atrapados y las promesas rechazadas. No se anotan las respuestas normales de la
API (hora ocupada, celular repetido) ni los cortes de internet.

## 3. Qué se guarda

| Dato | Detalle |
|---|---|
| Mensaje y traza | Recortados |
| Pantalla | El patrón de la ruta (`/b/:slug/panel`), nunca la dirección: el enlace de una cita lleva su código |
| Versión | La de la aplicación publicada |
| Equipo | Sistema y navegador («Android, Chrome») |

Los correos y los números largos se tachan en el navegador y de nuevo en el servidor. No se
guardan usuario, barbería ni IP.

## 4. Qué ve el superadministrador

Una sección «Errores»: agrupados por mensaje, pantalla y versión, con cuántas veces pasó, la
primera y la última, del más reciente al más antiguo. «Resuelto» lo quita; si vuelve a pasar,
reaparece.

El aviso push sale solo por un error que no estaba en la lista, y como máximo uno por hora.

## 5. Límites

La ruta que recibe los errores es pública, porque el cliente no tiene sesión.

- Tope de envíos por IP con el limitador que ya existe. La IP no se guarda.
- Cada navegador manda un mismo error una sola vez, y 10 como máximo hasta que se recargue.
- Como mucho 200 errores distintos; se borran a los 30 días sin repetirse.
- Si el envío falla, se descarta: no se reintenta ni se encola.

## 6. Cómo se construye

- Ruta pública para anotar, y rutas del superadministrador para ver y resolver.
- Migración: una tabla nueva. La versión anterior de la API no la usa.
- Cambia el contrato de la API: actualizarlo y regenerar los tipos de `web/`.

## 7. Pruebas

- El mismo error dos veces queda agrupado.
- Correos y números largos quedan tachados.
- Solo el superadministrador ve y resuelve la lista.
- Pasado el tope no se guardan más.
- El aviso sale con un error nuevo y no con una repetición.
- La sección entra en `e2e/pantallas.spec.ts`.

## 8. Fuera de alcance

Gráficas y medición de rendimiento.
