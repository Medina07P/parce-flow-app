# ADR 012: Resend para enviar correos

**Estado:** Aceptada · 2026-12-25

## Contexto

Cloudflare Email Routing recibe y reenvía, pero en el plan gratuito no envía a destinatarios sin verificar.

## Decisión

Resend para enviar, detrás del puerto `EnviadorDeCorreo`; Email Routing para recibir. El envío usa un subdominio propio con sus registros SPF y DKIM, para no chocar con la recepción.

## Consecuencias

El plan gratuito permite 3.000 correos al mes y 100 al día. Alcanza para invitaciones, avisos de cobro y soporte, no para confirmar cada cita. Resend trata datos personales, así que entra en la revisión del spec 03.
