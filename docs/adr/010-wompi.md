# ADR 010: Wompi para el cobro de suscripciones

**Estado:** Aceptada · 2026-12-25

## Contexto

El cobro mensual debe ser automático y admitir los medios que usan los barberos.

## Decisión

Wompi, detrás del puerto `PasarelaDePago`.

## Consecuencias

parce-flow programa los cobros y maneja los rechazos. Se puede sumar otra pasarela sin cambiar las reglas.
