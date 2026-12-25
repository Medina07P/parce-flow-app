# ADR 009: Señal de cambios en Firestore

**Estado:** Propuesta · 2026-12-25

## Contexto

Consultar periódicamente mantiene la base despierta.

## Decisión

Firestore publica un número de versión por barbería; el panel consulta la API solo cuando cambia.

## Consecuencias

Una pieza más; la señal no lleva datos personales.
