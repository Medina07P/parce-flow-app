# Spec 07c: Reservas en línea

**Fecha:** 2026-12-26 · **Estado:** aprobado el 2026-12-26. Cubre la historia 5 del backlog (RF-10 a RF-15, RF-27 y RF-28).

Parte del [Núcleo](2026-12-25-plan-maestro-design.md). Se apoya en los specs [02](2026-12-25-02-arquitectura-design.md), [03](2026-12-25-03-seguridad-cumplimiento-design.md), [04](2026-12-25-04-dominio-diseno-design.md), [05](2026-12-25-05-experiencia-usuario-design.md), [07b](2026-12-26-07b-catalogo-horarios-design.md) y [07f](2026-12-26-07f-perfil-barbero-enlace-cita-design.md).

## 1. Alcance

Se construye en dos tandas, cada una con su prototipo, plan y pull request:

1. **Reservar:** página pública, horas libres, crear la cita, pantalla de confirmación y, en Ajustes, copiar el enlace de la página y descargar su QR.
2. **Enlace de la cita:** ver, confirmar asistencia y cancelar, según el [spec 07f](2026-12-26-07f-perfil-barbero-enlace-cita-design.md).

**No entra:** la agenda del equipo (07d), así que hasta entonces las citas se guardan pero no se ven en el panel; varios servicios en una cita (se crea un servicio combinado); avisos push (spec 12).

## 2. Requisito nuevo

- **RF-32** Cada barbería define la anticipación mínima para reservar en línea, de 0 a 1440 minutos, 30 por defecto. Limita al cliente, no al equipo.

## 3. Recorrido del cliente

Una sola página, `/b/{slug}`, pensada para el celular. Cada paso aparece al completar el anterior y el resumen queda fijo abajo.

1. Servicio: solo los visibles y activos, con precio y duración.
2. Barbero: tarjetas con foto, nombre y descripción, o «Cualquiera». Solo aparecen los activos, con horario y que hacen el servicio.
3. Día, desde hoy hasta 45 adelante, y hora.
4. Nombre, apellido, celular, nota opcional y la autorización de datos.
5. Confirmar. Se muestra el resumen y si quedó confirmada o pendiente, con botones para agregarla al calendario y escribir a la barbería por WhatsApp.

Solo se muestran las horas libres. Esto reemplaza la indicación del spec 05 de mostrar apagadas las ocupadas.

| Situación | Qué ve el cliente |
|---|---|
| Barbería suspendida, o vencida hace más de 5 días | «No está recibiendo reservas» |
| Alguien tomó la hora mientras escribía | Un aviso y las horas actualizadas, sin perder sus datos |
| Día sin horas libres | Se indica y puede elegir otro |
| Ya tiene 3 citas futuras | Que escriba a la barbería por WhatsApp |
| Enlace que no existe | Que no se encontró la barbería |

## 4. Reglas

1. Se ofrecen y se aceptan solo horas que respeten el horario, el descanso, los permisos aprobados, las citas no canceladas, la anticipación mínima y el límite de 45 días. Las horas son las de la zona de la barbería.
2. Las horas se calculan al consultar, con `franjas_libres`. No se guardan.
3. Al reservar, el servidor las recalcula y toma precio y duración del catálogo. Nada de eso llega del navegador.
4. Con «Cualquiera» se ofrece la unión de las horas libres y se asigna el barbero con menos citas ese día (RF-12). Si le toman la hora al guardar, se intenta con el siguiente libre.
5. La cita nace `confirmada` si la barbería confirma sola, y si no `reservada` (pendiente). Las dos ocupan la hora.
6. Una reserva anónima nunca cambia una ficha de cliente existente. El nombre escrito queda en la cita.
7. Un celular tiene como máximo 3 citas futuras no canceladas por barbería.
8. El celular se guarda en formato E.164. Diez dígitos que empiezan por 3 se toman como de Colombia; otro país se escribe con `+`.

## 5. Datos

Migración nueva:

