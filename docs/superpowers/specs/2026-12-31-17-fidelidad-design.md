# Spec 17: fidelidad y cumpleaños

**Fecha:** 2026-12-31 · **Estado:** diseño aprobado en conversación; falta que el usuario revise este texto. Parte de la versión 2.0.

Amplía los specs [07c](2026-12-26-07c-reservas-design.md) (reserva), [07f](2026-12-26-07f-perfil-barbero-enlace-cita-design.md) (enlace de la cita), [08a](2026-12-26-08a-clientes-design.md) (clientes), [12c](2026-12-30-12c-notificaciones-design.md) (avisos), [16](2026-12-31-16-cuenta-cliente-design.md) (cuenta del cliente) y [21](2026-12-31-21-cambios-cliente-design.md) (varios servicios).

## 1. Requisitos

- **RF-56** El dueño configura un premio cada cierto número de cortes.
- **RF-57** Cada cita atendida que participa suma a la tarjeta del cliente, y el equipo aplica el premio ganado.
- **RF-58** El cliente ve su avance y sus premios.
- **RF-59** El cliente se entera de que ganó un premio.
- **RF-60** La barbería puede dar una cortesía de cumpleaños.

## 2. Decisiones

| Decisión | Motivo |
|---|---|
| La cuenta es de la ficha del cliente en cada barbería (por celular) | Sirve con o sin cuenta, y ninguna barbería sabe quién tiene una |
| El dueño marca qué servicios participan | Visitas baratas no terminan en un servicio caro gratis |
| El premio lo aplica el equipo en la silla | El celular no se verifica |
| Un sello guardado por cita, no un cálculo sobre el historial | Cambiar la configuración no cambia el avance ya ganado |
| Solo avisos gratis | El WhatsApp automático cuesta por mensaje y queda para después |

## 3. Configuración

En «Más → Fidelidad y cumpleaños», solo el dueño.

| Ajuste | Valores |
|---|---|
| Programa de fidelidad | Apagado por defecto |
| Cortes para ganar el premio | 2 a 20 |
| Descuento del premio | 1 a 100 % |
| Servicios que participan | Al menos uno. Los usa también el descuento de cumpleaños |
| Reiniciar la tarjeta | Opcional, apagado: tras 1 a 24 meses sin venir |
| Cortesía de cumpleaños | Apagada por defecto, independiente de la fidelidad: un descuento (1 a 100 %) o un texto (hasta 80 caracteres) |

## 4. Fidelidad

- Suma un sello cada cita «Atendida» con al menos un servicio participante, desde el día de la activación. Máximo uno por ficha y día.
- Al juntar los sellos se crea el premio, con el descuento de ese momento. Se puede usar desde la siguiente cita. Con un premio sin usar, las visitas siguen sumando para el próximo.
- El descuento va sobre un solo servicio participante; si la cita lleva varios, sobre el de mayor valor. Un premio por cita.
- La cita donde se usa un premio no suma sello; si ya lo tenía, se le quita.
- El equipo puede quitar un premio aplicado por error y vuelve a quedar disponible. Lo mismo pasa si esa cita se cancela, deja de estar «Atendida» o pierde el servicio con descuento.
- Si una cita deja de estar «Atendida», su sello se borra. Un premio que ese sello completó se retira si no se ha usado; si ya se usó, no se deshace.
- Cambiar el número de cortes o el descuento vale para los premios que se completen después.
- Apagar el programa deja de sumar; los premios ganados se respetan.
- Con el reinicio activo, pasar el plazo sin ninguna cita atendida borra los sellos sueltos y los premios sin usar.
- Sin celular no hay ficha identificable y no acumula.

## 5. Cumpleaños

- Solo día y mes, sin año. Es opcional.
- Lo escribe el cliente al reservar o el equipo en la ficha. Lo que escribe el cliente no reemplaza una fecha ya guardada; solo el equipo la corrige.
- Vale desde 3 días antes hasta 3 días después, una vez al año.
- La fecha debe estar anotada al menos 7 días antes del cumpleaños para que valga ese año. La regla aplica también a lo que anota el equipo.
- El 29 de febrero cuenta como 28 en los años no bisiestos.
- En una cita no se suman dos descuentos: el equipo elige cuál. Una cortesía en texto sí acompaña al premio de fidelidad.

