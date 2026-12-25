# Costos, escalabilidad y margen

**Fecha:** 2026-12-25 · Estimaciones sin medir. Se revisan con una prueba de carga y con los datos del piloto.

## 1. El riesgo de la cuota gratuita

El plan gratuito de Neon da 100 CU-horas por proyecto al mes. Con el tamaño mínimo (0,25 CU) son 400 horas activas, unas 13 al día. Al agotarse, la base **se suspende** hasta el mes siguiente.

Consultar la agenda cada 20 segundos impide que la base duerma mientras haya un panel abierto. Con 12 horas diarias serían unas 90 CU-horas, sin margen para reservas nocturnas ni desarrollo.

### Solución propuesta (ADR 009)

1. La API guarda el cambio en PostgreSQL y actualiza en Firestore una señal sin datos personales (un número de versión por barbería).
2. El panel escucha la señal en tiempo real y solo entonces pide los datos a la API.
3. La base despierta solo cuando hay actividad real, y Cloud Run no mantiene conexiones abiertas.
4. Desarrollo va en un proyecto de Neon aparte, con su propia cuota.

La señal usa un identificador aleatorio que entrega la API, sin permiso para listar. Si falla, el panel actualiza al volver a primer plano y con un botón.

### Qué medir en el piloto

Horas activas de la base por día, CU-horas acumuladas, latencia tras inactividad y lecturas y escrituras en Firestore. Alerta al 70 % de cada cuota.

**Regla:** mientras haya menos de 28 clientes no se paga infraestructura. Se pasa al plan Launch de Neon, que no tiene cobro mínimo, si el consumo llega al 70 % de la cuota, aunque haya menos clientes.

Riesgo aceptado: si la cuota se agota, el servicio se detiene hasta el mes siguiente o hasta pasar al plan de pago.

### Cómo se sostiene en cero

| Pieza | Plan | Cuidado |
|---|---|---|
| Base de datos | Neon gratuito | Historial de solo 6 horas |
| Respaldos | Cloudflare R2, 10 GB gratis y sin costo de salida | Cifrados y con restauración probada ([ADR 011](adr/011-respaldos-r2.md)) |
| API | Cuota gratuita de Cloud Run | Pide tarjeta: fijar máximo de instancias y alerta de gasto; borrar imágenes viejas |
| Web | Cloudflare | Sitio estático |
| Identidad y señal | Firebase Spark | Vigilar lecturas y escrituras |
| Tareas y respaldos | Cuotas gratuitas de Cloud Scheduler y GitHub Actions | Por confirmar en el spec 06 |

Gastos que no se evitan: el dominio, la comisión de Wompi por cada cobro, US$25 para publicar en Google Play y US$99 al año para Apple (se puede aplazar). Lo contable y legal, al empezar a cobrar.

### Qué aprovechar de Cloudflare con el dominio

| Servicio | Uso en parce-flow | Límite gratuito |
|---|---|---|
| Archivos estáticos (Workers) | Publicar la web | Peticiones a archivos sin límite |
| DNS, SSL, CDN y protección DDoS | `parceflow.com` | Incluidos |
| Turnstile | Antiabuso en reservas | Verificaciones sin límite, hasta 20 widgets |
| R2 | Respaldos | 10 GB, 1 millón de escrituras y 10 millones de lecturas al mes |
| Email Routing | Recibir en `soporte@parceflow.com` y reenviar a un correo existente | Disponible en el plan gratuito |

