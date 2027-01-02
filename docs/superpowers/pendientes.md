# Pendientes aplazados

Lo que se decidió dejar para después. Al aplazar algo, se anota aquí con su origen; al hacerlo, se quita.

## Siguiente (anotado el 2027-01-01)

| Pendiente | Detalle |
|---|---|
| Probar el visor con un enlace real de cada sitio en Android y iPhone | Spec 33: YouTube, TikTok (también `vm.tiktok.com`), Instagram, Facebook (también `share/v` y `fb.watch`) y Drive (foto y video): que reproduzca con el `sandbox` puesto, que Drive traiga la portada y deslizar sobre la portada |
| Probar los enlaces de «Compartir» desde pruebas | Spec 33: `instagram.com/share/…`, `facebook.com/share/…`, `fb.watch` y `vt.tiktok.com` deben quedar con «Reproducir». Si solo sale «Abrir en …», la red no le entregó el salto a Cloud Run |
| Probar en celular los enlaces de otros sitios | Spec 34: un `.mp4`, una página que anuncie su video (Pexels u otra) y una sin nada; que reproduzca y que «Abrir en …» lleve al sitio |
| La portada de TikTok puede no llegar sola | Spec 33: el 2027-01-02 su oEmbed no mandaba `thumbnail_url`; entonces la sube el barbero. Revisar desde pruebas |
| Probar en celulares el botón y el aviso de instalar | `v2.1.1`: en Android, desinstalar la versión anterior, abrir el enlace de reservas, instalar y ver que abre en esa barbería; falta también iPhone |
| Probar en celular «Atendida» y «No asistió» antes del fin, con y sin señal | Spec 23: ver la hora de fin, el hueco, anotar con «Ahora» y «Deshacer» |
| Decidir el APK para Android | Se recomendó TWA en vez del Capacitor del [ADR 003](../adr/003-capacitor.md); sin decidir. Lo que se decida se registra en un ADR |
| Probar que `soporte@parceflow.com` recibe correo | Spec 32: ya está creado en Email Routing; falta el envío de prueba antes de publicar |
| Leer la ayuda en el celular | Spec 32: que cada paso coincida con lo que se ve |
| Unir fichas repetidas del mismo cliente | Spec 27: hoy un celular de otra ficha se rechaza |
| Probar en celular «Editar» en la ficha del cliente | Spec 27: corregir nombre y celular, y un celular repetido |
| Probar en celular la lista de espera | Spec 31: anotarse en un día lleno, verlo en la agenda y escribirle |
| Probar en celular el aviso de error nuevo | Spec 28: que llegue y que al tocarlo abra «Errores» |
| Probar la descarga de clientes en un iPhone con la app instalada y abrir el archivo en Excel | Spec 29: tildes, columnas y celular |
| Reportes por servicio, horas pico, huecos, gráficas y descarga | Spec 30: sirven con meses de historia |
| Sugerir el servicio que suele pedir el cliente | Spec 24: al elegirlo en «Nueva cita» |
| Buscar un cliente sin conexión | Spec 24: sin señal no se sugiere nada |
| Probar en celular la búsqueda de clientes al agendar | Spec 24: con el dueño y con un barbero que vea celulares; nombre, celular y el teclado abierto |
| Probar en celular el cumpleaños en «Mi cuenta» | Spec 25: guardar, cambiar, borrar y comprobar la ficha desde el dueño |
| Ofrecer en línea el tiempo liberado | Spec 23: por ahora solo lo usa el equipo |
| Empezar una cita antes de su hora | Spec 23: si el cliente llega temprano, no se adelanta |

## Operación

