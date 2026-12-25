# ADR 002: Firebase para identidad y notificaciones

**Estado:** Aceptada · 2026-12-25

## Contexto

Construir autenticación propia agrega riesgo.

## Decisión

Firebase Authentication y Cloud Messaging; los roles viven en PostgreSQL.

## Consecuencias

Dependencia de un proveedor, aislada detrás de puertos.
