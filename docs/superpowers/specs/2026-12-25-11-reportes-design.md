# Spec 11: Reportes para el dueño y el barbero (preliminar)

**Fecha:** 2026-12-25 · **Estado:** borrador para revisión. Se construye después del MVP.

## 1. Objetivo

Que el barbero sepa qué hacer con sus datos, no solo verlos.

## 2. Quién ve qué

El dueño ve toda su barbería. El barbero ve solo sus propias cifras.

## 3. Reportes

| Reporte | Pregunta que responde | Acción que sugiere |
|---|---|---|
| Ingresos por día, semana y mes | ¿Cómo voy frente al periodo anterior? | Revisar caídas |
| Por barbero y por servicio | ¿Qué y quién produce más? | Ajustar precios y turnos |
| Horas pico y huecos | ¿Cuándo sobra o falta agenda? | Promociones en horas vacías |
| Inasistencias | ¿Quién reserva y no llega? | Pedir confirmación |
| Clientes que no vuelven | ¿Quién dejó de venir según su frecuencia? | Escribirle por WhatsApp |

## 4. Cómo se calculan sin costo

- "Inteligentes" significa reglas y estadística sobre consultas SQL, sin servicios de IA de pago.
- Se calculan cuando alguien abre el reporte. Si una medición muestra lentitud, se agregan resúmenes diarios.
- El módulo `reportes` solo lee; no cambia datos de la agenda.

## 5. Qué se prevé desde el MVP

Cada cita guarda el precio cobrado, el barbero, el servicio, el estado y sus fechas, para que el historial sirva a los reportes desde el primer día.
