# Spec 20: registro de la barbería, prueba de 7 días y premium

**Fecha:** 2026-12-31 · **Estado:** aprobado el 2026-12-31. Versión 2.0.

Cambia partes de los specs [07a](2026-12-25-07a-identidad-barberias-design.md) (alta de barberías) y [10](2026-12-25-10-cobros-design.md) (prueba y suspensión).

## 1. Por qué

Al probar producción, el acceso se sintió cerrado: solo parce-flow puede crear una barbería y el dueño entra por invitación. El dueño debe poder registrarse solo, probar 7 días y desde el panel pedir el plan pago.

## 2. Alcance

**Entra:** registro del dueño, prueba de 7 días, «Primeros pasos», «Pedir premium», avisos y filtros para el superadministrador, y los cambios de términos y política.

**No entra:**

- Plan gratis permanente.
- Cobro automático (Wompi): el pago se sigue registrando a mano.
- Correo de invitación o de bienvenida.
- Importar o exportar datos entre barberías.
- Verificar el celular por SMS.

## 3. Cómo entra un dueño

1. En la portada, «Pide tu prueba» pasa a ser **«Crea tu barbería gratis»** y lleva a `/crear`.
2. Entra con Google o con correo y contraseña. El correo debe estar verificado.
3. Llena una sola pantalla:

| Campo | Regla |
|---|---|
| Nombre de la barbería | 1 a 80 caracteres |
| Enlace | Se sugiere a partir del nombre; editable; reglas de `Slug`; se dice si está ocupado |
| Celular del dueño | Celular de Colombia, 10 dígitos |
| «Yo también corto» | Opcional; si se marca, se pide el nombre con el que lo verán los clientes |
| Términos y política de datos | Casilla obligatoria, con enlaces a los dos textos |

4. Cae en el panel de su barbería, con «Primeros pasos».

Zona horaria `America/Bogota` y moneda `COP`, sin preguntar.

Quien entra por `/entrar` sin barberías ve «Crea tu barbería» además del mensaje actual. Quien ya es dueño o barbero no crea otra desde la aplicación: la crea el superadministrador. Una cuenta de cliente (spec 16) sí puede registrar su barbería.

## 4. Primeros pasos

Lista en el panel del dueño hasta completarla:

1. Agregar un servicio.
2. Tener un barbero con horario.
3. Compartir el enlace (copiar o WhatsApp).

Los pasos 1 y 2 se calculan con los datos que ya hay; no se guarda el avance. Con «Yo también corto» el barbero queda creado, ligado a la membresía del dueño, y le falta solo el horario. El paso 3 se da por hecho al cumplir los otros dos: desde ahí la lista desaparece y el enlace sigue en «Más».

## 5. Prueba y premium

- La prueba dura **7 días contando el del registro**: `paga_hasta` es hoy + 6.
- **La prueba no tiene gracia.** El día 8 la barbería queda vencida: no recibe reservas, el equipo sigue entrando y no se borra nada.
- Los 5 días de gracia quedan para quien ya ha pagado.
- `barberia` gana la columna `en_prueba`. Es verdadera al crearse (registro o administración) y pasa a falsa con el primer pago. Las barberías que ya existen quedan en falso y no cambian.
- El estado se sigue calculando en el dominio: con `en_prueba`, pasada la fecha es `vencida`, sin `en_gracia`.
- El panel dice «Te quedan N días de prueba», «Hoy es tu último día de prueba» o, vencida, «Tu prueba terminó: tus clientes no pueden reservar».
- **«Pedir premium»** (solo el dueño, en prueba, en gracia o vencida) muestra el precio, guarda la fecha de la solicitud y abre WhatsApp al número de parce-flow con el nombre y el enlace de la barbería. Pedir de nuevo no duplica nada ni repite el aviso el mismo día.
- Al registrar el pago se borra la solicitud.

## 6. Superadministrador

- En «Administración», filtros «En prueba» y «Pidió premium», y el celular del dueño en la ficha.
- Aviso push por cada barbería nueva y por cada solicitud de premium. Se activa por dispositivo desde «Administración», con el mecanismo del spec 12c.
- El aviso lleva solo el nombre de la barbería. Si falla, el registro o la solicitud no fallan.