Para enviar se usa [Resend](https://resend.com/pricing), gratis hasta 3.000 correos al mes y 100 al día ([ADR 012](adr/012-resend.md)): invitaciones, avisos de cobro y soporte. Las reglas de firewall y de límite de peticiones del plan gratuito se confirman en el spec 03.

## 2. Escalabilidad

| Aspecto | Situación |
|---|---|
| Cómputo de la base | Launch escala automáticamente hasta 16 CU |
| Conexiones | Hasta 10.000 agrupadas por cómputo; las migraciones usan conexión directa |
| Almacenamiento | Supuesto de 2 MB por barbería al mes: 1 GB equivale a unas 40 barberías durante un año |
| API | Sin estado; Cloud Run agrega instancias. Fijar un máximo para controlar el gasto |
| Datos | Índices que empiezan por `barberia_id` |
| Salida | PostgreSQL estándar: se puede migrar a otro proveedor |

Se recomienda Cloud Run en `us-east4` y Neon en AWS `us-east-1`, ambos en Virginia. Por confirmar disponibilidad y precio.

## 3. Costo de infraestructura

Neon Launch: US$0,106 por CU-hora y US$0,35 por GB al mes, sin mínimo. Un cómputo de 0,25 CU encendido todo el mes cuesta cerca de US$19.

| Barberías | Supuesto | US$ al mes | COP al mes | COP por barbería |
|---|---|---|---|---|
| 1 a 5 (piloto) | Cuotas gratuitas | 0 | 0 | 0 |
| 10 | Base mínima siempre activa | 20 | 67.700 | 6.800 |
| 50 | Más almacenamiento y API | 35 | 118.500 | 2.400 |
| 100 | 0,5 CU en promedio | 55 | 186.300 | 1.900 |
| 500 | 2 CU en promedio | 240 | 812.800 | 1.600 |

Tasa: 3.386,60 COP por dólar (TRM del 2026-12-25). Aparte: dominio, US$25 una vez por Google Play y US$99 al año por Apple.

## 4. Margen

Referencias de precio en Colombia, tomadas de páginas de los propios proveedores: desde unos 10.000 hasta más de 150.000 COP al mes; varios entre 20.000 y 60.000.

**Precio previsto:** 40.000 COP al mes por barbería. Comisión de Wompi (2,65 % + 700 + IVA): cerca de 2.100 COP. Con 100 barberías, cada una deja unos 36.000 COP, un **margen bruto cercano al 90 %**.

| Barberías | Ingreso | Comisiones | Infraestructura | Costos fijos (supuesto) | Resultado |
|---|---|---|---|---|---|
| 10 | 400.000 | 20.900 | 67.700 | 1.000.000 | −688.600 |
| 50 | 2.000.000 | 104.700 | 118.500 | 1.000.000 | 776.800 |
| 100 | 4.000.000 | 209.400 | 186.300 | 1.000.000 | 2.604.300 |
| 500 | 20.000.000 | 1.047.200 | 812.800 | 1.000.000 | 17.140.000 |

Con esos supuestos el equilibrio está cerca de **28 barberías**.

El millón de costos fijos (contabilidad, facturación, herramientas) es un valor supuesto, no una cotización. No se incluyen impuestos, ventas, publicidad ni sueldos de soporte, que a 500 barberías serían el costo principal.

**Lo que puede dañar el margen:** enviar WhatsApp o SMS automáticos (se cobran por mensaje). Hoy el diseño usa enlaces `wa.me`, sin costo.

**Por confirmar:** si el servicio queda excluido de IVA por ser computación en la nube, y los precios de cada proveedor antes de lanzar.

## Fuentes

- [Precios de Neon](https://neon.com/pricing) y [planes](https://neon.com/docs/introduction/plans)
- [Precios de Cloud Run](https://cloud.google.com/run/pricing)
- Competencia: [Citalia](https://citalia.co/), [CERG Suite](https://www.cergsuite.com/), [Appunto](https://appunto.com.co/), [Zafirox](https://zafirox.com.co/)
- [Comisiones de pasarelas](https://dardo.studio/es/blog/pasarelas-de-pago-colombia/) (secundaria)
- [TRM del 25 de diciembre](https://www.teleantioquia.co/noticias/dolar-hoy-en-colombia-trm-del-25-de-diciembre-635983)
