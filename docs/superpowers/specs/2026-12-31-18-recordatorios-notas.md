# Spec 18 (notas preliminares): recordatorios para volver

**Fecha:** 2026-12-31 · **Estado:** idea del usuario con análisis propuesto. Sin aprobar. Es la tercera parte de la versión 2.0.

## 1. Idea

Pedida por el usuario: con 2, 3 o más visitas, saber cada cuánto va cada cliente y recordarle que le toca. Ejemplo: se corta cada 15 días, van 14 y no ha agendado. Sin ser invasivos, para que la experiencia sea buena y use la aplicación.

Versión 2.0, en orden: 16 cuenta del cliente, 17 fidelidad y cumpleaños, 18 recordatorios y promociones.

## 2. Cómo calcular la frecuencia

| Opción | Cómo funciona | Valoración |
|---|---|---|
| **A. Mediana de sus intervalos** (recomendada) | Días entre visitas; se usa la mediana de los últimos 6 | Se entiende, se prueba fácil, no cuesta y un viaje largo casi no la mueve |
| B. Modelo estadístico o aprendizaje automático | Aprende de todos los clientes | No hay datos todavía y es difícil explicar por qué avisó |
| C. El cliente elige | «Recuérdame cada 15 días» | Sirve desde la primera visita |

Se propone A, y C como preferencia que manda sobre el cálculo.

## 3. Reglas propuestas (A)

- **Visita:** cita atendida. Dos citas el mismo día cuentan una. Los intervalos de menos de 7 días no cuentan (retoques o citas de otra persona con el mismo celular).
- **Confianza según las visitas:**

| Visitas | Qué pasa |
|---|---|
| 1 | Nada automático; solo si el cliente elige una frecuencia |
| 2 | Sugerencia dentro de la app, sin aviso push |
| 3 o más y regulares | Aviso push |
| 3 o más e irregulares | Solo sugerencia dentro de la app |

- **Regular:** la mitad o más de los intervalos se aleja de la mediana menos de un 35 %. El número se ajusta con datos reales.
- **Momento:** un día antes de cumplir su intervalo (15 días: al día 14), si no tiene cita futura. A probar: 2 días antes, para que encuentre hora.

Ejemplo: visitas cada 14, 16, 15 y 40 días. Mediana: 15,5. El intervalo de 40 (un viaje) casi no cambia el resultado; con promedio habría dado 21.

## 4. Para no ser invasivos

- Apagado hasta que el cliente lo active, aparte del recordatorio de la cita.
- Un aviso por ciclo. Si no agenda, como mucho uno más al doble de su intervalo («hace un mes que no vienes»). Después, silencio hasta que vuelva.
- Dos ausencias seguidas con los avisos ignorados: se apagan y la app pregunta si los quiere de nuevo.
- Máximo uno por semana por barbería y uno por día sumando todas.
- «Posponer», «cambiar cada cuánto» y «no avisarme» a un toque.

## 5. Experiencia del cliente

- El aviso abre la reserva ya llena: su barbero, su servicio y horas libres cercanas a su día y hora habituales. Reservar es confirmar.
- Tarjeta «Tu próximo corte» en su perfil. Funciona aunque no acepte avisos.
- Se puede unir con fidelidad (spec 17): «te faltan 2 cortes para el gratis».
- El texto suena a invitación, sin reproche ni urgencia falsa, y no muestra datos sensibles en la pantalla bloqueada (spec 12c §4).

## 6. Ley 2300 de 2023

Un «ya te toca» invita a comprar, así que se trata como mensaje comercial (criterio prudente; lo debe confirmar un abogado).

| Regla | Qué implica |
|---|---|
| Autorización explícita y baja fácil (art. 5, par. 2) | Permiso propio y apagado por defecto |
| Horarios del art. 3 (art. 5, par. 3) | Lunes a viernes de 7:00 a 19:00, sábados de 8:00 a 15:00; nunca domingos ni festivos |
| Frecuencia «en los mismos términos» (art. 5) | No más de una vez al día ni varios canales en la misma semana |

Si el día calculado es domingo o festivo, sale el día hábil anterior. Hace falta un calendario de festivos de Colombia. El recordatorio de una cita ya agendada es otra cosa (spec 12c) y no cambia.

Fuente: [Ley 2300 de 2023](https://normograma.mintic.gov.co/mintic/compilacion/docs/ley_2300_2023.htm). La lectura automática del art. 5 salió incompleta: confirmar el texto antes de aprobar.

## 7. Datos y arquitectura

- Depende de la cuenta del cliente (spec 16): la suscripción actual es por cita (`suscripcion_aviso.cita_id`) y se necesita una por cliente.
- Se calcula con SQL y reglas, sin servicios de IA de pago (igual que el spec 11).
- Una tarea programada diaria, porque Cloud Run corre con cero instancias mínimas. Repetirla no debe duplicar avisos.
- Canal: push web. En iPhone solo llega con la app instalada. Sin SMS ni WhatsApp automáticos.
- Cada barbería ve solo sus clientes (RLS). Al anonimizar o borrar la cuenta se borra todo.
- La política de `/privacidad` debe informar que se analiza la frecuencia de visitas.

## 8. Cómo saber si sirve

Medir por barbería: avisos enviados, citas reservadas en los 3 días siguientes, bajas y avisos ignorados. Si las bajas suben, se envía menos.

## 9. Por resolver al diseñarlo

- Si el equipo no marca la asistencia, faltan datos. ¿Cuentan las citas pasadas sin marcar?
- Un celular compartido (padre e hijo) mezcla dos frecuencias.
- ¿La frecuencia es por corte o también cambia según el servicio?
- ¿La barbería puede ajustar la anticipación o apagar los recordatorios?
- Con la cuenta del cliente, ¿quién es responsable de sus datos: cada barbería o parce-flow? Va en el spec 16.
