# Spec 12a: Perfil público y portafolio del barbero

**Fecha:** 2026-12-30 · **Estado:** aprobado el 2026-12-30. Entra antes de producción.

Amplía el [spec 07f](2026-12-26-07f-perfil-barbero-enlace-cita-design.md). Es la primera parte del spec 12; siguen 12b (calificaciones) y 12c (recordatorio push), que se muestran o se enganchan aquí.

## 1. Requisitos

- **RF-33** Cada barbero tiene una página pública con dirección propia que puede compartir.
- **RF-34** La página muestra especialidades y redes, además de la foto y la descripción.
- **RF-35** El barbero publica en su portafolio fotos de sus cortes y enlaces a videos.
- **RF-36** Al compartir por WhatsApp la página de un barbero o la de reservas, aparece una vista previa con nombre e imagen.

## 2. La página

### Dirección

`parceflow.com/b/{barberia}/con/{barbero}`, por ejemplo `/b/el-corte/con/juan`.

- El identificador del barbero se genera de su nombre y es único dentro de la barbería. Si se repite, se añade un número.
- No cambia al editar el nombre, para no romper enlaces compartidos.
- El tramo `/con/` evita que choque con las rutas del panel (`/b/{barberia}/perfil`, `/clientes`, etc.).
- La migración lo genera para los barberos que ya existen.

### Contenido

Foto (o iniciales), nombre, descripción, especialidades, redes, portafolio y el botón **«Reservar con {nombre}»**, que abre la reserva con ese barbero ya elegido. En la reserva, cada tarjeta de barbero suma «Ver trabajos».

Un barbero inactivo, inexistente, o de una barbería que no recibe reservas (suspendida o vencida) recibe la misma respuesta: la página no está disponible.

Un barbero activo sin horario o sin servicios sí tiene página, con su perfil y sus trabajos, pero sin el botón de reservar.

### Especialidades

Etiquetas libres con sugerencias («Degradado», «Barba», «Diseños»…). Máximo 6, de hasta 24 caracteres, sin repetidas.

### Redes

Instagram, TikTok, Facebook y YouTube, todas opcionales. Solo se aceptan direcciones `https` del dominio de cada red.

### Vista previa al compartir

El Worker añade título, descripción e imagen (Open Graph) al HTML de `/b/{barberia}` y `/b/{barberia}/con/{barbero}`, con los datos de la API. Si la API no responde, entrega la página sin ellos. Los valores se escapan antes de insertarlos.

## 3. El portafolio

Hasta **30 publicaciones** por barbero, entre fotos y videos, con las más recientes primero. No se reordenan a mano.

| Tipo | Qué se sube | Portada |
|---|---|---|
| Foto | Imagen que el navegador reduce a 1080 px de lado mayor y JPEG, máximo 500 KB | La misma foto |
| Video de YouTube o TikTok | El enlace | El servidor la obtiene y guarda una copia |
| Video de Instagram | El enlace y una imagen de portada | La que se sube |

- Cada publicación admite un texto opcional de hasta 80 caracteres.
- Tocar un video abre su red social; no hay reproductor dentro de la página, así que la CSP no cambia.
- La copia propia de la portada evita que el enlace a la miniatura caduque.
- Si no se puede obtener la portada automática, se pide subirla, como en Instagram.
- Para obtenerla, el servidor consulta solo el oEmbed de YouTube o de TikTok, descarga la imagen solo de sus dominios, con límite de tamaño y de tiempo, y sin seguir redirecciones a otros sitios.
- Las imágenes usan el puerto `AlmacenDeImagenes` y las mismas comprobaciones que la foto de perfil (tipo real por contenido). Al quitar una publicación se borra su archivo.

## 4. Permisos y datos personales

| Acción | Barbero | Dueño |
|---|---|---|
| Especialidades, redes y portafolio | Solo los suyos | Los de todos |

Cada caso de uso comprueba el permiso en el servidor.

Antes de su primera publicación en una barbería, quien sube confirma que **tiene permiso de las personas que aparecen**. Se guarda quién confirmó y cuándo. Subidas, borrados y esa confirmación quedan en la auditoría.

La política de datos debe informar de las fotos publicadas, de cómo pedir que se quiten y de que los enlaces a redes llevan a sitios de terceros.

## 5. Contrato de la API (`/v1`)

| Método y ruta | Acceso |
|---|---|
| `PATCH /barberias/{id}/barberos/{barbero}/perfil` (suma especialidades y redes) | Dueño; barbero solo el suyo |
| `GET`, `POST /barberias/{id}/barberos/{barbero}/portafolio` | Dueño; barbero solo el suyo |
| `DELETE /barberias/{id}/barberos/{barbero}/portafolio/{publicacion}` | Dueño; barbero solo el suyo |
| `GET /publico/barberias/{slug}/barberos/{barbero}` | Público, con límite de frecuencia |

Errores nuevos: `portafolio_lleno` (409), `enlace_no_valido` (422), `permiso_de_imagen_requerido` (422) y `portada_requerida` (422). Las imágenes reutilizan `imagen_no_valida`.

## 6. Pruebas

- Un barbero no cambia el perfil ni el portafolio de otro; nadie el de otra barbería (también en RLS).
- No entra la publicación 31, ni con dos subidas simultáneas.
- Se rechazan enlaces de otros dominios, `http` y archivos que no son imagen.
- La obtención de portadas no alcanza direcciones fuera de los dominios permitidos.
- La página de un barbero inactivo o de una barbería suspendida no expone datos.
- La vista previa escapa nombres con comillas o etiquetas.
- De extremo a extremo: abrir la página y reservar con ese barbero.

## 7. Fuera de este spec

Calificaciones (12b), notificaciones (12c), reordenar publicaciones, reproductor dentro de la página y colores o logo por barbería.

Antes de programar las pantallas se hace el prototipo ([spec 05](2026-12-25-05-experiencia-usuario-design.md) §9).