## 6. Pantallas

### Equipo

| Dónde | Qué aparece |
|---|---|
| Hoja de la cita | Badge con el avance («4 de 6»), «Tiene premio» o «Cumple esta semana», y aplicar, quitar o marcar entregada |
| Al completar la tarjeta | «Avisar por WhatsApp», con el texto escrito |
| Ficha del cliente | Avance, premios usados y cumpleaños editable |
| Clientes → «Cumpleaños de la semana» | Lista con botón de WhatsApp |

Dueño y barbero aplican premios en las citas que ya pueden gestionar.

### Cliente

| Dónde | Qué aparece |
|---|---|
| Página de la barbería y reserva | El anuncio del programa y, si hay cortesía, el campo opcional de cumpleaños con su explicación |
| Enlace de la cita | Avance y premios, **solo si esa cita está «Atendida»** |
| `/mi`, «Mis barberías» | Avance o «Tienes un premio», solo con alguna cita guardada y atendida allí |

La condición de «Atendida» evita que alguien reserve con un celular ajeno y averigüe su historial.

## 7. Avisos

- Casilla aparte y sin marcar, «Avisarme también de mis premios», junto a «Avisarme antes de mi cita» y en el enlace.
- El push sale al completarse la tarjeta, a los dispositivos de las citas de esa ficha que lo aceptaron. En pantalla bloqueada solo dice la barbería y que hay un premio. Al tocarlo abre el enlace de la cita.
- Horario (Ley 2300 de 2023, hora de Colombia): lunes a viernes de 7:00 a 19:00 y sábados de 8:00 a 15:00; nunca domingos ni festivos. Fuera de él, se programa para el siguiente horario permitido y antes de enviar se comprueba que el premio siga disponible.
- El cumpleaños no lleva push: necesita la tarea diaria del spec 18.
- Un aviso que falla nunca impide marcar la cita.

## 8. Datos

| Qué | Contenido |
|---|---|
| Configuración por barbería | Los ajustes del §3 y la fecha de activación |
| Servicios participantes | Barbería y servicio |
| `sello` | Cita (única), ficha, fecha y el premio que completó |
| `premio` | Ficha, tipo (fidelidad o cumpleaños), descuento o texto, año si es de cumpleaños, cita donde se usó y quién lo aplicó |
| `cliente` | Día y mes del cumpleaños y cuándo se anotaron |
| `suscripcion_aviso` | Si acepta avisos de premios |

- El descuento se guarda en el servicio de la cita y `cita.precio` pasa a ser el valor neto, así los ingresos no cambian.
- RLS por barbería. El cliente lee lo suyo solo por el enlace de su cita o por su cuenta.
- Aplicar y quitar un premio se audita. Dos personas no pueden usar el mismo premio.
- Anonimizar una ficha borra cumpleaños, sellos y premios.
- Aplicar un premio necesita conexión. Marcar «Atendida» sin conexión (spec 07e) crea el sello al sincronizar.
- `/privacidad` informa del cumpleaños y de los avisos de premios, y sube su versión. Lo debe revisar un abogado, incluida la lectura de la Ley 2300.

## 9. Pruebas

- Conteo: activación, un sello por día, reinicio y todos los reversos.
- Dos aplicaciones simultáneas del mismo premio: solo una pasa.
- Cumpleaños: 29 de febrero, fin de año, la regla de los 7 días y una vez al año.
- Horario de envío, con domingos y festivos colombianos.
- Una barbería no ve datos de otra y el enlace no muestra avance antes de «Atendida».
- El valor de la cita y los ingresos con premio aplicado y quitado.
- A mano: el push en Android y en iPhone instalado.

## 10. Entrega

1. Configuración, sellos y premio en la hoja y en la ficha.
2. Lo que ve el cliente, push y WhatsApp.
3. Cumpleaños.

## 11. Fuera de este spec

WhatsApp automático, push de cumpleaños y recordatorios para volver (spec 18), premios distintos de un descuento por fidelidad, varios programas a la vez, puntos o niveles y sellos puestos a mano.
