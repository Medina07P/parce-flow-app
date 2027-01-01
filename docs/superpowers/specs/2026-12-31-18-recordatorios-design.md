# Spec 18: recordatorios para volver

**Fecha:** 2026-12-31 · **Estado:** diseño aprobado en conversación; falta que el usuario revise este texto. Tercera parte de la versión 2.0.

Amplía los specs [07c](2026-12-26-07c-reservas-design.md) (reserva), [07f](2026-12-26-07f-perfil-barbero-enlace-cita-design.md) (enlace de la cita), [08a](2026-12-26-08a-clientes-design.md) (clientes), [12c](2026-12-30-12c-notificaciones-design.md) (avisos), [16](2026-12-31-16-cuenta-cliente-design.md) (cuenta) y [17](2026-12-31-17-fidelidad-design.md) (avisos de premios y horario de envío).

## 1. Requisitos

- **RF-61** El cliente autoriza que una barbería le recuerde volver, y puede apagarlo o fijar cada cuánto.
- **RF-62** El sistema calcula cuándo le toca y le envía un aviso push.
- **RF-63** El dueño ve a quién invitar y le escribe por WhatsApp.
- **RF-64** El dueño puede apagar los recordatorios de un cliente que lo pide, y encender o apagar los de su barbería.

## 2. Decisiones

| Decisión | Motivo |
|---|---|
| Push automático y lista para escribir por WhatsApp a mano | Llega a más clientes sin pagar mensajería |
| Solo el cliente lo activa; el dueño solo puede apagarlo | La ley pide autorización explícita y así la prueba es clara |
| El push no exige cuenta | Funciona como el aviso de premios, por el celular donde se aceptó |
| El dueño no configura reglas ni textos | Nada que configurar mal, y ningún texto que suene a cobro |

## 3. Permiso

- Casilla sin marcar al reservar: «Avísame cuando me toque volver», con la ayuda «La barbería puede escribirte por notificación o WhatsApp».
- Interruptor en el enlace de la cita y, con cuenta, en `/mi` (en las barberías donde tiene una cita guardada).
- Vale para esa barbería y se guarda en la ficha del cliente.
- Al encenderlo se pide permiso de notificaciones. Si no lo da, la autorización queda y solo aplica la lista.
- Dejar la casilla sin marcar en otra reserva no apaga un permiso anterior.
- En los mismos sitios puede fijar la frecuencia, de 1 a 8 semanas, o dejarla en automático.
- Queda registrado quién cambió el permiso (cliente o un miembro) y cuándo.

## 4. Cuándo le toca

- **Visita:** cita pasada que no está cancelada ni marcada «No asistió». Dos visitas con menos de 7 días entre sí cuentan como una.
- **Intervalo:** la frecuencia que eligió. Si no eligió, la mediana de sus últimos 6 intervalos, con al menos 3 visitas; con menos no hay recordatorio.
- **Fecha:** última visita más el intervalo. Con una cita futura no hay recordatorio.

Ejemplo: intervalos de 14, 16, 15 y 40 días dan una mediana de 15,5; se redondea al entero de abajo, 15.

## 5. Push

| Aviso | Sale |
|---|---|
| Primero | Un día antes de la fecha |
| Segundo | Al doble del intervalo, si no ha reservado |

- Después del segundo no sale nada hasta que vuelva.
- Sale a las 10:00, hora de Colombia. Si ese día es domingo o festivo, pasa al siguiente día permitido.
- Texto: «{barbería}: ¿agendamos tu próximo corte?». No lleva datos personales.
- Al tocarlo abre la reserva con el barbero y el servicio de la cita del enlace ya elegidos; si alguno ya no está activo, queda sin elegir.

## 6. «Por invitar»

Lista del panel, solo para el dueño. Muestra a quienes autorizaron, no tienen cita futura y cuya fecha ya llegó o llega mañana. Salen de la lista 7 días después de cumplir el doble de su intervalo.