| Pendiente | Detalle |
|---|---|
| Ensayar la restauración de un respaldo y configurar la vigilancia | El primer respaldo de producción se hizo el 2026-12-31 (plan 06a, tarea 9) |
| Verificar en el entorno publicado | Entrar con Google y con correo sin avisos de CSP; dos barberías que no se vean entre sí; reserva desde el celular con Turnstile; la cita llega sola a la agenda; foto que sigue tras publicar otra revisión; anonimizar y ver la marca en R2; registros de Cloud Run sin IP; vista previa del enlace en WhatsApp (spec 12a) |
| Confirmar detalles de las cuentas | Regla `mensuales/` de R2 en 365 días (quedó en 368); presupuesto de 1 USD en Google Cloud; revisar un token de API de Cloudflare que no se reconoce |
| Decidir cómo gastar menos minutos de Actions | Propuesta sin decidir: que las ramas no corran `ci.yml` al subirlas (queda manual) y solo corra al publicar |
| Enviar correos desde la aplicación: clave de API de Resend como secreto y Resend en la política de `/privacidad` | Va con las invitaciones por correo. La recepción en `privacidad@parceflow.com` y `envios.parceflow.com` quedaron probados el 2026-12-30 |

## Publicado y por probar a mano

Ya está en producción; falta comprobarlo con sesión real, sobre todo en celulares.

| Pendiente | Origen |
|---|---|
| Avisos en Android y en iPhone instalado (ahí solo llegan con la web instalada; WhatsApp es el respaldo): que el icono abra la cita, que llegue el aviso y que al tocarlo abra el enlace. Del equipo, con el dueño y con un barbero: reserva y cancelación, que el toque abra la agenda en ese día y que «Salir» deje de avisar. Comprobar el service worker y que la ruta de los recordatorios acepta la llamada de Cloud Tasks a través del Worker | Spec 12c |
| Sin conexión en Android y en iPhone instalado: abrir sin red, marcar la asistencia, anotar una cita, que suban al volver y que un choque de hora se pueda resolver. En Chrome del PC pasó el 2026-12-30 | Spec 07e |
| Inasistencias con una cuenta de barbero con permiso de agendar: la badge en la agenda, la hoja, las solicitudes y el aviso bajo el celular | Spec 21, tanda 1 |
| Cambio de hora en el celular y el aviso «cambió la hora», con el dueño y con el barbero anterior y el nuevo | Spec 21, tanda 2 |
| Varios servicios en el celular: reservar, agendar, «Corte + 1 más», cambiar la hora y «Reservar de nuevo» | Spec 21, tanda 3 |
| Fidelidad y cumpleaños: push en Android e iPhone instalado, `/mi` con cuenta de cliente, premio y cumpleaños con cuenta de barbero, celular real y descuento parcial en una cita de varios servicios. Quien aceptó avisos de premios no puede quitarlos desde el enlace cuando la cita ya pasó: solo bloqueando las notificaciones | [Spec 17](specs/2026-12-31-17-fidelidad-design.md) |
| «Mi caja» y la caja con cuenta de barbero, celular real y ancho de 360 px. Conviene preguntar a 3 a 5 barberos | [Spec 22](specs/2026-12-31-22-caja-design.md) |
| Recordatorios para volver: push en Android y en iPhone instalado, y el mensaje de WhatsApp desde el celular | Spec 18 |
| Cuenta del cliente: crearla con correo y con Google, reservar con y sin sesión, guardar desde el enlace, cancelar desde el perfil y eliminarla | Spec 16, tanda 1 |
| Instalar desde `/mi` en Android y en iPhone, que abra en el perfil y que se pueda entrar con Google y con correo desde la app instalada | Spec 16, tanda 2 |
| «Mi corte» en celular: subir desde la cámara, usar la foto de Google y que el barbero la vea en la cita | Spec 19 |
| Registro en celular con Google y con correo, y el fin de la prueba | Spec 20, tanda 1 |
| Avisos del superadministrador y de fin de prueba en un celular real, y que la tarea programada llega | Spec 20, tanda 2 |

## Calidad

| Pendiente | Origen |
|---|---|
| Prueba de carga con k6, pruebas en Safari, Firefox y Edge, extremo a extremo más allá de la reserva y accesibilidad automática | Spec 06 §6 |
| Prueba con un barbero y tres clientes, si aún no se hizo | Spec 05 §9 |

