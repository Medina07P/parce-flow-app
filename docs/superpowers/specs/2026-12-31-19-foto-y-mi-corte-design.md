# Spec 19: foto de perfil y «Mi corte»

Diseño aprobado en conversación el 2026-12-31. Falta que el usuario revise este texto.
Amplía el spec 16 (cuenta del cliente) y va **después de su tanda 2**, sin frenar la
publicación de la versión actual.

## 1. Para qué

Que el cliente tenga razones para volver a su perfil: que el barbero sepa cómo le gusta el
corte sin que tenga que explicarlo, y que el perfil se sienta propio.

## 2. Lo que tiene el cliente en `/mi`

- **Foto de perfil**, opcional. Si entró con Google se le ofrece usar la que ya tiene; nunca
  se pone sola.
- **«Mi corte»:** hasta 3 fotos, propias o de referencia, y una nota de máximo 200
  caracteres. Junto a la nota: «No escribas datos de salud».
- **«Mostrar a mi barbería»:** interruptor encendido por defecto, con la explicación de quién
  lo ve y hasta cuándo, ahí mismo. Cubre la foto y «Mi corte».

Solo el cliente pone fotos.

## 3. Lo que ve la barbería

- En el detalle de la cita: la foto junto al nombre y, debajo, «Mi corte».
- Lo ven el barbero de esa cita y el dueño.
- Desde que se reserva hasta que termina el día de la cita. Una cita cancelada no lo muestra.
- Solo en citas guardadas en una cuenta (`cuenta_cita`). En las demás, la cita se ve como hoy.
- No hay descarga ni paso al portafolio. Una captura de pantalla no se puede impedir.
- Sin señal no se muestra y no se guarda en la copia del aparato.

## 4. Privacidad

- Las fotos **no se sirven por `/v1/fotos`**, que es pública: se guardan aparte y solo se
  entregan con sesión, al cliente dueño o a quien cumpla §3 en ese momento.
- Cada barbería ve solo lo de sus citas. La base lo hace cumplir, como en el spec 16.
- El cliente borra cualquier foto cuando quiera. Al eliminar la cuenta se borran los
  archivos, no solo las filas.
- Las fotos se reducen en el navegador antes de subir, como las demás, y sin los datos del
  archivo original (ubicación, fecha, equipo).
- Antes de publicar: política de datos y términos con versión nueva (qué se guarda, quién lo
  ve, y que las fotos de referencia de otras personas son responsabilidad de quien las sube).

## 5. Errores

- Archivo que no es imagen o demasiado grande: se dice cuál es el límite y no se sube.
- Cuarta foto: se pide quitar una.
- Sin conexión al subir: se avisa y la foto elegida no se pierde de la pantalla.
- Si la foto no carga en el panel, la cita se ve igual, sin ella.

## 6. Pruebas

- Quién puede leer cada foto: el cliente, el barbero de la cita, el dueño; otro barbero, otra
  barbería, sin sesión, interruptor apagado, cita cancelada y día ya pasado, no.
- `/v1/fotos` no entrega fotos de clientes.
- Eliminar la cuenta borra los archivos.
- Web: subir, quitar, el tope de 3, el interruptor y la cita sin cuenta. Tamaños de pantalla
  en `e2e/pantallas.spec.ts`.

## 7. Queda fuera

- Que el barbero tome la foto del corte terminado (opción aprobada para considerar después;
  necesita autorización del cliente por foto).
- Colores, avatares dibujados e insignias.
- Comentarios del barbero sobre las fotos.
