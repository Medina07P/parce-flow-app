# Spec 07f: Perfil del barbero y enlace de la cita

**Fecha:** 2026-12-26 · **Estado:** diseño aprobado el 2026-12-26; revisado y con prototipo del enlace aprobado el 2026-12-26 (`docs/prototipos/07c/enlace.html`). Entra en el MVP.

Amplía los specs [01](2026-12-25-01-vision-requisitos-design.md), [04](2026-12-25-04-dominio-diseno-design.md) y [05](2026-12-25-05-experiencia-usuario-design.md). No es una historia aparte: se construye dentro de 07b, 07c y 07d.

## 1. Requisitos

- **RF-26** Cada barbero tiene un perfil con nombre, foto y descripción opcional de hasta 160 caracteres. El cliente lo ve al elegir barbero.
- **RF-27** Cada cita tiene un enlace privado para consultarla sin cuenta.
- **RF-28** Desde ese enlace el cliente confirma que asiste o cancela. La cancelación se permite hasta el plazo de la barbería: de 0 a 48 horas antes, 2 por defecto.

## 2. Perfil del barbero

### Permisos

| Acción | Barbero | Dueño |
|---|---|---|
| Foto y descripción | Solo las suyas | Las de todos |
| Nombre, servicios, horario y si está activo | No | Sí |
| Ver citas (RF-16) | Solo las suyas | Todas |

Cada caso de uso comprueba el permiso en el servidor.

### Al reservar

Cada barbero aparece como una tarjeta con foto, nombre y descripción. Sin foto se muestran sus iniciales. "Cualquiera" sigue siendo una opción.

### Carga de la foto

1. El navegador la recorta en cuadrado, la reduce a 512 px y la exporta en JPEG.
2. La envía a la API, que comprueba el permiso, el tipo real del archivo por su contenido (JPEG, PNG o WebP) y un máximo de 500 KB.
3. La API la guarda con un nombre aleatorio y deja en la base solo esa referencia.
4. Al cambiarla o quitarla se borra la anterior.

El puerto `AlmacenDeImagenes` tiene dos adaptadores: un bucket de Cloudflare R2 para imágenes, de lectura pública y separado del de respaldos, y una carpeta en disco para desarrollo y pruebas.

La foto pasa por la API y no sube directo a R2 con una URL firmada: así se valida el archivo y, con este tamaño, la carga es mínima.

La foto es un dato personal que se publica. La sube el propio barbero, o el dueño con su autorización, y cualquiera de los dos puede quitarla.

## 3. Enlace de la cita

### Qué muestra

Barbería, servicio, barbero, día, hora, estado, valor y el primer nombre de quien reservó. No muestra celular, apellido ni nota, porque el enlace se puede reenviar. Una cita cancelada o pasada ofrece reservar otra.

### Acciones

| Momento | Acciones |
|---|---|
| Antes del plazo | Confirmar asistencia o cancelar |
| Pasado el plazo y antes de la hora | Confirmar asistencia; para cancelar, escribir por WhatsApp |
| Cita pasada o cancelada | Solo consultar |

### Reglas

1. La asistencia confirmada por el cliente es un dato aparte del estado de la cita. La barbería sigue decidiendo si la cita está confirmada o pendiente; el equipo ve una badge.
2. Cancelar pide confirmación, libera la hora, avisa al panel (`SenalDeCambios`) y queda auditado como hecho por el cliente.
3. Abrir el enlace no cambia nada. Solo las acciones explícitas, para que una vista previa de WhatsApp no cancele una cita.
4. Repetir una acción no es un error.
5. Si el equipo reprograma, el enlace muestra la hora nueva y se borra la asistencia confirmada.
6. Si se anonimiza al cliente, el enlace deja de funcionar.
7. El enlace sigue funcionando, para consultar, confirmar y cancelar, aunque la barbería esté suspendida o vencida: el cliente no queda atado a una cita que no puede soltar.
8. Se puede confirmar la asistencia de una cita pendiente; el enlace la sigue mostrando como pendiente.

### Código y seguridad

- El enlace es `parceflow.com/c#<codigo>`. Lo que va después de `#` no llega a los registros de acceso.
- El código identifica la barbería y la cita, y lleva un HMAC-SHA-256 de ambas con una clave secreta del servidor. No se guarda en la base: el equipo puede volver a generarlo y una copia robada de la base no basta para fabricarlo.
- Cambiar la clave invalida los enlaces emitidos.
- La web envía el código en una cabecera, nunca en la ruta ni en la consulta, y no se escribe en los registros (RS-03).
- Las rutas tienen límite de frecuencia. Un código inválido, anonimizado o inexistente recibe la misma respuesta.

### Dónde aparece

Al terminar la reserva (junto a calendario y WhatsApp), dentro del evento de calendario y en los mensajes de WhatsApp que el equipo envía desde la agenda (RF-21).

## 4. Contrato de la API (`/v1`)

| Método y ruta | Acceso |
|---|---|
| `PATCH /barberias/{id}/barberos/{barbero}/perfil` | Dueño; barbero solo el suyo |
| `PUT`, `DELETE /barberias/{id}/barberos/{barbero}/foto` | Dueño; barbero solo el suyo |
| `GET /publico/cita` | Público, con el código |
| `POST /publico/cita/asistencia` | Público, con el código |
| `POST /publico/cita/cancelacion` | Público, con el código |

Errores nuevos: `plazo_vencido` (409), `cita_no_encontrada` (404) e `imagen_no_valida` (422).

## 5. Reparto por historia

| Spec | Qué incluye |
|---|---|
| 07b | Perfil, carga de la foto, `AlmacenDeImagenes` y ajuste del plazo de cancelación |
| 07c | Tarjetas al reservar, página del enlace y sus acciones |
| 07d | Badge de asistencia y enlace en los mensajes de WhatsApp (se construyen con la tanda 2 de 07c, porque la agenda se hizo antes que el enlace) |

## 6. Pruebas

- Un barbero no cambia el perfil ni la foto de otro, ni nada de otra barbería.
- Un archivo que no es imagen se rechaza aunque diga serlo.
- Un código alterado no abre ninguna cita.
- No se cancela fuera de plazo aunque se llame a la API directamente.
- Cancelar libera la hora para otra reserva y hacerlo dos veces no falla.

## 7. Fuera de este spec

Van después del piloto, en el spec 12: portafolio de cortes, calificaciones y recordatorio push.
