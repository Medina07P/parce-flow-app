# Pendientes aplazados

Lo que se decidió dejar para después. Al aplazar algo, se anota aquí con su origen; al hacerlo, se quita.

## En espera de los minutos de GitHub Actions (anotado el 2026-12-30)

GitHub no inicia los trabajos («recent account payments have failed or your spending limit needs to be increased»), así que tampoco corre «Publicar». En orden:

| Pendiente | Detalle |
|---|---|
| Ver la causa | GitHub, Settings, Billing and licensing: minutos agotados (se renuevan con el ciclo) o un pago fallido (hay que corregirlo) |
| Volver a ejecutar «Publicar» | Y en el entorno de pruebas, comprobar la vista previa del enlace en WhatsApp (spec 12a) |
| Decidir cómo gastar menos minutos | Propuesta sin decidir: que las ramas no corran `ci.yml` al subirlas (queda manual) y solo corra al publicar |

## Siguiente sesión (anotado el 2026-12-27)

El entorno de pruebas ya está publicado; `/v1/salud` y la página responden. En orden:

| Pendiente | Detalle |
|---|---|
| Enviar correos desde la aplicación: clave de API de Resend como secreto y Resend en la política de `/privacidad` | Va con las invitaciones por correo. La recepción en `privacidad@parceflow.com` y `envios.parceflow.com` quedaron probados y verificados el 2026-12-30 |
| Que un abogado revise `/privacidad` y `/terminos`, y actualizar los datos del responsable si se crea la SAS (subiendo la versión) | El nombre, documento y dirección se publicaron el 2026-12-30 |
| Verificar pruebas, tanda 1 | Entrar con Google y con correo, sin avisos de CSP; superadministrador; dos barberías que no se vean entre sí |
| Verificar pruebas, tanda 2 | Reserva desde el celular con Turnstile; la cita llega sola a la agenda; foto que sigue tras publicar otra revisión; anonimizar y ver la marca en R2; registros de Cloud Run sin IP |
| Confirmar detalles de las cuentas | Regla `mensuales/` de R2 en 365 días (quedó en 368); presupuesto de 1 USD en Google Cloud; revisar un token de API de Cloudflare que no se reconoce |
| Producción | Firebase `parce-flow-prod`, Google Cloud, roles y base en Neon, secretos, variables `PROD_` y de respaldo, clave `age`; PR a `main` y etiqueta `v0.1.0` |
| Después de publicar | Vigilancia, respaldo a mano y ensayo de restauración (plan 06a, tarea 9) |

## Antes de producción (decidido el 2026-12-30)

Se lanza la aplicación completa, con un solo pull request cuando todo esté integrado. En orden:

| Pendiente | Origen |
|---|---|
| Recordatorio push y web instalable. En iPhone solo llega si el cliente instala la web: dejar WhatsApp como respaldo | Spec 12c: programadas las dos tandas (cliente y equipo). Pruebas y producción configuradas el 2026-12-30; falta la prueba real |
| Activar los avisos en cada entorno (cola, permisos y clave web): pasos en `docs/operacion/despliegue.md` | Spec 12c |
| Probar los avisos en Android y en un iPhone instalado: que el icono abra la cita, que llegue el aviso y que al tocarlo abra el enlace. Del equipo, con el dueño y con un barbero: que llegue la reserva y la cancelación, que el toque abra la agenda en ese día y que «Salir» deje de avisar. Comprobar que el service worker propio muestra los mensajes de datos y que la ruta de los recordatorios acepta la llamada de Cloud Tasks a través del Worker | Spec 12c |
| Probar sin conexión en un Android y en un iPhone instalado, con sesión real: abrir sin red, marcar la asistencia, anotar una cita, que suban al volver y que un choque de hora se pueda resolver. En Chrome del PC ya pasó el 2026-12-30, con la red simulada | Spec 07e: programado |
| Probar a mano el cambio de hora en el celular y el aviso «cambió la hora» al equipo, con el dueño y con el barbero anterior y el nuevo | Spec 21, tanda 2: programada |
| Probar a mano varios servicios en el celular: reservar, agendar, «Corte + 1 más», cambiar la hora y «Reservar de nuevo». Al publicar, la API va antes que la web | Spec 21, tanda 3: programada |
| Reportes inteligentes para el dueño y el barbero. El usuario pidió el 2026-12-30 tenerlos presentes; falta que confirme si entran antes de producción | Spec 11, en borrador |
| Prueba de carga con k6, pruebas en Safari, Firefox y Edge, extremo a extremo más allá de la reserva y accesibilidad automática | Spec 06 §6 |
| Prueba con un barbero y tres clientes, si aún no se hizo | Spec 05 §9 |
| Probar a mano las inasistencias con una cuenta de barbero con permiso de agendar: la badge en la agenda, la hoja y las solicitudes, y el aviso bajo el celular | Spec 21, tanda 1 |

## Versión 2, en orden (decidido el 2026-12-31)