## Más adelante, sin fecha

| Pendiente | Origen |
|---|---|
| Reportes inteligentes para el dueño y el barbero. El usuario pidió el 2026-12-30 tenerlos presentes | Spec 11, en borrador |
| Abono para reservar, WhatsApp automático (API de Meta, con costo por mensaje; confirmado el 2026-12-31) y botón «Reservar» de Google | [Investigación](2026-12-31-investigacion-mejoras.md) |

## Después del MVP

| Pendiente | Cuándo o con qué condición | Origen |
|---|---|---|
| Propinas, dos medios de pago en una cita, venta de productos e inventario, apertura y cierre formal de caja, alquiler de silla o sueldo fijo. Aplazado el 2026-12-31 | Si las barberías lo piden | Spec 22 §7 |
| Confirmar, cancelar y reprogramar sin conexión. Se dejó fuera el 2026-12-30 | Si en el piloto hace falta | Spec 07e |
| Anonimizar sola la ficha tras 24 meses sin citas, como tarea programada. Reutiliza el borrado manual de la historia 7 y debe alcanzar también las citas sin celular | Antes de que la primera ficha cumpla 24 meses; necesita producción. Decidido el 2026-12-26 | Spec 03 |
| Bonos prepagados, pedidos de cambio del barbero y accesos temporales | Spec 08 | Spec 01 §5 |
| Aplicación en las tiendas (Android y luego iOS) | Spec 09 | Spec 01 §5 |
| Cobro automático de suscripciones y facturación | Spec 10, en borrador | Spec 10 |
| Unir fichas repetidas y crear clientes a mano (editar va en el spec 27 y exportar en el 29) | Sin spec. Decidido el 2027-01-01 | Spec 08a §8 |
| Datos de ejemplo y exportación desde la interfaz | Sin spec | Spec 01 §5 |
| Vista previa de «Mi página» antes de guardar | Sin condición. Aplazado el 2026-12-30 | Spec 14 §8 |
| Sin foto, las iniciales de un barbero salen distintas en la reserva y en «Mi perfil»: unificarlas | Sin condición. Visto el 2026-12-30 | Spec 14, tanda 4 |
| Mapa y directorio público: un cliente con la app ve las barberías cercanas que usan parce-flow, sus cortes y calificaciones, y elige a cuál ir. Pedido por el usuario el 2026-12-31. Cada barbería decide si aparece; hacen falta coordenadas y reglas de orden y moderación | Versión 3.0, cuando haya varias barberías activas en una misma ciudad | Confirmado el 2026-12-31 |

## Antes del piloto (no es para después)

| Pendiente | Origen |
|---|---|
| Que un abogado revise `/privacidad` y `/terminos`, y actualizar los datos del responsable si se crea la SAS (subiendo la versión) | Publicados el 2026-12-30 |
| Guardar la aceptación escrita de `/terminos` de cada barbería antes de darle acceso, y responder peticiones con número de radicado, fecha y hora | Spec 03 y `/terminos` |
| Que un abogado confirme que la casilla marcada por el equipo vale como autorización (Ley 1581) | Spec 07d |
| Que un abogado revise la lectura de la Ley 2300 para los avisos | Spec 17 |

## Antes de cobrar

| Pendiente | Origen |
|---|---|
| Condiciones de suscripción, cancelación y reembolso; revisión de textos por un abogado y de la figura tributaria con un contador | Specs 03 y plan maestro |
| Acuerdo escrito entre los socios | Plan maestro §1 |
| Revisión por un abogado de los textos de la cuenta del cliente (política y términos del 2026-12-31) | Spec 16 |
| Al restaurar una copia de seguridad, las cuentas de cliente eliminadas vuelven: falta anotar esos borrados como los de clientes | Spec 16 |
| Pasar a planes pagos de infraestructura, si los gratuitos no bastan | Plan maestro §4 |
| Que el abogado confirme la aceptación con casilla (spec 20 §9) y el aviso de 30 días por cambio de términos | Spec 20, tanda 1 |