| Tabla | Contenido |
|---|---|
| `cliente` | `barberia_id`, nombre, apellido y celular; el celular es único por barbería |
| `cita` | `barberia_id`, barbero, servicio, cliente, `periodo` (`tstzrange` en UTC), estado, precio, duración, nombre y apellido escritos, nota, clave de idempotencia, fecha de creación, y fecha y versión de la autorización de datos |
| `barberia` | Columna `anticipacion_min` |

La restricción de exclusión `cita_sin_cruce` del spec 02 impide dos citas no canceladas solapadas de un barbero. Los estados son los del spec 02; 07c solo crea `reservada` y `confirmada`, y en la tanda 2 pasa a `cancelada`.

## 6. Acceso público

Las rutas públicas usan un rol de PostgreSQL aparte, `parce_publico`, con su propio pool (`PUBLICO_DATABASE_URL`).

- Además de RLS por barbería, solo tiene permisos sobre las columnas que necesita.
- No lee motivos ni respuestas de permisos, correos ni accesos del equipo, ni nombres, apellidos o notas de clientes y citas. Del cliente lee el identificador y el celular, para encontrar la ficha y contar sus citas.
- Puede crear clientes, citas y su registro de auditoría. No modifica ni borra. La tanda 2 le agrega solo lo necesario para confirmar asistencia y cancelar.

## 7. API

Bajo `/v1/publico/barberias/{slug}`:

| Método y ruta | Devuelve |
|---|---|
| `GET` | Nombre, WhatsApp, servicios y barberos |
| `GET /disponibilidad?servicio&barbero&fecha` | Horas libres. Sin `barbero` es «Cualquiera» |
| `POST /citas` | La cita creada. Exige `Idempotency-Key` y el comprobante de Turnstile |

La ruta `PATCH` de ajustes (07b) suma `anticipacion_min`. Las rutas del enlace de la cita son las del spec 07f.

Errores (`application/problem+json`): `franja_ocupada` (409), `no_recibe_reservas` (409), `fuera_de_horario` (422), `dato_no_valido` (422), `limite_de_citas` (429), `demasiadas_peticiones` (429), `verificacion_fallida` (403) y `no_encontrada` (404).

Un reintento con la misma `Idempotency-Key` devuelve la misma cita. La clave se busca antes de verificar Turnstile, porque su comprobante sirve una sola vez.

## 8. Protección y datos personales

- Turnstile se verifica en la API, detrás del puerto `VerificadorHumano`. Si no responde, la reserva se rechaza. En desarrollo se usan las claves de prueba de Cloudflare.
- Límite por IP: 10 reservas cada 10 minutos y 60 consultas por minuto. El conteo va en memoria, por instancia. La IP se toma del encabezado que ponga el proxy de confianza, no de lo que envíe el cliente.
- El límite de 3 citas se comprueba con un bloqueo en la transacción, para que peticiones simultáneas no lo salten.
- La respuesta es igual exista o no el cliente. El celular, el nombre y la nota no se escriben en los registros ni en la auditoría (RS-03).
- La autorización usa el texto del spec 03 y enlaza a la política de tratamiento. **La política no existe todavía:** se debe redactar, o revisar por un abogado, antes del piloto.

## 9. Pruebas

- De dos reservas simultáneas a la misma hora entra solo una (RNF-01).
- De cuatro reservas simultáneas del mismo celular quedan máximo tres.
- No se reserva fuera del horario, en el descanso, en un permiso aprobado, antes de la anticipación mínima ni a más de 45 días.
- Con SQL directo, `parce_publico` no lee motivos de permisos, correos del equipo ni nombres de clientes.
- Ninguna ruta pública entrega datos de otra barbería.
- Reintentar con la misma clave devuelve la misma cita.
- Sin verificación de Turnstile no se crea la cita.
- Primera prueba de extremo a extremo con Playwright: reservar en un celular.

## 10. Antes de programar

El prototipo de la tanda 1 (`docs/prototipos/07c/reservar.html`) se aprobó el 2026-12-26. Fija además: el encabezado muestra la barbería y no la marca; la cita final se presenta como un tiquete; y las horas se agrupan en mañana y tarde.

Prototipo navegable en `docs/prototipos/07c/`, aprobado antes del plan. El spec 05 pide además que lo prueben un barbero y tres clientes: reservar en menos de 2 minutos sin ayuda (RNF-05).