| Pendiente | Origen |
|---|---|
| Registro propio, prueba de 7 días y «Pedir premium» | Spec 20 |
| Cambiar la hora desde el enlace de la cita, varios servicios en una cita e inasistencias visibles en la ficha y al agendar | [Investigación](2026-12-31-investigacion-mejoras.md) |
| Fidelidad y cumpleaños. Tandas 1 (programa, sellos y premio), 2 (lo que ve el cliente, push y WhatsApp) y 3 (cumpleaños) programadas y probadas en local. Sin probar: el push en Android e iPhone instalado, `/mi` con una cuenta de cliente, aplicar el premio con una cuenta de barbero, en celular (incluida la tanda 3), el cumpleaños con una cuenta de barbero y el descuento parcial en una cita de varios servicios. Que un abogado revise la política y la lectura de la Ley 2300. Quien aceptó avisos de premios no puede quitarlos desde el enlace cuando la cita ya pasó: solo bloqueando las notificaciones | [Spec 17](specs/2026-12-31-17-fidelidad-design.md) |
| Caja y comisiones por barbero. Tandas 1 y 2 programadas; la 2 (vales, gastos, pagos, anular y bloqueo de lo pagado) probada en Chrome con la cuenta del dueño. Sin probar en navegador: «Mi caja» y la caja con una cuenta de barbero, el celular real y el ancho de 360 px. Al publicar, la API va antes que la web. Conviene preguntar a 3 a 5 barberos | [Spec 22](specs/2026-12-31-22-caja-design.md) |
| Recordatorios para volver | Spec 18 programado (tandas 1 y 2). Falta a mano: push en Android y en iPhone instalado, y el mensaje de WhatsApp desde el celular. Usa la misma cola de tareas: publicar no pide configuración nueva |
| Abono para reservar, WhatsApp automático, lista de espera y botón «Reservar» de Google. El 2026-12-31 el usuario confirmó que el WhatsApp automático (API de Meta, con costo por mensaje) queda para después: en el spec 17 solo van los avisos gratis | Más adelante, sin fecha |

## Después del MVP

| Pendiente | Cuándo o con qué condición | Origen |
|---|---|---|
| Propinas, dos medios de pago en una cita, venta de productos e inventario, apertura y cierre formal de caja, alquiler de silla o sueldo fijo. Aplazado el 2026-12-31 | Si las barberías lo piden | Spec 22 §7 |
| Confirmar, cancelar y reprogramar sin conexión. Se dejó fuera el 2026-12-30 | Si en el piloto hace falta | Spec 07e |
| Anonimizar sola la ficha tras 24 meses sin citas, como tarea programada. Reutiliza el borrado manual de la historia 7 y debe alcanzar también las citas sin celular | Antes de que la primera ficha cumpla 24 meses; necesita producción. Decidido el 2026-12-26 | Spec 03 |
| Bonos prepagados, fidelidad, pedidos de cambio del barbero y accesos temporales | Spec 08 | Spec 01 §5 |
| Aplicación móvil (Android y luego iOS) | Spec 09 | Spec 01 §5 |
| Registro autónomo, cobro automático de suscripciones y facturación | Spec 10, en borrador | Spec 10 |
| Unir fichas repetidas, editar nombre o celular de una ficha, crear clientes a mano y exportarlos | Sin spec. Decidido el 2026-12-26 | Spec 08a §8 |
| Datos de ejemplo y exportación desde la interfaz | Sin spec | Spec 01 §5 |
| Vista previa de «Mi página» antes de guardar. Aplazado el 2026-12-30 | Spec 14 §8 |
| Sin foto, las iniciales de un barbero salen distintas en la reserva y en «Mi perfil»: unificarlas. Visto el 2026-12-30 | Spec 14, tanda 4 |
| Mapa y directorio público: un cliente con la app ve las barberías cercanas que usan parce-flow, sus cortes y calificaciones, y elige a cuál ir. Pedido por el usuario el 2026-12-31. Cada barbería decide si aparece; hacen falta coordenadas y reglas de orden y moderación | Versión 3.0, cuando haya varias barberías activas en una misma ciudad. Confirmado por el usuario el 2026-12-31 | Versión 3.0 |

## Antes del piloto (no es para después)

| Pendiente | Origen |
|---|---|
| Publicar la política de tratamiento de datos y el aviso de privacidad | Specs 03 y 07c |
| Guardar la aceptación escrita de `/terminos` de cada barbería antes de darle acceso, y responder peticiones con número de radicado, fecha y hora | Spec 03 y `/terminos` |
| Que un abogado confirme que la casilla marcada por el equipo vale como autorización (Ley 1581) | Spec 07d |
| Historia de despliegue: producción y fotos en R2 | Specs 06 y 07b |

## Antes de cobrar

| Pendiente | Origen |
|---|---|
| Condiciones de suscripción, cancelación y reembolso; revisión de textos por un abogado y de la figura tributaria con un contador | Specs 03 y plan maestro |
| Acuerdo escrito entre los socios | Plan maestro §1 |
| Revisión por un abogado de los textos de la cuenta del cliente (política y términos del 2026-12-31) | Spec 16 |
| Probar a mano la cuenta del cliente: crearla con correo y con Google, reservar con y sin sesión, guardar desde el enlace, cancelar desde el perfil y eliminarla | Spec 16, tanda 1 |
| Probar a mano: instalar desde `/mi` en Android y en iPhone, comprobar que abre en el perfil y que se puede entrar con Google y con correo desde la app instalada | Spec 16, tanda 2 |
| Probar a mano «Mi corte» con sesión real en celular: subir desde la cámara, usar la foto de Google y que el barbero la vea en la cita | Spec 19 |
| Comprobar que el bucket de R2 no tiene acceso público: ahí van las fotos de clientes, en `privadas/` | Spec 19 |
| Al restaurar una copia de seguridad, las cuentas de cliente eliminadas vuelven: falta anotar esos borrados como los de clientes | Spec 16 |
| Pasar a planes pagos de infraestructura, si los gratuitos no bastan | Plan maestro §4 |
| Probar a mano el registro en celular con Google y con correo, y el fin de la prueba | Spec 20, tanda 1 |
| Que el abogado confirme la aceptación con casilla (spec 20 §9) y el aviso de 30 días por cambio de términos | Spec 20, tanda 1 |
| Probar en un celular real los avisos del superadministrador y el de fin de prueba, y ver en pruebas que la tarea programada llega | Spec 20, tanda 2 |
