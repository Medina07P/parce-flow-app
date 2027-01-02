# Spec 34: publicar enlaces de cualquier sitio

Origen: los barberos guardan sus videos en muchos lugares (bancos como Pexels, un servidor propio,
otras redes). Amplía el [spec 33](2027-01-02-33-visor-reproductor-design.md): deja de rechazar los
sitios que no son YouTube, TikTok, Instagram, Facebook o Drive.

## 1. Qué pasa con cada enlace

| Enlace | Portada | En el visor |
|---|---|---|
| De los cinco sitios del spec 33 | Como hoy | Como hoy |
| Archivo de video (la ruta termina en `.mp4` o `.webm`) | La sube el barbero | «Reproducir», dentro de la página |
| Página que anuncia su video o su reproductor | Sola si la entrega; si no, la sube | «Reproducir», dentro de la página |
| Cualquier otra página o imagen | Sola si la entrega; si no, la sube | Portada y «Abrir en {sitio}» |

- Solo `https`, con nombre de dominio: no direcciones IP, `localhost` ni puertos distintos de 443.
- Los cinco sitios conocidos siguen pidiendo una pieza: un perfil o una carpeta de ellos se rechaza.
- El límite del enlace sube de 200 a 500 caracteres.
- `{sitio}` es el dominio sin `www.` (por ejemplo, «pexels.com»).
- El reproductor de otro sitio es el que la propia página anuncia para eso: primero un archivo
  (`og:video` de tipo `video/mp4` o `video/webm`) y, si no, un reproductor (`twitter:player` u
  `og:video` de tipo `text/html`). La página entera nunca se incrusta.
- La portada y el reproductor se averiguan al publicar y se guardan.

## 2. Portada de otros sitios

El servidor pide el enlace y:

- si responde una imagen JPEG, PNG o WebP de hasta 1 MiB, esa es la portada;
- si responde HTML, usa su `og:image` (o `twitter:image`), con las mismas condiciones;
- en cualquier otro caso pide que la suba (`portada_requerida`, como hoy).

Varios sitios bloquean estas consultas; entonces se sube y no es un error.

## 3. Seguridad

Es la primera vez que el servidor entra a una dirección que elige quien publica.

- Solo se conecta a direcciones IP públicas. Se comprueba la dirección ya resuelta, la misma a la que
  se conecta, para que un dominio no apunte a la red interna ni al servidor de metadatos de Google.
- Cada salto (máximo 3) se comprueba igual.
- Sin cookies ni cabeceras nuestras; 5 segundos; como mucho 1 MiB de imagen y 512 KiB de HTML.
- El Worker pasa a `media-src 'self' https:` y `frame-src https:`.
- Un archivo va en `<video>`. El reproductor de otro sitio va en un `iframe` que solo puede ejecutar
  lo suyo: sin ventanas nuevas, sin formularios y sin mover nuestra página.
- Riesgo aceptado: dentro de ese recuadro manda el otro sitio. Quien publica es alguien del equipo.
- `/privacidad`: al reproducir o abrir un enlace, ese servidor recibe datos del dispositivo.

## 4. Servidor y base de datos

- Red nueva `web`. La migración 0038 la admite, amplía el límite de `enlace` a 500 y guarda el
  reproductor y si es un archivo.
- La API anterior no conoce `web`: como con Facebook y Drive, volver atrás rompería esos portafolios.

## 5. Pruebas

- Dominio: qué se acepta y qué no; archivo de video frente a página.
- Portadas: imagen directa, `og:image`, y que no entre a direcciones privadas ni por redirección.
- Web: `<video>` o `iframe` solo tras «Reproducir»; «Abrir en {sitio}» si no hay ninguno.
- A mano en pruebas: un enlace de Pexels, uno de un `.mp4` y uno de una página con `og:image`.

## 6. Fuera de alcance

- Sacar la portada de un fotograma del video.
- Reproductores que una página no anuncie.
- Guardar los videos en nuestro servidor.