Cada cliente muestra su nombre, la última visita y cada cuánto va, con dos acciones:

- **Escribir:** abre WhatsApp con el texto fijo y anota el envío.

  > Hola, {nombre}. Te saludamos de {barbería}. Ya casi es momento de tu próximo corte y nos gustaría atenderte. Elige la hora que mejor te quede: {enlace de la barbería}
  >
  > Si prefieres no recibir estos mensajes, puedes desactivarlos aquí: {enlace de la última cita}

- **Quitar recordatorios:** apaga el permiso, cuando el cliente lo pide. Pide confirmación.

El interruptor de la barbería está en esa misma pantalla y viene encendido. Apagado, no sale ningún push, la lista queda vacía y no se ofrece la casilla; las autorizaciones se conservan.

Arriba, una línea con los avisos del mes y cuántos reservaron en los 3 días siguientes.

## 7. Ley 2300 de 2023

- Push y WhatsApp solo de lunes a viernes de 7:00 a 19:00 y sábados de 8:00 a 15:00; nunca domingos ni festivos. Fuera de ese horario el botón «Escribir» está bloqueado y lo explica.
- Un solo canal cada 7 días: tras un push el botón queda bloqueado, y tras escribir por WhatsApp el push de esa semana no sale.
- No hay tope sumando todas las barberías. Lo debe confirmar un abogado, junto con la lectura del art. 5.

## 8. Datos

| Tabla | Cambio |
|---|---|
| `barberia` | Recordatorios encendidos |
| `cliente` | Aceptó, frecuencia en semanas, quién lo cambió y cuándo |
| `suscripcion_aviso` | Marca `volver`; se conserva hasta un año, como la de premios |
| `envio_volver` (nueva) | Ficha, canal, última visita del ciclo, número (1 o 2) y fecha |

- La clave de `envio_volver` (ficha, canal, última visita, número) impide repetir un envío.
- Cada barbería ve solo sus clientes (RLS). Anonimizar la ficha borra el permiso, las suscripciones y los envíos.

## 9. Arquitectura

- El cálculo de la fecha y del horario permitido va en `domain`, sin base de datos; usa el calendario de festivos del spec 17.
- Una tarea de Cloud Tasks por cliente, por la misma ruta interna de los recordatorios. Se programa al reservar o al cambiar el permiso o la frecuencia. Al ejecutarse vuelve a calcular y envía, reprograma o descarta. Con más de 29 días, se reprograma por tramos, como hoy.
- Se descartó una tarea diaria con Cloud Scheduler: suma infraestructura y una consulta que cruza barberías por encima del RLS.

## 10. Privacidad y riesgo

- `/privacidad` y `/terminos` deben informar que se analiza la frecuencia de visitas, y subir su versión.
- El celular no se verifica: alguien puede reservar con un número ajeno, marcar la casilla y hacer que ese número salga en «Por invitar». El envío por WhatsApp es manual y el mensaje explica cómo desactivarlo, pero no lo impide.

## 11. Pruebas

- Mediana, visitas a menos de 7 días, frecuencia elegida, domingos, festivos y máximo de dos avisos.
- No sale nada sin permiso, con cita futura o con el interruptor apagado.
- Ejecutar la tarea dos veces envía un solo aviso.
- Una barbería no ve clientes de otra, y el barbero no ve la lista.
- Anonimizar no deja permiso, suscripciones ni envíos.
- A mano: el aviso en Android y en un iPhone instalado, y el mensaje de WhatsApp desde el celular.

## 12. Entrega

1. Permiso, cálculo y push.
2. «Por invitar», WhatsApp, interruptor de la barbería y medición.

## 13. Fuera de este spec

Promociones y descuentos por push, SMS y WhatsApp automático, «Posponer», clientes irregulares y frecuencia por servicio. Un celular compartido mezcla dos frecuencias; se acepta por ahora.