## 7. Datos, permisos y API

**Datos**

| Cambio | Para qué |
|---|---|
| `barberia.en_prueba`, `barberia.pidio_premium_en` | Prueba y solicitud |
| `barberia.celular_contacto` | Contactar al dueño; único entre las que se registran solas |
| `aceptacion` (usuario, barbería, versión, fecha) | Prueba de la aceptación; solo se agrega |
| Suscripción de avisos del superadministrador | Sus dispositivos, sin barbería |

**Permisos.** Hoy las políticas solo dejan crear barberías y membresías al superadministrador. El registro va por una función de la base (`SECURITY DEFINER`) que crea en una transacción barbería, sede, membresía de dueño, barbero opcional, aceptación y auditoría, y que solo sirve para el usuario del contexto. No se abren las políticas de inserción.

**API**

| Método y ruta | Acceso | Hace |
|---|---|---|
| `GET /v1/registro/enlace/{slug}` | Correo verificado | Dice si el enlace sirve |
| `POST /v1/registro` | Correo verificado | Crea la barbería |
| `POST /v1/barberias/{id}/premium` | Dueño | Guarda la solicitud y avisa |

`POST /v1/registro` es la única vía por la que alguien sin invitación queda registrado como `usuario`.

| Código | HTTP | Cuándo |
|---|---|---|
| `enlace_ocupado` | 409 | El enlace ya existe |
| `prueba_usada` | 409 | El correo ya tiene barbería o el celular ya se usó |
| `verificacion_fallida` | 403 | Falla Turnstile |
| `demasiadas_peticiones` | 429 | Límite de intentos |
| `dato_no_valido` | 422 | `campo` dice cuál |

## 8. Contra el abuso

- Correo verificado, Turnstile y límite de intentos por IP.
- Una prueba por correo y una por celular.
- Se reservan además los enlaces `b`, `c`, `crear`, `mi`, `privacidad` y `terminos`.
- El superadministrador puede suspender cualquier barbería.
- Quien use otro correo y otro número puede repetir la prueba, pero empieza de cero: no hay importar ni exportar, y cada barbería ve solo lo suyo. Se acepta.

## 9. Legal

- Términos §2: la cuenta la puede crear el propio dueño y la aceptación es con casilla, guardando versión y fecha. Vale también para el anexo de transmisión de datos.
- Términos §3 y §4: la prueba es de 7 días, sin gracia.
- Política de datos: el celular del dueño y para qué se usa.
- Sube la versión de los dos textos. Queda pendiente que un abogado confirme que la casilla basta.

## 10. Pruebas

- Dominio: estado en prueba en los días 7 y 8; con pago, la gracia sigue igual.
- Base: la función de registro no deja crear a nombre de otro, ni dos pruebas con el mismo correo o celular; la barbería nueva no ve otra.
- API: enlace ocupado, casilla sin marcar, Turnstile y límite.
- Web: registro completo, primeros pasos y mensajes de prueba.

## 11. Ayudas para que la prueba termine en pago

Aprobadas el 2026-12-31 tras la [investigación](../2026-12-31-investigacion-mejoras.md).

| Ayuda | Cómo funciona |
|---|---|
| Sugeridos | Sin servicios, «Primeros pasos» ofrece Corte (30 min), Barba (20 min) y Corte y barba (45 min): el dueño escribe los precios y puede quitar alguno. El horario se ofrece lleno de lunes a sábado, de 9:00 a 19:00 con descanso de 13:00 a 14:00 |
| Aviso de fin de prueba | El penúltimo día, el panel lo destaca y llega un aviso push a los dispositivos del dueño que tengan avisos activos |
| Embudo | En «Administración», cada barbería en prueba dice su paso: registrada, lista, primera reserva, pidió premium o pagó. Se calcula con los datos que ya hay |
| Compartir | En «Mi página»: textos listos para WhatsApp e Instagram y los pasos para poner el enlace en el Perfil de Empresa de Google |

## 12. Tandas

1. Registro, prueba y «Pedir premium» (§3 a §5, §7 a §10).
2. Superadministrador (§6) y ayudas (§11).
