# Plan: spec 13, la página de la barbería

> **Para quien ejecute:** usar `superpowers:executing-plans`, tarea por tarea, con TDD y un commit por tarea. Las casillas (`- [ ]`) marcan el avance.

**Objetivo:** el dueño pone logo, portada, descripción, dirección, redes y paleta; sus clientes los ven al reservar, en la cita y en la vista previa al compartir.

**Arquitectura:** las reglas viven en `domain`; un caso de uso nuevo, `PaginaLocal`, reutiliza el permiso de dueño y `AlmacenDeImagenes`; las columnas van en `barberia` con permisos por columna; las imágenes salen por `/v1/fotos/{nombre}`, así que la CSP no cambia. La paleta es un atributo `data-paleta` en la raíz que solo ponen las páginas del cliente.

**Tecnologías:** Rust (axum, sqlx), PostgreSQL con RLS, React, Tailwind, Vitest, Cloudflare Worker.

**Fuentes:** [spec 13](../specs/2026-12-30-13-pagina-barberia-design.md) y `docs/prototipos/13/pagina.html`, que manda en textos y aspecto.

**Rama:** `feature/pagina-barberia`, desde `develop` **con `fix/aviso-visible` y `fix/pagina-sin-horario` ya fusionadas** (tocan `PaginaBarbero` y los avisos). Al fusionarlas: `git merge origin/develop` en esta rama.

## Para decidir al aprobar

1. **Iniciales sin logo.** El prototipo las pinta sobre el primer color de la franja con texto oscuro; en `mora`, `corozo` y `orquidea` no alcanza 4,5 : 1. El plan: `chiva` sigue amarilla, como hoy, y las otras siete usan el acento con su texto, que sí está probado.
2. **Página del barbero al compartir.** El plan deja su foto como imagen (como hoy) y usa la portada o el logo solo si no tiene foto. El spec solo habla del enlace de reservas.

## Restricciones globales

- Logo: cuadrado de 512 px, JPEG, máximo 512 000 bytes. Portada: 1280 × 720 px, JPEG, máximo 512 000 bytes. Tipo real por contenido.
- Descripción hasta 200 caracteres; dirección hasta 120; enlace al mapa hasta 300, `https` de Google Maps o Waze; redes con las reglas del spec 12a.
- Paletas: `chiva` (predeterminada), `cafetal`, `guayacan`, `caribe`, `mora`, `corozo`, `orquidea`, `carbon`. Valor desconocido: `chiva`.
- Todo es opcional. Sin datos nuevos, las páginas públicas se ven como hoy.
- Solo el dueño ve y cambia «Mi página»; se comprueba en el servidor y en RLS.
- El panel y `/privacidad` conservan los colores de parce-flow.
- Errores: `dato_no_valido` con su campo (`descripcion_local`, `direccion`, `mapa`, `instagram`, `tiktok`, `youtube`, `facebook`, `paleta`) e `imagen_no_valida`.
- Cada cambio queda en la auditoría; al reemplazar o quitar una imagen se borra su archivo.
- Sin desplazamiento horizontal desde 320 px, controles de 44 px como mínimo, sin emojis (iconos `lucide-react`), confirmación con `Tostada` y el error junto al botón que se pulsó.
- En las pantallas, usar las skills `impeccable` y `frontend-design`.
- Antes de cada commit, en `backend/`: `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; en `web/`: `npm run lint`, `npm test`, `npm run build`. Prettier solo en lo tocado: `npx prettier --write --single-quote --print-width 100 <archivos>`.
- PostgreSQL local en el puerto 5433. No agregar `backend/.sqlx/` a ningún commit.
- Cada commit termina con `Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>`.

## Mapa de archivos

| Archivo | Responsabilidad |
|---|---|
| `backend/crates/domain/src/pagina.rs` (nuevo) | Textos, mapa y paleta |
| `backend/migrations/0012_pagina.sql` (nuevo) | Columnas, `CHECK` y permisos |
| `application/src/{puertos_pagina,pagina}.rs` (nuevos) | Casos de uso del dueño |
| `infrastructure/src/postgres/{pagina (nuevo),publico,enlace}.rs` | Consultas |
| `api/src/{pagina (nuevo),publico,enlace,openapi,lib,main}.rs` | Rutas |
| `web/src/features/pagina/` (nuevo) | «Mi página», marca del local y paleta |
| `web/src/features/equipo/{Recorte.tsx,foto.ts}` | Recorte con proporción |
| `web/worker/vistaPrevia.ts` | Imagen y descripción al compartir |

---

## Tarea 1: las reglas

**Archivos:** crear `domain/src/pagina.rs`; modificar `domain/src/lib.rs`.

**Produce:** `MAX_DESCRIPCION_LOCAL = 200`, `MAX_DIRECCION = 120`, `MAX_MAPA = 300`, `PALETAS: [&str; 8]`, `leer_texto_local(texto, max) -> Option<String>`, `leer_mapa(texto) -> Option<Option<String>>`, `paleta_valida(texto) -> bool`.

- [ ] **Paso 1:** escribir las pruebas y verlas fallar (`cargo test -p domain pagina`):

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_textos_se_recortan_y_tienen_tope() {
        assert_eq!(leer_texto_local("  Calle 5  ", 120), Some("Calle 5".into()));
        assert_eq!(leer_texto_local("", 120), Some(String::new()));
        assert!(leer_texto_local(&"ñ".repeat(200), 200).is_some());
        assert_eq!(leer_texto_local(&"a".repeat(201), 200), None);
        assert_eq!(leer_texto_local("a\u{7}", 200), None);
    }

    #[test]
    fn el_mapa_es_de_google_o_waze() {
        for url in [
            "https://maps.google.com/?q=1,2",
            "https://www.google.com/maps/place/x",
            "https://maps.app.goo.gl/abc",
            "https://goo.gl/maps/abc",
            "https://waze.com/ul?ll=1,2",
            "https://www.waze.com/ul",
            "https://ul.waze.com/ul",
        ] {
            assert_eq!(leer_mapa(url), Some(Some(url.into())), "{url}");
        }
        assert_eq!(leer_mapa("  "), Some(None));
        for url in [
            "http://maps.google.com/x",
            "https://www.google.com/search?q=maps",
            "https://www.google.com/mapsmalo",
            "https://goo.gl/abc",
            "https://waze.com.malo.co/",
            "https://malo.co/maps.google.com",
            "javascript:alert(1)",
        ] {
            assert_eq!(leer_mapa(url), None, "{url}");
        }
        let largo = format!("https://waze.com/{}", "a".repeat(300));
        assert_eq!(leer_mapa(&largo), None);
    }

    #[test]
    fn solo_las_ocho_paletas() {
        assert!(PALETAS.iter().all(|p| paleta_valida(p)));
        assert!(!paleta_valida("neon") && !paleta_valida(""));
    }
}
```

