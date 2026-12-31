# Spec 13: La página de la barbería

**Fecha:** 2026-12-30 · **Estado:** diseño aprobado el 2026-12-30; [prototipo](../../prototipos/13/pagina.html) en revisión. Entra antes de producción, después del [portafolio](2026-12-30-12a-perfil-portafolio-design.md).

Amplía el [spec 07c](2026-12-26-07c-reservas-design.md). Reemplaza lo que el spec 12a §7 dejaba fuera: logo y colores por barbería.

## 1. Requisitos

- **RF-37** El dueño pone logo y foto de portada a su barbería.
- **RF-38** El dueño publica una descripción, la dirección con un enlace al mapa y las redes de la barbería.
- **RF-39** El dueño elige una paleta de colores para las páginas que ven sus clientes.
- **RF-40** Al compartir el enlace de reservas, la vista previa usa la portada o el logo.

## 2. Lo que configura el dueño

En el panel, «Más» suma el renglón **«Mi página»**, solo para el dueño. El nombre y el WhatsApp siguen en «Ajustes».

| Dato | Regla |
|---|---|
| Logo | Cuadrado de 512 px, JPEG, máximo 500 KB, con el recorte de la foto de perfil |
| Portada | 16:9, 1280 × 720 px, JPEG, máximo 500 KB, con recorte |
| Descripción | Hasta 200 caracteres |
| Dirección | Hasta 120 caracteres |
| Enlace al mapa | `https` de Google Maps o Waze, hasta 300 caracteres |
| Redes | Instagram, TikTok, Facebook y YouTube, con las reglas del spec 12a |
| Paleta | Una de ocho; `chiva` es la predeterminada |

Todo es opcional. Sin logo se muestran las iniciales; sin portada, la página empieza en el nombre, como hoy.

Dominios del mapa: `maps.google.com`, `www.google.com/maps/…`, `maps.app.goo.gl`, `goo.gl/maps/…`, `waze.com`, `www.waze.com` y `ul.waze.com`.

## 3. Lo que ve el cliente

| Página | Cambia |
|---|---|
| Reservas `/b/{slug}` | Portada, logo, nombre, descripción, dirección con «Cómo llegar», redes y paleta |
| Barbero `/b/{slug}/con/{barbero}` | Logo y paleta |
| Cita `/c` | Logo, paleta, dirección y «Cómo llegar» |
| Vista previa al compartir | Imagen: la portada o, sin ella, el logo. Texto: la descripción |

El panel conserva los colores de parce-flow. La página `/privacidad` también.

No se incrusta un mapa, así que la CSP no cambia.

Decisiones tomadas al planear:

- Sin logo, las iniciales van en amarillo con `chiva` y en el color de acento con las otras siete paletas.
- Al compartir la página de un barbero va su foto; la portada o el logo solo si no tiene.

## 4. Paletas

Una paleta cambia **solo** el color de acento (botones, enlaces, foco) y los cuatro colores de la franja de chiva. Fondos, textos y bordes son los mismos en las ocho.

`chiva`, `cafetal`, `guayacan`, `caribe`, `mora`, `corozo`, `orquidea` y `carbon`. Los valores salen del prototipo aprobado.

Cada una tiene versión clara y oscura. Una prueba comprueba en las dos:

- texto del botón sobre el acento, mínimo 4,5 : 1;
- acento como texto sobre el fondo y sobre la superficie, mínimo 4,5 : 1.

La paleta se aplica con un atributo `data-paleta` en la raíz, solo en las páginas públicas. Un valor desconocido se ve como `chiva`.

## 5. Datos, API y permisos

Columnas nuevas en `barberia`: `logo`, `portada`, `descripcion`, `direccion`, `mapa`, `instagram`, `tiktok`, `youtube`, `facebook` y `paleta`, con sus `CHECK` y permisos por columna para los roles de la API y público.

| Método y ruta (`/v1`) | Acceso |
|---|---|
| `GET`, `PATCH /barberias/{id}/pagina` | Dueño |
| `PUT`, `DELETE /barberias/{id}/pagina/logo` y `/portada` | Dueño |
| `GET /publico/barberias/{slug}` (suma los datos nuevos) | Público, con límite de frecuencia |
| `GET /publico/cita` (suma logo, paleta, dirección y mapa) | Con el código de la cita |

Errores: `dato_no_valido` con su campo e `imagen_no_valida`. Las imágenes usan `AlmacenDeImagenes` y la comprobación del tipo por contenido; al reemplazar o quitar una se borra su archivo. Cada cambio queda en la auditoría.

## 6. Pruebas

- Un barbero no ve ni cambia «Mi página»; un dueño no toca la de otra barbería (también en RLS).
- Se rechazan enlaces de otros dominios, `http`, textos largos, paletas desconocidas y archivos que no son imagen.
- El contraste de las ocho paletas en claro y oscuro.
- La vista previa escapa la descripción.
- Las páginas públicas sin ningún dato nuevo se ven como hoy.

## 7. Fuera de este spec

Color libre, tipografías, orden de las secciones, galería del local, horario de atención publicado, mapa incrustado y colores en el panel.
