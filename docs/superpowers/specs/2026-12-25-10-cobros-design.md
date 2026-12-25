# Spec 10: Cobro de suscripciones (preliminar)

**Fecha:** 2026-12-25 · **Estado:** borrador para revisión. Se construye después del MVP.

## 1. Objetivo

El dueño paga **40.000 COP al mes por barbería**. El cobro, la activación y la suspensión ocurren solos, sin aprobaciones manuales.

## Fases

| Fase | Cómo se cobra | Activación |
|---|---|---|
| 1. Inicio | Transferencia a una cuenta bancaria | El superadministrador registra el pago (RF-25) |
| 2. Pruebas | Wompi en sandbox, sin dinero real | Automática |
| 3. Automático | Wompi en producción, con el titular ya definido (posible SAS) | Automática |

La factura y los estados de la suscripción son los mismos en las tres fases; solo cambia quién confirma el pago. El objetivo sin aprobaciones manuales corresponde a la fase 3.

## 2. Wompi o Mercado Pago

| Criterio | Wompi | Mercado Pago (suscripciones en Colombia) |
|---|---|---|
| Quién programa el cobro mensual | parce-flow | Mercado Pago, con reintentos |
| Medios para cobro automático | Tarjeta, Nequi, Daviplata y botón Bancolombia | Tarjeta de crédito y saldo de Mercado Pago |
| Trabajo de desarrollo | Mayor | Menor |

**Decisión: Wompi**, porque admite Nequi y no depende de que el barbero tenga tarjeta de crédito. Queda detrás del puerto `PasarelaDePago`, así que se puede sumar Mercado Pago sin tocar las reglas.

Quien no quiera cobro automático paga cada mes con un enlace; el webhook lo aplica igual de automático.

Prueba gratis de **7 días** y **5 días** de gracia tras un cobro fallido.

## 3. Modelo

```mermaid
erDiagram
  BARBERIA ||--|| SUSCRIPCION : tiene
  PLAN ||--o{ SUSCRIPCION : define
  SUSCRIPCION ||--o{ FACTURA : genera
  SUSCRIPCION ||--o| METODO_PAGO : usa
  FACTURA ||--o{ INTENTO_PAGO : recibe
  INTENTO_PAGO ||--o{ EVENTO_PASARELA : notifica
```

De un método de pago solo se guarda el identificador que entrega la pasarela. Los datos de la tarjeta nunca pasan por nuestros servidores.

## 4. Flujo del cobro

```mermaid
sequenceDiagram
  participant T as Tarea diaria
  participant A as API
  participant D as PostgreSQL
  participant W as Wompi
  T->>A: cobrar lo que vence hoy
  A->>D: crea factura e intento con referencia única
  A->>W: crea la transacción
  W-->>A: PENDING
  W->>A: webhook transaction.updated
  A->>A: verifica la firma
  A->>W: consulta la transacción
  W-->>A: estado, valor y referencia
  A->>D: registra evento, pago y estado en una sola transacción
  A-->>W: 200
```

## 5. Estados de la suscripción

```mermaid
stateDiagram-v2
  [*] --> Prueba
  Prueba --> Activa: primer pago aprobado
  Prueba --> Suspendida: termina sin pago
  Activa --> EnMora: cobro rechazado o vencido
  EnMora --> Activa: pago aprobado
  EnMora --> Suspendida: fin del periodo de gracia
  Suspendida --> Activa: pago aprobado
  Activa --> Cancelada: el dueño cancela
  Suspendida --> Cancelada
```

Suspendida por falta de pago: no recibe reservas nuevas, pero el dueño puede entrar, ver sus datos y pagar. No se borra nada. Es distinta de la suspensión del superadministrador (RF-02), que bloquea el acceso.

## 6. Reglas de seguridad y fiabilidad

1. **Firma:** SHA-256 de los campos que indique cada evento, su marca de tiempo y el secreto de eventos; se compara con `X-Event-Checksum`. Si no coincide, se descarta.
2. **No confiar en el cuerpo:** se consulta la transacción a Wompi y se validan valor, moneda, referencia y ambiente.
3. **Idempotencia:** un evento repetido no cambia nada; hay una sola factura por suscripción y periodo.
4. **Sin doble cobro:** no se reintenta mientras exista un intento pendiente.
5. **Conciliación diaria:** Wompi reintenta un evento solo 3 veces en 24 horas, así que una tarea consulta los pagos pendientes.
6. **Procesar antes de responder:** si algo falla se responde con error para que Wompi reintente.
7. **Consentimiento:** se guarda la evidencia de los dos tokens de aceptación de Wompi.
8. **Secretos:** fuera del repositorio, distintos en pruebas y producción.

## 7. Qué se prevé desde el MVP

- La barbería tiene un estado de servicio que las reservas respetan.
- El módulo `facturacion` queda separado; la agenda solo pregunta si la barbería puede recibir reservas.

## 8. Por definir

- Número de reintentos de cobro.
- Si los 40.000 incluyen IVA.
- Facturación electrónica DIAN por cada pago.
- Activación en Wompi como persona natural: RUT y cuenta bancaria del titular. Preguntar a soporte si el titular puede tener un comercio aparte del que ya usa y qué exige el cobro recurrente.
- Vender la suscripción solo en la web; revisar las reglas de las tiendas antes de publicar la app.

## Fuentes

- Wompi: [eventos](https://docs.wompi.co/docs/colombia/eventos/), [fuentes de pago](https://docs.wompi.co/docs/colombia/fuentes-de-pago/), [tokens de aceptación](https://docs.wompi.co/docs/colombia/tokens-de-aceptacion/)
- Mercado Pago: [suscripciones](https://www.mercadopago.com.co/developers/es/docs/subscriptions/landing), [medios por país](https://www.mercadopago.com.co/developers/es/docs/subscriptions/how-tos/payment-methods-by-country)