- [ ] **Paso 2:** implementar:

```rust
//! Lo que el dueño publica de su barbería (spec 13, §2).

use crate::perfil::dominio_https;

pub const MAX_DESCRIPCION_LOCAL: usize = 200;
pub const MAX_DIRECCION: usize = 120;
pub const MAX_MAPA: usize = 300;
pub const PALETAS: [&str; 8] = [
    "chiva", "cafetal", "guayacan", "caribe", "mora", "corozo", "orquidea", "carbon",
];

/// Recortado. `None` si es largo o trae caracteres de control (se admiten saltos de línea).
pub fn leer_texto_local(texto: &str, max: usize) -> Option<String> {
    let limpio = texto.trim();
    let raro = limpio.chars().any(|c| c.is_control() && c != '\n');
    (!raro && limpio.chars().count() <= max).then(|| limpio.to_owned())
}

/// `Some(None)` si está vacío; `None` si no es un enlace de mapa permitido.
pub fn leer_mapa(texto: &str) -> Option<Option<String>> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Some(None);
    }
    if texto.len() > MAX_MAPA {
        return None;
    }
    let dominio = dominio_https(texto)?;
    let resto = &texto["https://".len() + dominio.len()..];
    let de_mapas = resto == "/maps" || resto.starts_with("/maps/") || resto.starts_with("/maps?");
    let vale = match dominio.as_str() {
        "maps.google.com" | "maps.app.goo.gl" | "waze.com" | "www.waze.com" | "ul.waze.com" => true,
        "www.google.com" | "goo.gl" => de_mapas,
        _ => false,
    };
    vale.then(|| Some(texto.to_owned()))
}

pub fn paleta_valida(texto: &str) -> bool {
    PALETAS.contains(&texto)
}
```

- [ ] **Paso 3:** pruebas en verde y commit `feat: reglas de la página de la barbería`.

## Tarea 2: la base de datos

**Archivos:** crear `backend/migrations/0012_pagina.sql` e `infrastructure/tests/esquema_pagina.rs`.

