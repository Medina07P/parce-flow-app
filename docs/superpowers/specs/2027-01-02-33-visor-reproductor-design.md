# Spec 33: visor del portafolio con reproductor

Origen: hoy los videos del portafolio sacan al cliente de la página y solo se aceptan tres redes;
hay barberos que guardan su catálogo en Drive. Cambia la decisión del spec 12a, §3, de no tener
reproductor dentro de la página.

## 1. Decisiones

- Los videos se reproducen dentro de la página.
- Se pasa de un trabajo a otro deslizando o con flechas.
- Se suman Facebook y Drive (un enlace por archivo, no carpetas).
- La portada se trae sola cuando el sitio la entrega; si no, la sube el barbero.

## 2. Enlaces

| Sitio | Se acepta | Portada | Reproductor |
|---|---|---|---|
| YouTube | `watch?v=`, `youtu.be`, `shorts`, `live`, `embed` | Sola | `www.youtube-nocookie.com/embed/{id}` |
| TikTok | `/video/{id}`, `vm.` y `vt.tiktok.com`, y `/t/` | Sola | `www.tiktok.com/player/v1/{id}` |
| Instagram | `/p/`, `/reel/`, `/reels/`, `/tv/`, también tras el usuario, y `/share/` | La sube | `www.instagram.com/…/embed` |
| Facebook | videos y reels de `facebook.com`, `/share/` y `fb.watch` | La sube | `www.facebook.com/plugins/video.php` |
| Drive | `drive.google.com/file/d/{id}`, `file/u/{n}/d/{id}`, `open?id=` y `uc?id=` | Sola, o la sube | `drive.google.com/file/d/{id}/preview` |

- Una publicación nueva debe apuntar a una pieza: perfiles, canales, carpetas y otros sitios se
  rechazan con `enlace_no_valido` y un mensaje que dice qué sí se puede pegar.
- El archivo de Drive debe estar compartido con «cualquiera con el enlace»; el formulario lo dice.
  Puede ser foto o video.
- Valen los subdominios de cada sitio (`m.`, `web.`, `es-la.`…) y enlaces de hasta 500 caracteres.
- Un enlace corto de «Compartir» se guarda con la dirección completa: la que entregue el oEmbed de
  TikTok o, en TikTok, Instagram y Facebook, la del salto del propio enlace (máximo 3, sin salir de
  la red). Si no la entrega, se publica con el enlace pegado y «Abrir en …».
- Lo ya publicado no cambia. Si de su enlace no sale un reproductor, se ve la portada y «Abrir en …».

## 3. Visor

Se amplía el `Visor` de la página del barbero (`?trabajo=`): ocupa la pantalla, con el nombre para
volver y «Reservar con …» como hoy.

- Flechas anterior y siguiente, de al menos 44 px, fuera de la pieza; también las del teclado.
- Deslizar hacia los lados pasa de pieza. Sobre un video que ya se está reproduciendo, el gesto
  puede no llegar: lo recibe el reproductor. Para eso están las flechas.
- Muestra la posición («3 de 12») y el texto. En los extremos, la flecha queda deshabilitada.
- Se cierra con el enlace de volver, con Esc o con «atrás» del celular. Pasar de pieza no acumula
  historial.
- Un video muestra su portada con un botón «Reproducir». Solo entonces se carga el reproductor, y
  solo el de la pieza actual; al pasar a otra se quita.
- Siempre queda el enlace «Abrir en …», por si el video es privado o lo borraron.

## 4. Servidor y base de datos

- `domain`: `facebook` y `drive` entran a las redes, con sus dominios y la lectura del identificador.
- Migración nueva que amplía el `CHECK` de `publicacion.red`. La API anterior sigue funcionando.
- Un archivo de Drive se guarda como `tipo = 'video'` y `red = 'drive'`, porque la tabla exige red y
  enlace juntos. En pantalla dice «Drive», no «Video».
- Portada de Drive: `drive.google.com/thumbnail?id={id}`. Redirige, así que se permite **un solo
  salto** y solo a `lh3.googleusercontent.com`, con los mismos límites de tamaño y tiempo.

## 5. Seguridad y privacidad

- `frame-src` del Worker suma solo los cinco dominios de la tabla.
- El reproductor se arma con el identificador validado, nunca con la dirección pegada tal cual
  (en Facebook va como parámetro codificado).
- Los `iframe` llevan `sandbox` con lo mínimo que cada reproductor necesite.
- `/privacidad`: al reproducir un video, ese sitio puede guardar cookies y recibir datos del
  dispositivo. Sube la versión (y `AUTORIZACION_VERSION`).

## 6. Pruebas

- Dominio: cada forma de enlace da su red e identificador; se rechazan carpetas, perfiles, `http`
  y dominios parecidos.
- Portadas: la de Drive no sigue redirecciones a otro dominio ni más de una.
- Web: no hay `iframe` antes de «Reproducir»; al pasar de pieza desaparece; flechas, teclado,
  deslizar, posición y extremos.
- Worker: la política permite esos reproductores y ninguno más.
- `e2e/pantallas.spec.ts`: el visor a 360 px.
- A mano en producción o pruebas, con un enlace real de cada sitio, en Android y iPhone.

## 7. Por comprobar al programar

Dependen de terceros y no se han probado:

- La miniatura de Drive. Si no sirve, la portada se sube, como en Instagram.
- Que el oEmbed de TikTok acepte enlaces cortos y entregue el identificador.
- Qué permisos de `sandbox` pide cada reproductor.

## 8. Fuera de alcance

- Carpetas de Drive y otros sitios.
- Guardar videos en el servidor.
- El visor en la pantalla «Portafolio» del equipo.

La ayuda (`web/src/features/ayuda/temas.ts`) se actualiza con los sitios que se pueden pegar.
