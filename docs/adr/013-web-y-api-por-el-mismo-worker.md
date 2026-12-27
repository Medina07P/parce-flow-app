# ADR 013: La web y la API salen por el mismo Worker

**Estado:** Aceptada · 2026-12-26

## Contexto

La arquitectura preveía la API en `api.parceflow.com`. La web ya llama a `/v1` en su propio dominio, la API no tiene CORS y el mapeo de dominios de Cloud Run es limitado.

## Decisión

Un Worker de Cloudflare sirve la web en `parceflow.com` y reenvía `/v1` a Cloud Run con un secreto compartido y la IP del cliente.

## Consecuencias

No hace falta CORS ni asignar dominio en Cloud Run. Las llamadas a la API cuentan en el límite gratuito de Workers (cerca de 100.000 al día). `api.parceflow.com` puede agregarse después sobre el mismo Worker, por ejemplo para la aplicación móvil.