- [ ] **Paso 1:** pruebas, al modo de `esquema_portafolio.rs`: un dueño cambia la página de su barbería; no la de otra (0 filas); un barbero no la cambia (0 filas); `parce_publico` lee las columnas nuevas y no puede escribirlas; una paleta desconocida viola el `CHECK`.
- [ ] **Paso 2:** migración (la política `barberia_ajustes` de `0003` ya limita el `UPDATE` al dueño):

```sql
-- La página de la barbería (spec 13).
ALTER TABLE barberia
  ADD COLUMN logo text,
  ADD COLUMN portada text,
  ADD COLUMN descripcion text NOT NULL DEFAULT '' CHECK (char_length(descripcion) <= 200),
  ADD COLUMN direccion text NOT NULL DEFAULT '' CHECK (char_length(direccion) <= 120),
  ADD COLUMN mapa text CHECK (char_length(mapa) <= 300),
  ADD COLUMN instagram text CHECK (char_length(instagram) <= 200),
  ADD COLUMN tiktok text CHECK (char_length(tiktok) <= 200),
  ADD COLUMN youtube text CHECK (char_length(youtube) <= 200),
  ADD COLUMN facebook text CHECK (char_length(facebook) <= 200),
  ADD COLUMN paleta text NOT NULL DEFAULT 'chiva' CHECK (paleta IN
    ('chiva', 'cafetal', 'guayacan', 'caribe', 'mora', 'corozo', 'orquidea', 'carbon'));

GRANT UPDATE (logo, portada, descripcion, direccion, mapa, instagram, tiktok, youtube,
              facebook, paleta) ON barberia TO parce_app;
GRANT SELECT (logo, portada, descripcion, direccion, mapa, instagram, tiktok, youtube,
              facebook, paleta) ON barberia TO parce_publico;
```

- [ ] **Paso 3:** `sqlx migrate run`, pruebas en verde y commit `feat: columnas de la página de la barbería`.

## Tarea 3: los casos de uso del dueño

**Archivos:** crear `application/src/{puertos_pagina,pagina}.rs`, `application/tests/pagina.rs` e `infrastructure/src/postgres/pagina.rs`; modificar los `lib.rs` y `postgres.rs`.

**Consume:** las funciones de la tarea 1; `Identidades::miembro`, `AlmacenDeImagenes`, `Redes`, `leer_enlace_de_red`, `TipoImagen`, `MAX_FOTO`.

**Produce:**

```rust
pub struct DatosPagina {
    pub descripcion: String,
    pub direccion: String,
    pub mapa: Option<String>,
    pub redes: Redes,
    pub paleta: String,
}
pub struct MiPagina {
    pub datos: DatosPagina,
    /// Nombres de archivo.
    pub logo: Option<String>,
    pub portada: Option<String>,
}
#[derive(Clone, Copy)]
pub enum ImagenLocal { Logo, Portada }

#[async_trait]
pub trait RepositorioPagina: Send + Sync {
    async fn ver(&self, m: &Miembro) -> Result<MiPagina, ErrorRepositorio>;
    async fn guardar(&self, m: &Miembro, datos: &DatosPagina) -> Result<(), ErrorRepositorio>;
    /// Devuelve el archivo que tenía antes.
    async fn cambiar_imagen(&self, m: &Miembro, cual: ImagenLocal, nombre: Option<&str>)
        -> Result<Option<String>, ErrorRepositorio>;
}

impl PaginaLocal {
    pub fn new(identidades: Arc<Identidades>, repositorio: Arc<dyn RepositorioPagina>,
               almacen: Arc<dyn AlmacenDeImagenes>) -> Self;
    pub async fn ver(&self, token: &str, barberia: Uuid) -> Result<MiPagina, ErrorAcceso>;
    pub async fn guardar(&self, token: &str, barberia: Uuid, datos: DatosPagina)
        -> Result<MiPagina, ErrorAcceso>;
    pub async fn poner(&self, token: &str, barberia: Uuid, cual: ImagenLocal, bytes: &[u8])
        -> Result<MiPagina, ErrorAcceso>;
    pub async fn quitar(&self, token: &str, barberia: Uuid, cual: ImagenLocal)
        -> Result<MiPagina, ErrorAcceso>;
}
```

