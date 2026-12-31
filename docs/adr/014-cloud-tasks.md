# ADR 014: Cloud Tasks para los recordatorios

**Estado:** Aceptada · 2026-12-30

## Contexto

El recordatorio sale a una hora exacta y Cloud Run arranca desde cero. Una revisión periódica despertaría la base aunque no haya nada que enviar: cada 15 minutos todo el día serían unas 60 de las 100 CU-horas mensuales de Neon gratuito (estimación).

## Decisión

Una tarea de Cloud Tasks por cada cita con recordatorio activado, que llama a la API a la hora del envío.

## Consecuencias

La base solo despierta cuando hay algo que avisar. Suma un servicio que configurar en cada entorno. Cloud Tasks programa hasta 30 días adelante, así que las citas más lejanas se reprograman. Queda aislado detrás de un puerto.
