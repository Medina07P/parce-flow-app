# Spec 07a: Identidad y barberías

**Fecha:** 2026-12-25 · **Estado:** aprobado el 2026-12-25. Cubre las historias 2 y 3 del backlog (RF-01 a RF-05 y RF-25).

Parte del [Núcleo](2026-12-25-plan-maestro-design.md). Se apoya en los specs [02](2026-12-25-02-arquitectura-design.md), [03](2026-12-25-03-seguridad-cumplimiento-design.md), [04](2026-12-25-04-dominio-diseno-design.md) y [05](2026-12-25-05-experiencia-usuario-design.md).

## 1. Alcance

**Entra:** inicio de sesión, roles, aislamiento entre barberías, alta de barbería con sus dueños, suspensión, pagos manuales y las pantallas de estas funciones.

**No entra:**

- Dar acceso a barberos (RF-04): la pantalla y la ruta van en 07b, con la ficha del barbero. En 07a quedan el rol `barbero` y sus permisos.
- Correo de invitación: el panel muestra el enlace para copiarlo y enviarlo. El envío con Resend exige verificar el dominio y va con la historia de despliegue.
- Ajustes de agenda, catálogo, reservas y agenda (07b a 07d).

## 2. Datos

| Tabla | Campos principales | Notas |
|---|---|---|
| `usuario` | `correo` (único, sin distinguir mayúsculas), `firebase_uid`, `nombre`, `es_superadmin` | `firebase_uid` queda vacío hasta el primer ingreso |
| `barberia` | `slug` (único), `nombre`, `zona_horaria`, `moneda`, `paga_hasta`, `suspendida_en` | Los ajustes de agenda los agrega 07b |
| `sede` | `barberia_id`, `nombre` | Se crea una sola, junto con la barbería |
| `membresia` | `barberia_id`, `correo`, `usuario_id`, `rol` (`dueno` o `barbero`) | Única por barbería y correo. Sin `usuario_id` es una invitación pendiente |
| `pago` | `barberia_id`, `fecha`, `valor`, `moneda`, `medio`, `paga_hasta`, `registrado_por` | Solo se agregan, no se editan |
| `auditoria` | `barberia_id`, `usuario_id`, `accion`, `detalle` | Altas, suspensiones, cambios de fecha, pagos y accesos |

### Estado de la barbería

Lo calcula el dominio a partir de `paga_hasta`, `suspendida_en` y la fecha de hoy en la zona horaria de la barbería. No se guarda ni necesita tarea programada.

| Estado | Condición | Recibe reservas | Entra el equipo |
|---|---|---|---|
| Al día | hoy ≤ `paga_hasta` | Sí | Sí |
| En gracia | de 1 a 5 días después de `paga_hasta` | Sí | Sí |
| Vencida | más de 5 días después | No | Sí |
| Suspendida | tiene `suspendida_en` (prevalece sobre las demás) | No | No |

Al crear una barbería, `paga_hasta` es hoy + 7 días y el superadministrador puede cambiarla, al crearla o después. Como la gracia aplica siempre, una barbería nueva sin pago recibe reservas durante 12 días.

## 3. Aislamiento

- En cada transacción la API fija el usuario, la barbería pedida y si es superadministrador; durante el ingreso, antes de saber quién es, fija el correo verificado del token. Row Level Security decide con esos valores.
- Sin membresía no se ve una barbería, aunque la API la pida por error.
- El equipo solo ve las filas de su barbería. Cada usuario ve además sus propias membresías.
- El superadministrador ve las tablas de plataforma.
- Las migraciones las ejecuta el rol dueño de las tablas; la API se conecta con otro sin privilegios, para que RLS se aplique.

Se descartó una segunda conexión que se salte RLS para administrar: un error al elegirla expondría todas las barberías.

## 4. Acceso

1. La web inicia sesión con Firebase (Google, o correo y contraseña) y envía el token en cada petición.
2. La API valida firma, emisor, audiencia y vencimiento con las claves públicas de Google, guardadas en caché, y exige el correo verificado. Todo queda detrás del puerto `VerificadorIdentidad`.
3. En `GET /v1/yo` se enlazan la cuenta y las invitaciones pendientes de ese correo.
4. Quien no tiene invitación ni es superadministrador no queda registrado.

**Superadministrador.** Es una marca en `usuario` que se pone con un comando (`parce admin agregar <correo>`) y se activa cuando esa persona entra con el correo verificado. Ninguna ruta HTTP puede otorgarla.

## 5. API