- [ ] **Paso 1:** pruebas con repositorio y almacén de mentira: el barbero recibe `SinPermiso` en las cuatro operaciones; cada campo malo devuelve `DatoNoValido` con su nombre y no guarda nada; un archivo que no es imagen o pesa 512 001 bytes es `ImagenNoValida`; al reemplazar y al quitar se borra el archivo anterior; si el repositorio falla al poner, se borra el recién guardado.
- [ ] **Paso 2:** implementar. `poner` sigue la forma de `Catalogo::poner_foto`: guardar, cambiar, y borrar el viejo, o el nuevo si falló.
- [ ] **Paso 3:** repositorio de Postgres con `abrir(self, m)` y `cerrar(tx, m, accion, m.barberia_id)` como en `postgres/catalogo.rs`; acciones `pagina_cambiada`, `logo_cambiado`, `portada_cambiada`. Una prueba de integración guarda y vuelve a leer.
- [ ] **Paso 4:** commit `feat: casos de uso de Mi página`.

## Tarea 4: las rutas

**Archivos:** crear `api/src/pagina.rs` y `api/tests/pagina.rs`; modificar `api/src/{lib,main,openapi}.rs`, `api/tests/{rutas,aislamiento,contrato}.rs` según pidan, y `web/src/api/`.

**Produce:** `GET` y `PATCH /v1/barberias/{id}/pagina`; `PUT` y `DELETE` en `/pagina/logo` y `/pagina/portada`. Todas devuelven:

```rust
#[derive(Serialize, ToSchema)]
pub struct PaginaRespuesta {
    descripcion: String,
    direccion: String,
    mapa: Option<String>,
    instagram: Option<String>,
    tiktok: Option<String>,
    youtube: Option<String>,
    facebook: Option<String>,
    paleta: String,
    /// `/v1/fotos/{nombre}`.
    logo: Option<String>,
    portada: Option<String>,
}
```

`PATCH` recibe los mismos campos sin `logo` ni `portada`. Los `PUT` usan el extractor `Archivo` y el límite `MAX_CUERPO_FOTO`, como la foto del barbero.

- [ ] **Paso 1:** pruebas: el dueño guarda y lee; el barbero recibe 403; el dueño de otra barbería recibe la misma respuesta que en las demás rutas; enlace de otro dominio, 422 con `campo`.
- [ ] **Paso 2:** `pub fn pagina(casos: Arc<PaginaLocal>) -> Router` y sumarlo en `main.rs` junto a `api::portafolio`.
- [ ] **Paso 3:** `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato` y `npm run api:tipos` en `web/`.
- [ ] **Paso 4:** commit `feat: rutas de Mi página`.

## Tarea 5: lo que ve el cliente, en la API

**Archivos:** modificar `application/src/{puertos_reservas,enlace}.rs`, `infrastructure/src/postgres/{publico,enlace}.rs`, `api/src/{publico,enlace}.rs` y sus pruebas.

**Produce:** `GET /v1/publico/barberias/{slug}` suma `descripcion`, `direccion`, `mapa`, `instagram`, `tiktok`, `youtube`, `facebook`, `paleta`, `logo`, `portada`. `GET /v1/publico/cita` suma `logo`, `paleta`, `direccion`, `mapa`. Las imágenes van como nombre de archivo, igual que `foto` del barbero.

- [ ] **Paso 1:** ampliar las pruebas de `api/tests/publico.rs` y `enlace`: los datos llegan; sin ellos llegan vacíos y `paleta` es `chiva`; una barbería suspendida no entrega descripción, dirección, redes ni portada (sí nombre, logo y paleta, para que la página de «no recibe reservas» se reconozca).
- [ ] **Paso 2:** sumar los campos a `Local` y `CitaEnlace`, a las consultas y a las respuestas.
- [ ] **Paso 3:** contrato, tipos y commit `feat: la marca de la barbería en las rutas públicas`.

## Tarea 6: las paletas

**Archivos:** modificar `web/src/index.css`; crear `web/src/features/pagina/{paletas.ts,usePaleta.ts,paletas.test.ts}`.

**Produce:** `PALETAS: { id, nombre, franja: [string, string, string, string] }[]` y `usePaleta(paleta?: string): void`.

- [ ] **Paso 1:** prueba que lee `index.css` y comprueba, para las ocho en claro y oscuro: `--sobre-acento` sobre `--acento`, `--acento` sobre `--fondo` y sobre `--superficie`, y `--marca-texto` sobre `--marca-fondo`, todos ≥ 4,5 (fórmula de luminancia relativa de WCAG 2).
- [ ] **Paso 2:** añadir al final de `index.css`. La franja usa las variables `--chiva-*`, así que cada paleta las reemplaza:

