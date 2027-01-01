# Investigación: qué más mejorar (2026-12-31)

**Estado:** propuestas sin decidir. Las pide el usuario al aprobar el [spec 20](specs/2026-12-31-20-registro-prueba-design.md).

**Qué tan firme es:** búsquedas en la web, casi todo en páginas de venta o comparativas hechas por proveedores. Los precios y las funciones de otros no se comprobaron uno por uno. No se preguntó a barberos.

## 1. Mercado en Colombia

| Producto | Gratis o prueba | Precio al mes, según el proveedor |
|---|---|---|
| [CERG Suite](https://www.cergsuite.com/) | 7 días | desde $22.000 |
| [Flowmi](https://flowmi.app/alternativas/mejores-softwares-para-barberias-colombia) | plan gratis y un mes de prueba | $45.000 y $89.000 |
| [BarberPro](https://www.agendatuturno.pro/) | gratis con 1 barbero | $49.000, hasta 5 barberos |
| [Zenova](https://www.zenovapp.com/software-para-barberias) | 5 días | desde $49.900 |
| [Xentriq](https://xentriq.app/barberias) | gratis: 1 profesional, 50 citas | desde USD 9,99 |
| parce-flow | 7 días | $40.000 por barbería |

- El precio está en el rango.
- Varios tienen un plan gratis permanente. Se decidió no tenerlo; conviene mirar cuántas pruebas terminan en pago.
- Varios ofrecen caja y comisiones por barbero.
- Sobre 7 o 14 días no hay evidencia firme ([ChartMogul](https://chartmogul.com/reports/saas-conversion-report/): lo más común son 14). Se mantienen 7 y se mide.

## 2. Lo que ya existe en parce-flow

Primeros pasos en el panel, enlace y QR, archivo de calendario, avisos push, mensajes de WhatsApp preparados, permisos, clientes, calificaciones y portafolio. El spec 20 reutiliza «Primeros pasos».

## 3. Huecos encontrados en el código

- Una cita tiene un solo servicio.
- El cliente puede cancelar, pero no cambiar la hora.
- No hay caja, comisiones, lista de espera ni analítica de uso.

## 4. Propuestas

### A. Dentro del spec 20 (pequeñas, ayudan a que la prueba termine en pago)

| Mejora | Qué resuelve |
|---|---|
| Arranque con servicios sugeridos (corte, barba, corte y barba) y horario de ejemplo, editables | Tener el enlace listo en minutos |
| Aviso al dueño dos días antes de que termine la prueba | Que no se entere cuando ya no le reservan |
| Embudo en «Administración»: registrada, lista, primera reserva, pidió premium, pagó | Saber dónde se quedan |
| Textos listos para compartir el enlace e instrucciones para ponerlo en Google e Instagram | Que lleguen reservas durante la prueba |

### B. Versión 2, porque se sienten desde el primer día

| Mejora | Costo aproximado |
|---|---|
| Cambiar la hora desde el enlace de la cita | Medio |
| Varios servicios en una cita | Alto: toca reservas, agenda, sin conexión y avisos |
| Inasistencias visibles en la ficha y al agendar | Bajo |

### C. Spec nuevo: caja y comisiones

Registrar el medio de pago al marcar atendida, cierre del día y liquidación por porcentaje de cada barbero. Es lo que más se repite en la competencia local y se junta bien con los reportes (spec 11). Las fuentes citan comisiones de 40 a 60 % ([ejemplo](https://www.cergsuite.com/blog/como-calcular-la-comision-de-un-barbero)).

### D. Más adelante

| Idea | Por qué esperar |
|---|---|
| Abono para reservar | Mueve plata de clientes: necesita pasarela, reembolsos y revisión legal |
| WhatsApp automático | El mensaje es barato según terceros, pero exige cuenta de Meta y plantillas; confirmar la [tarifa oficial](https://developers.facebook.com/docs/whatsapp/pricing) |
| Lista de espera y fila para quien llega sin cita | Falta saber si las barberías la piden |
| Botón «Reservar» de Google | El enlace propio en el [Perfil de Empresa](https://support.google.com/business/answer/6218037?hl=es) sirve ya; la integración completa es para proveedores aprobados |

## 5. No recomendado

Cobrar comisión por cliente traído: es la queja principal contra [Booksy](https://rezebra.es/guias/booksy-opiniones).

## 6. Cómo confirmarlo

Mostrar la aplicación a 3 a 5 barberos y preguntar qué les falta para pagar $40.000. Vale más que esta búsqueda.