| Método y ruta | Acceso | Hace |
|---|---|---|
| `GET /v1/yo` | Usuario | Sus barberías y roles |
| `GET /v1/barberias/{id}` | Dueño y barbero | Nombre y estado para el panel |
| `GET`, `POST /v1/admin/barberias` | Superadmin | Listar y crear |
| `GET`, `PATCH /v1/admin/barberias/{id}` | Superadmin | Ver, suspender, reactivar y cambiar `paga_hasta` |
| `POST /v1/admin/barberias/{id}/duenos` | Superadmin | Agregar un dueño |
| `DELETE /v1/admin/barberias/{id}/duenos/{membresiaId}` | Superadmin | Quitar un dueño |
| `POST /v1/admin/barberias/{id}/pagos` | Superadmin | Registrar un pago y actualizar `paga_hasta` en la misma transacción |

Reglas:

- Cada caso de uso comprueba el permiso y niega por defecto.
- Quien pide una barbería ajena recibe 404, para no revelar que existe.
- Una barbería siempre tiene al menos un dueño.
- Registrar un pago exige la cabecera `Idempotency-Key`; repetirla no registra otro. Un pago no quita la suspensión.

| Código | HTTP | Cuándo |
|---|---|---|
| `sin_sesion` | 401 | Falta el token o no es válido |
| `correo_sin_verificar` | 403 | El correo del token no está verificado |
| `sin_permiso` | 403 | El rol no permite la acción |
| `no_encontrada` | 404 | No existe o es de otra barbería |
| `no_disponible` | 503 | La base de datos no responde |
| `barberia_suspendida` | 403 | El equipo de una barbería suspendida intenta entrar |
| `enlace_ocupado` | 409 | El `slug` ya existe |
| `ultimo_dueno` | 409 | Se intenta quitar el único dueño |
| `dato_no_valido` | 422 | Un dato no sirve; `campo` dice cuál |

Si la base de datos no responde, la API devuelve 503 y la web ofrece reintentar.

## 6. Pantallas

| Ruta | Quién | Contenido |
|---|---|---|
| `/entrar` | Equipo | Google, o correo y contraseña; crear cuenta, verificar correo y recuperar contraseña |
| `/admin` | Superadmin | Lista de barberías, con las vencidas primero |
| `/admin/barberias/nueva` | Superadmin | Nombre, enlace, zona horaria, moneda, correo del dueño y `paga_hasta` |
| `/admin/barberias/{id}` | Superadmin | Estado, pagos, dueños, suspender y reactivar |
| `/b/{slug}/panel` | Dueño y barbero | Nombre, estado y rol; la agenda llega en 07d |

- Después de entrar, el superadministrador va a `/admin`; quien tiene una sola barbería va a su panel; quien tiene varias elige; quien no tiene ninguna ve «Sin permiso».
- El enlace se propone a partir del nombre y se puede editar antes de crear. Después no cambia, porque los QR impresos dejarían de funcionar.
- Registrar un pago propone como nueva fecha un mes después de la mayor entre `paga_hasta` y hoy, y se puede editar.
- Suspender y quitar un dueño piden confirmación en un diálogo que dice qué va a pasar.
- Se diseñan para 360 px, resuelven los estados del spec 05 e incluyen el control de tema.
- Estados y acciones usan iconos SVG o badges, nunca emojis ni stickers.

El color de acento, la tipografía y el logo se deciden en la historia 2, con un prototipo navegable hecho con las skills `frontend-design` e `impeccable`, aprobado antes de programar las pantallas.

## 7. Pruebas

| Nivel | Qué cubre |
|---|---|
| Dominio | Estados de la barbería en sus fechas límite y permisos por rol |
| Casos de uso | Activación de invitaciones, último dueño y pagos, con puertos simulados |
| API | Tokens inválidos, vencidos o sin correo verificado, firmados con una clave de prueba |
| Integración | PostgreSQL real: RLS en cada tabla y, por cada ruta, que una barbería no acceda a otra (RS-01 y RS-02) |
| Web | Formularios y estados de cada pantalla con Vitest |

Los registros no llevan datos personales (RS-03). Las pruebas de extremo a extremo con Playwright empiezan en 07c y 07d; en 07a el inicio de sesión real se comprueba a mano contra un proyecto Firebase de desarrollo.

## 8. Entornos

- Desarrollo: PostgreSQL nativo en Windows, con la misma versión mayor que Neon.
- CI: PostgreSQL temporal en GitHub Actions.
- Migraciones y consultas con SQLx.

## 9. Entrega

Dos planes, cada uno en su rama y con pull request del usuario:

1. **Historia 2:** PostgreSQL, identidad y roles, comando de superadministrador, prototipo visual, `/entrar` y el panel vacío.
2. **Historia 3:** alta de barberías, dueños, pagos, suspensión y pantallas de `/admin`.

Antes de la historia 2 hay que instalar PostgreSQL y crear el proyecto Firebase de desarrollo con los accesos por Google y por correo.