```css
:root { --marca-fondo: var(--chiva-amarillo); --marca-texto: #16213a; }
:root[data-paleta]:not([data-paleta='chiva']) {
  --marca-fondo: var(--acento);
  --marca-texto: var(--sobre-acento);
}
:root[data-paleta='cafetal'] { --acento:#146c43; --sobre-acento:#ffffff; --chiva-amarillo:#2f9e5b; --chiva-azul:#146c43; --chiva-rojo:#c8372d; --chiva-verde:#f2b705; }
:root[data-paleta='cafetal'][data-tema='oscuro'] { --acento:#6fdca6; --sobre-acento:#0c2417; }
:root[data-paleta='guayacan'] { --acento:#855600; --sobre-acento:#ffffff; --chiva-amarillo:#ffd02e; --chiva-azul:#855600; --chiva-rojo:#4f7d1f; --chiva-verde:#b5561d; }
:root[data-paleta='guayacan'][data-tema='oscuro'] { --acento:#ffd34d; --sobre-acento:#231a00; }
:root[data-paleta='caribe'] { --acento:#00647a; --sobre-acento:#ffffff; --chiva-amarillo:#19b5c4; --chiva-azul:#00647a; --chiva-rojo:#ff7a59; --chiva-verde:#ffd166; }
:root[data-paleta='caribe'][data-tema='oscuro'] { --acento:#6bdcec; --sobre-acento:#05242b; }
:root[data-paleta='mora'] { --acento:#6b2f9c; --sobre-acento:#ffffff; --chiva-amarillo:#8e4bc4; --chiva-azul:#4c1f73; --chiva-rojo:#e0467c; --chiva-verde:#ffc21a; }
:root[data-paleta='mora'][data-tema='oscuro'] { --acento:#cfaaf7; --sobre-acento:#221036; }
:root[data-paleta='corozo'] { --acento:#a81f2d; --sobre-acento:#ffffff; --chiva-amarillo:#e0393e; --chiva-azul:#a81f2d; --chiva-rojo:#ffc21a; --chiva-verde:#38436c; }
:root[data-paleta='corozo'][data-tema='oscuro'] { --acento:#ffa0a6; --sobre-acento:#2b080c; }
:root[data-paleta='orquidea'] { --acento:#a02269; --sobre-acento:#ffffff; --chiva-amarillo:#e0559a; --chiva-azul:#a02269; --chiva-rojo:#168a5f; --chiva-verde:#ffc21a; }
:root[data-paleta='orquidea'][data-tema='oscuro'] { --acento:#ffa3ce; --sobre-acento:#2e081c; }
:root[data-paleta='carbon'] { --acento:#2b2f38; --sobre-acento:#ffffff; --chiva-amarillo:#c9a227; --chiva-azul:#4a505e; --chiva-rojo:#8b93a7; --chiva-verde:#2b2f38; }
:root[data-paleta='carbon'][data-tema='oscuro'] { --acento:#e6e9f0; --sobre-acento:#16181d; }
```

- [ ] **Paso 3:**

```ts
import { useEffect } from 'react';

/** Pinta la paleta de la barbería mientras se ve su página; al salir, vuelve la de parce-flow. */
export function usePaleta(paleta?: string) {
  useEffect(() => {
    if (!paleta) return;
    document.documentElement.dataset.paleta = paleta;
    return () => {
      delete document.documentElement.dataset.paleta;
    };
  }, [paleta]);
}
```

- [ ] **Paso 4:** commit `feat: las ocho paletas`.

## Tarea 7: «Mi página», datos y colores

**Archivos:** crear `web/src/features/pagina/{MiPagina.tsx,MiPagina.test.tsx,Paletas.tsx}`; modificar `App.tsx` (ruta `/b/:slug/mi-pagina`), `features/panel/Panel.tsx` (renglón «Mi página», «Logo, portada, datos y colores», solo dueño, antes de «Ajustes») y `componentes/Mensaje.tsx`.

Mensajes nuevos en `CAMPOS` (los de las redes ya existen):

| Campo | Texto |
|---|---|
| `descripcion_local` | La descripción admite hasta 200 caracteres. |
| `direccion` | La dirección admite hasta 120 caracteres. |
| `mapa` | Pega el enlace de Google Maps o Waze, empezando por https:// |
| `paleta` | Elige uno de los colores de la lista. |

