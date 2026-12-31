# ADR 011: Respaldos en Cloudflare R2

**Estado:** Aceptada · 2026-12-25

## Contexto

El plan gratuito de Neon solo guarda 6 horas de historial y el dominio ya está en Cloudflare.

## Decisión

Una tarea diaria en GitHub Actions saca la copia con `pg_dump`, la cifra y la sube a un bucket privado de R2. Se conservan 30 copias diarias y 12 mensuales.

## Consecuencias

La clave para descifrar se guarda fuera de GitHub y de Cloudflare. La restauración se prueba cada mes. Si la base crece, se ajusta la retención para no pasar los 10 GB gratuitos.