- [ ] **Paso 1:** pruebas: el dueño ve el renglón y el barbero no; el formulario llega lleno; «Guardar página» manda los campos (redes y mapa vacíos como `null`) y muestra «Página guardada.»; un 422 sale junto al botón.
- [ ] **Paso 2:** pantalla según `miPagina()` del prototipo: «Ver página», descripción con contador, dirección, enlace al mapa con su ayuda, redes, muestras de paleta (radios) y «Guardar página».
- [ ] **Paso 3:** commit `feat: pantalla Mi página`.

## Tarea 8: logo y portada

**Archivos:** modificar `features/equipo/{foto.ts,foto.test.ts,Recorte.tsx}` y `features/pagina/MiPagina.tsx`.

**Produce:** `areaDeRecorte(ancho, alto, zoom, proporcion = 1) -> { x, y, ancho, alto }`, `exportarFoto(imagen, zoom, salida = { ancho: 512, alto: 512 }) -> Promise<Blob>` y `Recorte` con `salida` y `titulo` opcionales. La foto del barbero sigue igual.

- [ ] **Paso 1:** prueba del área: una imagen de 4000 × 3000 a 16:9 da `{ x: 0, y: 375, ancho: 4000, alto: 2250 }`; una de 1000 × 2000 cuadrada da `{ x: 0, y: 500, ancho: 1000, alto: 1000 }`; con `zoom` 2, la mitad y centrada.
- [ ] **Paso 2:** generalizar. Si la portada pasa de 512 000 bytes a calidad 0,85, bajar de a 0,1 hasta que quepa (prueba con `toBlob` de mentira).
- [ ] **Paso 3:** en «Mi página», las dos secciones `subir()` del prototipo, con «Cambiar», «Quitar», «Logo quitado», «Portada quitada» y «Sin logo, tus clientes ven las iniciales.».
- [ ] **Paso 4:** commit `feat: logo y portada de la barbería`.

## Tarea 9: las páginas del cliente

**Archivos:** crear `features/pagina/{Marca.tsx,DatosLocal.tsx}`; modificar `features/reserva/{Encabezado,Reservar}.tsx`, `features/barbero/PaginaBarbero.tsx`, `features/cita/Cita.tsx` y sus pruebas.

**Produce:** `Marca({ nombre, logo, grande? })` (logo o iniciales sobre `--marca-fondo`), `Encabezado({ nombre, logo? })` y `DatosLocal({ nombre, descripcion, direccion, mapa, redes })`.

- [ ] **Paso 1:** pruebas: con datos, la reserva muestra portada, logo, descripción, dirección, «Cómo llegar» (`target="_blank"`, `rel="noopener noreferrer"`) y redes; sin ellos no aparece ninguno de esos elementos; `data-paleta` se pone en las tres páginas públicas y se quita al salir; `/privacidad` no lo tiene.
- [ ] **Paso 2:** componentes según `reservas()` y `cita()` del prototipo. En la reserva con portada, el encabezado no repite logo y nombre. La portada lleva `aspect-video` y `object-cover` para que la página no salte al cargar.
- [ ] **Paso 3:** commit `feat: el cliente ve la página de la barbería`.

## Tarea 10: compartir, pantallas y documentos

**Archivos:** modificar `web/worker/{vistaPrevia.ts,vistaPrevia.test.ts}`, `web/e2e/{pantallas.spec.ts,vitrina.tsx,datos.ts}`, el spec 13 y `docs/superpowers/pendientes.md`.

- [ ] **Paso 1:** pruebas del Worker: en `/b/{slug}`, `og:image` es la portada, o el logo, y `og:description` la descripción, escapada; sin ellos, como hoy.
- [ ] **Paso 2:** sumar a `Portada` los campos `descripcion`, `logo`, `portada` y aplicar la decisión 2.
- [ ] **Paso 3:** en `pantallas.spec.ts`, añadir `${B}/mi-pagina` y las páginas públicas con portada, logo, descripción de 200 caracteres sin espacios, dirección larga y las cuatro redes. `npx playwright test e2e/pantallas.spec.ts` y `npm run e2e` (con la API y `web/e2e/sembrar.sql`).
- [ ] **Paso 4:** anotar en el spec las dos decisiones, quitar la fila del spec 13 de `pendientes.md`, commit `docs: spec 13 terminado`.
- [ ] **Paso 5:** revisión de código de la rama completa, subirla y dar título y descripción del PR.

## Cobertura del spec

| Spec 13 | Tarea |
|---|---|
| §2 datos del dueño | 1–4, 7, 8 |
| §3 lo que ve el cliente | 5, 9, 10 |
| §4 paletas | 6 |
| §5 datos, API y permisos | 2–5 |
| §6 pruebas | en cada tarea |
