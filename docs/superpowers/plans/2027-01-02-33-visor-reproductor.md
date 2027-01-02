# Visor del portafolio con reproductor: plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Que los trabajos del portafolio (YouTube, TikTok, Instagram, Facebook y Drive) se vean y reproduzcan dentro de la página, pasando de uno a otro ([spec 33](../specs/2027-01-02-33-visor-reproductor-design.md)).

**Architecture:** `domain` es el único que interpreta enlaces: valida que apunten a una pieza y arma la dirección del reproductor. La API la entrega en un campo nuevo `reproductor`; la web solo la pone en un `iframe` cuando se toca «Reproducir». Las portadas se siguen trayendo en `infrastructure`.

**Tech Stack:** Rust (Axum, sqlx, reqwest), React con react-router, Vitest, Playwright, Cloudflare Worker.

## Global Constraints

- Interfaz en español, de tú. Iconos SVG o badges; nunca emojis.
- Primero el celular: 360 px y controles de al menos 44 px.
- El reproductor se arma con el identificador validado, nunca con la dirección pegada tal cual.
- `frame-src` suma solo `www.youtube-nocookie.com`, `www.tiktok.com`, `www.instagram.com`, `www.facebook.com` y `drive.google.com`.
- Portada de Drive: un solo salto y solo a `lh3.googleusercontent.com`.
- Lo ya publicado no cambia: no se valida de nuevo al leerlo.
- Una migración publicada no se edita.
- `web/` sin Prettier.
- Rama `feature/catalogo-reproductor`. Commits locales por tarea; se sube una sola vez al final.
- Los comandos de `cargo` van en `backend/` con la base local encendida; los de `npm`, en `web/`.

## Lo comprobado el 2027-01-02

- El oEmbed de TikTok respondió **sin `thumbnail_url` ni `author_url`** (tres videos, desde Colombia). Trae `embed_product_id`. Por eso: la miniatura es opcional (si falta, el barbero la sube) y el enlace corto se completa como `https://www.tiktok.com/@/video/{id}`, que respondió 200 y que el oEmbed reconoce.
- `https://www.tiktok.com/player/v1/{id}` responde 200.
- Sin probar: enlaces `vm.tiktok.com` en el oEmbed, la miniatura de Drive y los permisos de `sandbox` (tarea 8).

---

### Task 1: Dominio — leer enlaces y armar el reproductor

**Files:**
- Modify: `backend/crates/domain/src/portafolio.rs`
- Modify: `backend/crates/domain/src/lib.rs:75` (reexportar)
- Modify: `backend/crates/infrastructure/src/portadas.rs` (solo para que compile)

**Interfaces:**
- Produces: `RedVideo::{Facebook, Drive}` (códigos `facebook`, `drive`); `leer_video(&str) -> Option<(RedVideo, String)>`; `reproductor(red: RedVideo, enlace: &str) -> Option<String>`; `id_de_drive(enlace: &str) -> Option<String>`; `enlace_de_tiktok(id: &str) -> Option<String>`; `portada_permitida(RedVideo, &str) -> bool`.

- [ ] **Step 1: Escribir las pruebas que fallan** (dentro del `mod tests` de `portafolio.rs`)

```rust
    #[test]
    fn arma_el_reproductor_con_el_identificador() {
        for (url, red, esperado) in [
            (
                "https://youtu.be/dQw4w9WgXcQ?si=x",
                RedVideo::YouTube,
                "https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ",
            ),
            (
                "https://m.youtube.com/watch?app=m&v=a_b-1#t",
                RedVideo::YouTube,
                "https://www.youtube-nocookie.com/embed/a_b-1",
            ),
            (
                "https://youtube.com/shorts/abc",
                RedVideo::YouTube,
                "https://www.youtube-nocookie.com/embed/abc",
            ),
            (
                "https://www.tiktok.com/@juan.co/video/123?is_from_webapp=1",
                RedVideo::TikTok,
                "https://www.tiktok.com/player/v1/123",
            ),
            (
                "https://www.instagram.com/reel/Ab_1/?igsh=x",
                RedVideo::Instagram,
                "https://www.instagram.com/reel/Ab_1/embed",
            ),
            (
                "https://m.facebook.com/reel/99",
                RedVideo::Facebook,
                "https://www.facebook.com/plugins/video.php?href=https%3A%2F%2Fwww.facebook.com%2Freel%2F99&show_text=false",
            ),
            (
                "https://www.facebook.com/watch/?v=99&ref=x",
                RedVideo::Facebook,
                "https://www.facebook.com/plugins/video.php?href=https%3A%2F%2Fwww.facebook.com%2Fwatch%2F%3Fv%3D99&show_text=false",
            ),
            (
                "https://www.facebook.com/la.barberia/videos/mi-corte/99/",
                RedVideo::Facebook,
                "https://www.facebook.com/plugins/video.php?href=https%3A%2F%2Fwww.facebook.com%2Fla.barberia%2Fvideos%2F99&show_text=false",
            ),
            (
                "https://www.facebook.com/share/v/Ab1/",
                RedVideo::Facebook,
                "https://www.facebook.com/plugins/video.php?href=https%3A%2F%2Fwww.facebook.com%2Fshare%2Fv%2FAb1&show_text=false",
            ),
            (
                "https://fb.watch/Ab_1/",
                RedVideo::Facebook,
                "https://www.facebook.com/plugins/video.php?href=https%3A%2F%2Ffb.watch%2FAb_1%2F&show_text=false",
            ),
            (
                "https://drive.google.com/file/d/1AbCdEfGhIjKlMn/view?usp=sharing",
                RedVideo::Drive,
                "https://drive.google.com/file/d/1AbCdEfGhIjKlMn/preview",
            ),
            (
                "https://drive.google.com/open?id=1AbCdEfGhIjKlMn",
                RedVideo::Drive,
                "https://drive.google.com/file/d/1AbCdEfGhIjKlMn/preview",
            ),
        ] {
            assert_eq!(leer_video(url), Some((red, url.into())), "{url}");
            assert_eq!(reproductor(red, url).as_deref(), Some(esperado), "{url}");
        }
    }

    #[test]
    fn lo_que_no_es_una_pieza_se_rechaza() {
        for url in [
            "https://youtube.com/@juan",
            "https://youtube.com/playlist?list=abc",
            "https://youtube.com/watch?v=a%22b",
            "https://www.tiktok.com/@juan",
            "https://vm.tiktok.com/",
            "https://instagram.com/juan",
            "https://facebook.com/juan",
            "https://facebook.com/watch",
            "https://facebook.com/juan/videos",
            "https://drive.google.com/drive/folders/1AbCdEfGhIjKlMn",
            "https://drive.google.com/file/d/corto/view",
            "http://drive.google.com/file/d/1AbCdEfGhIjKlMn/view",
            "https://drive.google.com.malo.co/file/d/1AbCdEfGhIjKlMn/view",
            "https://docs.google.com/file/d/1AbCdEfGhIjKlMn/view",
        ] {
            assert_eq!(leer_video(url), None, "{url}");
        }
    }

    #[test]
    fn el_enlace_corto_de_tiktok_se_acepta_sin_reproductor() {
        let corto = "https://vm.tiktok.com/ZMabc/";
        assert_eq!(leer_video(corto), Some((RedVideo::TikTok, corto.into())));
        assert_eq!(reproductor(RedVideo::TikTok, corto), None);
        assert_eq!(
            enlace_de_tiktok("123").as_deref(),
            Some("https://www.tiktok.com/@/video/123")
        );
        for malo in ["", "12a", "1/../2"] {
            assert_eq!(enlace_de_tiktok(malo), None, "{malo}");
        }
    }
```

Y en `las_portadas_solo_vienen_de_su_red`, al final:

```rust
        assert!(portada_permitida(
            RedVideo::Drive,
            "https://lh3.googleusercontent.com/d/a=w800"
        ));
        for url in [
            "https://drive.google.com/thumbnail?id=a",
            "https://accounts.google.com/login",
            "https://lh3.googleusercontent.com.malo.co/a",
        ] {
            assert!(!portada_permitida(RedVideo::Drive, url), "{url}");
        }
        assert!(!portada_permitida(
            RedVideo::Facebook,
            "https://lh3.googleusercontent.com/a"
        ));
```

- [ ] **Step 2: Ver que fallan**

Run: `cargo test -p domain portafolio`
Expected: error de compilación, no existen `reproductor`, `enlace_de_tiktok` ni `RedVideo::Drive`.

- [ ] **Step 3: Implementar**

Enum, `TODAS`, `codigo` y `dominios`:

```rust
pub enum RedVideo {
    YouTube,
    TikTok,
    Instagram,
    Facebook,
    Drive,
}

    const TODAS: [Self; 5] = [
        Self::YouTube,
        Self::TikTok,
        Self::Instagram,
        Self::Facebook,
        Self::Drive,
    ];
    // en codigo():
            Self::Facebook => "facebook",
            Self::Drive => "drive",
    // en dominios():
            Self::Facebook => &[
                "facebook.com",
                "www.facebook.com",
                "m.facebook.com",
                "fb.watch",
            ],
            Self::Drive => &["drive.google.com"],
```

Reemplazar `leer_video` y añadir lo demás:

```rust
/// Lo que va tras el dominio, separado en partes de la ruta y consulta.
fn partir(red: RedVideo, enlace: &str) -> Option<(String, Vec<&str>, &str)> {
    let dominio = dominio_https(enlace)?;
    if !red.dominios().contains(&dominio.as_str()) {
        return None;
    }
    let resto = &enlace["https://".len() + dominio.len()..];
    let resto = resto.split('#').next().unwrap_or_default();
    let (ruta, consulta) = resto.split_once('?').unwrap_or((resto, ""));
    let partes = ruta.split('/').filter(|p| !p.is_empty()).collect();
    Some((dominio, partes, consulta))
}

fn es_codigo(texto: &str, minimo: usize, maximo: usize) -> bool {
    (minimo..=maximo).contains(&texto.len())
        && texto
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn es_numero(texto: &str) -> bool {
    (1..=25).contains(&texto.len()) && texto.bytes().all(|b| b.is_ascii_digit())
}

/// Lo que identifica la pieza; `None` si es un perfil, un canal, una carpeta u otra cosa.
/// En Facebook es la dirección rehecha, porque su reproductor pide una.
fn pieza(red: RedVideo, enlace: &str) -> Option<String> {
    let (dominio, partes, consulta) = partir(red, enlace)?;
    let parametro = |nombre: &str| {
        consulta
            .split('&')
            .filter_map(|p| p.split_once('='))
            .find(|(n, _)| *n == nombre)
            .map(|(_, valor)| valor)
    };
    match red {
        RedVideo::YouTube => match (dominio.as_str(), partes.as_slice()) {
            ("youtu.be", [id]) => Some(*id),
            ("youtu.be", _) => None,
            (_, ["shorts", id]) => Some(*id),
            (_, ["watch"]) => parametro("v"),
            _ => None,
        }
        .filter(|id| es_codigo(id, 1, 64))
        .map(str::to_owned),
        RedVideo::TikTok => match partes.as_slice() {
            [usuario, "video", id] if usuario.starts_with('@') && es_numero(id) => {
                Some((*id).to_owned())
            }
            _ => None,
        },
        RedVideo::Instagram => match partes.as_slice() {
            [tipo @ ("p" | "reel" | "tv"), id] if es_codigo(id, 1, 64) => {
                Some(format!("{tipo}/{id}"))
            }
            _ => None,
        },
        RedVideo::Facebook => {
            let es_pagina = |p: &str| {
                p.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            };
            let ruta = match (dominio.as_str(), partes.as_slice()) {
                ("fb.watch", [codigo]) if es_codigo(codigo, 1, 64) => {
                    return Some(format!("https://fb.watch/{codigo}/"));
                }
                ("fb.watch", _) => return None,
                (_, ["reel", id]) if es_numero(id) => format!("reel/{id}"),
                (_, ["watch"]) => format!("watch/?v={}", parametro("v").filter(|v| es_numero(v))?),
                (_, [pagina, "videos", .., id]) if es_pagina(pagina) && es_numero(id) => {
                    format!("{pagina}/videos/{id}")
                }
                (_, ["share", tipo @ ("v" | "r"), codigo]) if es_codigo(codigo, 1, 64) => {
                    format!("share/{tipo}/{codigo}")
                }
                _ => return None,
            };
            Some(format!("https://www.facebook.com/{ruta}"))
        }
        RedVideo::Drive => match partes.as_slice() {
            ["file", "d", id, ..] => Some(*id),
            ["open"] => parametro("id"),
            _ => None,
        }
        .filter(|id| es_codigo(id, 10, 80))
        .map(str::to_owned),
    }
}

/// El enlace de «compartir» del celular, que no trae el identificador.
fn corto_de_tiktok(enlace: &str) -> bool {
    partir(RedVideo::TikTok, enlace).is_some_and(|(dominio, partes, _)| {
        dominio == "vm.tiktok.com" && matches!(partes.as_slice(), [c] if es_codigo(c, 1, 32))
    })
}

pub fn leer_video(texto: &str) -> Option<(RedVideo, String)> {
    let texto = texto.trim();
    if texto.len() > MAX_ENLACE {
        return None;
    }
    let dominio = dominio_https(texto)?;
    let red = RedVideo::TODAS
        .into_iter()
        .find(|r| r.dominios().contains(&dominio.as_str()))?;
    (pieza(red, texto).is_some() || corto_de_tiktok(texto)).then(|| (red, texto.to_owned()))
}

fn codificar(texto: &str) -> String {
    texto
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// La dirección del reproductor; `None` si de lo guardado no sale uno.
pub fn reproductor(red: RedVideo, enlace: &str) -> Option<String> {
    let pieza = pieza(red, enlace)?;
    Some(match red {
        RedVideo::YouTube => format!("https://www.youtube-nocookie.com/embed/{pieza}"),
        RedVideo::TikTok => format!("https://www.tiktok.com/player/v1/{pieza}"),
        RedVideo::Instagram => format!("https://www.instagram.com/{pieza}/embed"),
        RedVideo::Facebook => format!(
            "https://www.facebook.com/plugins/video.php?href={}&show_text=false",
            codificar(&pieza)
        ),
        RedVideo::Drive => format!("https://drive.google.com/file/d/{pieza}/preview"),
    })
}

pub fn id_de_drive(enlace: &str) -> Option<String> {
    pieza(RedVideo::Drive, enlace)
}

/// La dirección completa de un video del que TikTok solo dio el identificador.
pub fn enlace_de_tiktok(id: &str) -> Option<String> {
    es_numero(id).then(|| format!("https://www.tiktok.com/@/video/{id}"))
}
```

En `portada_permitida`:

```rust
            RedVideo::Instagram | RedVideo::Facebook => false,
            // Adonde salta la miniatura de Drive.
            RedVideo::Drive => dominio == "lh3.googleusercontent.com",
```

En `lib.rs`, añadir a la reexportación de `portafolio`: `enlace_de_tiktok, id_de_drive, reproductor`.

En `infrastructure/src/portadas.rs`, en el `match red` de `portada` (la tarea 3 lo cambia):

```rust
            RedVideo::Instagram | RedVideo::Facebook | RedVideo::Drive => return None,
```

- [ ] **Step 4: Ver que pasan**

Run: `cargo test -p domain` y `cargo test -p application portafolio`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add backend/crates/domain backend/crates/infrastructure/src/portadas.rs
git commit -m "feat: leer enlaces de Facebook y Drive y armar el reproductor (spec 33)"
```

---

### Task 2: Migración de las redes

**Files:**
- Create: `backend/migrations/0037_redes_portafolio.sql`
- Test: `backend/crates/infrastructure/tests/esquema_portafolio.rs` (`un_video_lleva_red_y_enlace`)

**Interfaces:**
- Produces: `publicacion.red` admite `facebook` y `drive`.

- [ ] **Step 1: Prueba que falla** — añadir a la tabla de casos:

```rust
        ("video", "'facebook'", "'https://fb.watch/a'", true),
        ("video", "'drive'", "'https://drive.google.com/file/d/a'", true),
```

- [ ] **Step 2:** Run: `cargo test -p infrastructure --test esquema_portafolio` — Expected: FAIL en la fila de `facebook`.

- [ ] **Step 3: Crear la migración**

```sql
-- Facebook y Drive en el portafolio (spec 33). Solo amplía: la API anterior sigue sirviendo.
ALTER TABLE publicacion DROP CONSTRAINT publicacion_red_check;
ALTER TABLE publicacion ADD CONSTRAINT publicacion_red_check
  CHECK (red IN ('youtube', 'tiktok', 'instagram', 'facebook', 'drive'));
```

- [ ] **Step 4:** Run: el mismo comando — Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add backend/migrations/0037_redes_portafolio.sql backend/crates/infrastructure/tests/esquema_portafolio.rs
git commit -m "feat: la tabla de publicaciones admite Facebook y Drive (spec 33)"
```

---

### Task 3: Portadas de Drive y enlaces cortos de TikTok

**Files:**
- Modify: `backend/crates/application/src/puertos_portafolio.rs:66`
- Modify: `backend/crates/application/src/portafolio.rs` (`publicar`)
- Modify: `backend/crates/infrastructure/src/portadas.rs`
- Test: `backend/crates/application/tests/portafolio.rs`, `backend/crates/infrastructure/tests/portadas.rs`

**Interfaces:**
- Consumes: `reproductor`, `leer_video`, `id_de_drive`, `enlace_de_tiktok` (tarea 1).
- Produces: `ObtenedorDePortadas::enlace_completo(&self, red, enlace) -> Option<String>` (por defecto `None`); `PortadasPorOembed::en(youtube, tiktok, drive: String, permitida)`.

- [ ] **Step 1: Prueba del caso de uso.** En `tests/portafolio.rs`, añadir al struct `Portadas` el campo `completo: Mutex<Option<String>>`, este método en su `impl`:

```rust
    async fn enlace_completo(&self, _: RedVideo, _: &str) -> Option<String> {
        self.completo.lock().unwrap().clone()
    }
```

y la prueba:

```rust
#[tokio::test]
async fn el_enlace_corto_de_tiktok_se_guarda_completo() {
    let corto = "https://vm.tiktok.com/ZMabc/";
    for (respuesta, guardado) in [
        (Some(VIDEO), VIDEO),
        (None, corto),
        // Lo que no sea un video de TikTok no se cree.
        (Some("https://malo.co/a"), corto),
    ] {
        let m = mundo(Rol::Dueno, confirmado(), Some(JPEG.to_vec()));
        *m.portadas.completo.lock().unwrap() = respuesta.map(str::to_owned);
        let envio = Envio {
            enlace: Some(corto.into()),
            ..video(None)
        };
        publicar(&m, MIO, envio).await.unwrap();
        assert_eq!(
            m.repo.publicadas.lock().unwrap()[0].0,
            Medio::Video {
                red: RedVideo::TikTok,
                enlace: guardado.into()
            }
        );
    }
}
```

- [ ] **Step 2: Pruebas del adaptador.** En `tests/portadas.rs`:

En `servidor`, la respuesta del oEmbed pasa a:

```rust
                let cuerpo = format!(
                    r#"{{"thumbnail_url":"{base}{miniatura}","embed_product_id":"123"}}"#
                );
```

Antes de `match ruta`, como otra rama del `if`:

```rust
            } else if ruta.starts_with("/drive?id=1AbCdEfGhIjKlMn&") {
                let salto = format!("location: {base}{miniatura}\r\n");
                ("302 Found", salto, vec![])
```

El ayudante pasa el tercer servidor, y los casos nuevos:

```rust
const DE_DRIVE: &str = "https://drive.google.com/file/d/1AbCdEfGhIjKlMn/view";

fn obtenedor(base: &str) -> PortadasPorOembed {
    // Aquí «permitida» es el propio servidor de prueba, salvo la ruta `ajena`.
    let permitida =
        |_: RedVideo, url: &str| url.starts_with("http://127.0.0.1") && !url.ends_with("/ajena");
    let oembed = format!("{base}/oembed");
    PortadasPorOembed::en(oembed.clone(), oembed, format!("{base}/drive"), permitida).unwrap()
}

async fn portada(base: &str, red: RedVideo) -> Option<Vec<u8>> {
    let enlace = match red {
        RedVideo::Drive => DE_DRIVE,
        _ => "https://youtu.be/a",
    };
    obtenedor(base).portada(red, enlace).await
}

#[tokio::test]
async fn trae_la_de_drive_con_un_solo_salto() {
    let base = servidor("/img/bien").await;
    assert_eq!(portada(&base, RedVideo::Drive).await.as_deref(), Some(IMAGEN));
    for miniatura in ["/img/ajena", "/img/salta", "/img/enorme", "/img/no"] {
        let base = servidor(miniatura).await;
        assert_eq!(portada(&base, RedVideo::Drive).await, None, "{miniatura}");
    }
}

#[tokio::test]
async fn completa_el_enlace_de_tiktok() {
    let base = servidor("/img/bien").await;
    let corto = "https://vm.tiktok.com/abc/";
    assert_eq!(
        obtenedor(&base)
            .enlace_completo(RedVideo::TikTok, corto)
            .await
            .as_deref(),
        Some("https://www.tiktok.com/@/video/123")
    );
    assert_eq!(
        obtenedor(&base)
            .enlace_completo(RedVideo::YouTube, corto)
            .await,
        None
    );
}
```

Las pruebas existentes pasan `&base` en lugar de `&oembed`. Los casos «lo manda a otra parte» y «no responde» usan `PortadasPorOembed::en` con `format!("{base}/salta")` y `"http://127.0.0.1:1/oembed"` como dirección de oEmbed y el mismo `permitida`:

```rust
    for oembed in [format!("{base}/salta"), "http://127.0.0.1:1/oembed".into()] {
        let sin = PortadasPorOembed::en(oembed.clone(), oembed, String::new(), |_, _| true)
            .unwrap()
            .portada(RedVideo::YouTube, "https://youtu.be/a")
            .await;
        assert_eq!(sin, None);
    }
```

- [ ] **Step 3:** Run: `cargo test -p application --test portafolio` y `cargo test -p infrastructure --test portadas` — Expected: no compila (`enlace_completo`, cuatro argumentos).

- [ ] **Step 4: Implementar el puerto y el caso de uso**

En el trait:

```rust
    /// La dirección completa de un enlace corto, si su red la entrega.
    async fn enlace_completo(&self, _red: RedVideo, _enlace: &str) -> Option<String> {
        None
    }
```

En `publicar`, al comienzo del brazo `(Some((red, enlace)), propia)` (importar `RedVideo` y `reproductor` de `domain`):

```rust
                // De un enlace corto de TikTok no sale reproductor.
                let enlace = match red {
                    RedVideo::TikTok if reproductor(red, &enlace).is_none() => self
                        .portadas
                        .enlace_completo(red, &enlace)
                        .await
                        .filter(|e| leer_video(e).is_some_and(|(r, _)| r == red))
                        .unwrap_or(enlace),
                    _ => enlace,
                };
```

- [ ] **Step 5: Implementar el adaptador**

```rust
pub struct PortadasPorOembed {
    cliente: reqwest::Client,
    youtube: String,
    tiktok: String,
    drive: String,
    /// De dónde se puede descargar la miniatura que anuncia cada sitio.
    permitida: fn(RedVideo, &str) -> bool,
}

#[derive(Deserialize)]
struct Oembed {
    /// TikTok a veces no la manda: entonces la sube el barbero.
    thumbnail_url: Option<String>,
    embed_product_id: Option<String>,
}
```

`new` pasa `"https://drive.google.com/thumbnail".into()` como tercer argumento y `en` recibe y guarda `drive: String`. `leer` se parte en dos y se añaden:

```rust
    async fn leer(&self, url: Url) -> Option<Vec<u8>> {
        cuerpo(self.cliente.get(url).send().await.ok()?).await
    }

    async fn oembed(&self, base: &str, enlace: &str) -> Option<Oembed> {
        let consulta = Url::parse_with_params(base, [("url", enlace), ("format", "json")]).ok()?;
        serde_json::from_slice(&self.leer(consulta).await?).ok()
    }

    /// Drive contesta con un salto a su servidor de imágenes: se sigue solo ese.
    async fn miniatura_de_drive(&self, enlace: &str) -> Option<Vec<u8>> {
        let id = id_de_drive(enlace)?;
        let url =
            Url::parse_with_params(&self.drive, [("id", id.as_str()), ("sz", "w800")]).ok()?;
        let respuesta = self.cliente.get(url).send().await.ok()?;
        if !respuesta.status().is_redirection() {
            return cuerpo(respuesta).await;
        }
        let destino = respuesta.headers().get(LOCATION)?.to_str().ok()?;
        if !(self.permitida)(RedVideo::Drive, destino) {
            return None;
        }
        self.leer(Url::parse(destino).ok()?).await
    }
```

Fuera del `impl`:

```rust
/// Solo una respuesta correcta y dentro del tamaño.
async fn cuerpo(mut respuesta: reqwest::Response) -> Option<Vec<u8>> {
    if !respuesta.status().is_success() {
        return None;
    }
    let mut bytes = Vec::new();
    while let Some(trozo) = respuesta.chunk().await.ok()? {
        if bytes.len() + trozo.len() > MAX_PORTADA {
            return None;
        }
        bytes.extend_from_slice(&trozo);
    }
    Some(bytes)
}
```

Y el trait:

```rust
    async fn portada(&self, red: RedVideo, enlace: &str) -> Option<Vec<u8>> {
        let base = match red {
            RedVideo::YouTube => &self.youtube,
            RedVideo::TikTok => &self.tiktok,
            RedVideo::Drive => return self.miniatura_de_drive(enlace).await,
            RedVideo::Instagram | RedVideo::Facebook => return None,
        };
        let miniatura = self.oembed(base, enlace).await?.thumbnail_url?;
        if !(self.permitida)(red, &miniatura) {
            return None;
        }
        self.leer(Url::parse(&miniatura).ok()?).await
    }

    async fn enlace_completo(&self, red: RedVideo, enlace: &str) -> Option<String> {
        if red != RedVideo::TikTok {
            return None;
        }
        let datos = self.oembed(&self.tiktok, enlace).await?;
        enlace_de_tiktok(&datos.embed_product_id?)
    }
```

Importar `domain::{enlace_de_tiktok, id_de_drive}` y `reqwest::header::LOCATION`. El comentario de módulo pasa a: `//! La portada de un video, pedida solo a su red (spec 12a, §3, y spec 33).`

- [ ] **Step 6:** Run: `cargo test -p application --test portafolio` y `cargo test -p infrastructure --test portadas` — Expected: PASS.

- [ ] **Step 7: Commit**

```bash
git add backend/crates
git commit -m "feat: portada de Drive y enlace completo de TikTok (spec 33)"
```

---

### Task 4: La API entrega el reproductor

**Files:**
- Modify: `backend/crates/api/src/portafolio.rs:26-55`
- Test: `backend/crates/api/tests/portafolio.rs`
- Regenerar: el contrato y `web/src/api/esquema.d.ts`

**Interfaces:**
- Consumes: `domain::reproductor`.
- Produces: `PublicacionPortafolio.reproductor?: string | null` en la web (álbum del equipo y página pública).

- [ ] **Step 1: Prueba que falla** — en `el_barbero_publica_y_el_cliente_lo_ve`, tras `assert_eq!(video["enlace"], TIKTOK);`:

```rust
    assert_eq!(video["reproductor"], "https://www.tiktok.com/player/v1/1");
```

y tras la línea que comprueba `red` nula: `assert_eq!(album["publicaciones"][1]["reproductor"], Value::Null);`

- [ ] **Step 2:** Run: `cargo test -p api --test portafolio` — Expected: FAIL.

- [ ] **Step 3: Implementar**

```rust
    /// `youtube`, `tiktok`, `instagram`, `facebook` o `drive`; vacía en una foto.
    red: Option<String>,
    enlace: Option<String>,
    /// Lo que va en el `iframe`; vacío en una foto o si del enlace no sale uno.
    reproductor: Option<String>,
```

```rust
        let (red, enlace, reproductor) = match p.medio {
            Medio::Foto => (None, None, None),
            Medio::Video { red, enlace } => {
                let reproductor = domain::reproductor(red, &enlace);
                (Some(red.codigo().to_owned()), Some(enlace), reproductor)
            }
        };
```

y `reproductor,` en el `Self { .. }`.

- [ ] **Step 4:** Run:

```bash
cargo test -p api --test portafolio
ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato
cd ../web && npm run api:tipos
```

Expected: PASS y `esquema.d.ts` con `reproductor`.

- [ ] **Step 5: Commit**

```bash
git add -A backend web/src/api
git commit -m "feat: la API entrega la dirección del reproductor (spec 33)"
```

---

### Task 5: Visor con flechas, deslizar y «Reproducir»

**Files:**
- Create: `web/src/features/barbero/Visor.tsx`
- Modify: `web/src/features/barbero/Trabajos.tsx` (quitar `Visor` y sus importaciones), `PaginaBarbero.tsx:20,99-101`
- Modify: `web/src/features/portafolio/redes.ts`, `Muro.tsx`
- Test: `web/src/features/barbero/PaginaBarbero.test.tsx`

**Interfaces:**
- Consumes: `PublicacionPortafolio.reproductor` (tarea 4).
- Produces: `Visor({ publicaciones, actual, barbero, reservar })`; `RED_VIDEO` con `facebook` y `drive`.

- [ ] **Step 1: Pruebas que fallan.** En `VIDEO` añadir `reproductor: 'https://www.tiktok.com/player/v1/1',`. En «muestra sus trabajos y abre cada uno», cambiar `'Ver el video en TikTok'` por `'Abrir en TikTok'`. Añadir:

```tsx
const abrirTrabajo = async (id: string) => {
  apiFalsa({ [BASE]: [200, PORTADA], [TRABAJOS]: [200, { publicaciones: [VIDEO, FOTO] }] });
  montar(`/b/el-corte/con/juan?trabajo=${id}`, authFalsa(null));
  await screen.findByRole('heading', { name: 'Trabajo de Juan' });
};
const reproductor = () => document.querySelector('iframe');
const flecha = (nombre: 'Anterior' | 'Siguiente') =>
  screen.getByRole('button', { name: nombre }) as HTMLButtonElement;

test('el reproductor se carga al tocar y se quita al pasar de pieza', async () => {
  await abrirTrabajo('v1');
  expect(reproductor()).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'Reproducir' }));
  expect(reproductor()!.getAttribute('src')).toBe(VIDEO.reproductor);
  expect(reproductor()!.getAttribute('sandbox')).toContain('allow-scripts');

  fireEvent.click(flecha('Siguiente'));
  expect(reproductor()).toBeNull();
  expect(screen.queryByRole('button', { name: 'Reproducir' })).toBeNull();
  fireEvent.click(flecha('Anterior'));
  expect(reproductor()).toBeNull();
});

test('muestra la posición y los extremos', async () => {
  await abrirTrabajo('v1');
  expect(screen.getByText('1 de 2')).toBeTruthy();
  expect(flecha('Anterior').disabled).toBe(true);
  fireEvent.click(flecha('Siguiente'));
  expect(screen.getByText('2 de 2')).toBeTruthy();
  expect(flecha('Siguiente').disabled).toBe(true);
});

test('se pasa con el teclado y se cierra con Esc', async () => {
  await abrirTrabajo('v1');
  fireEvent.keyDown(window, { key: 'ArrowRight' });
  expect(screen.getByText('2 de 2')).toBeTruthy();
  fireEvent.keyDown(window, { key: 'ArrowLeft' });
  expect(screen.getByText('1 de 2')).toBeTruthy();
  fireEvent.keyDown(window, { key: 'Escape' });
  expect(screen.getByRole('heading', { name: 'Sus trabajos' })).toBeTruthy();
});

test('deslizar hacia los lados pasa de pieza; hacia abajo, no', async () => {
  await abrirTrabajo('v1');
  const deslizar = (dx: number, dy: number) => {
    const pieza = screen.getByTestId('pieza');
    fireEvent.touchStart(pieza, { touches: [{ clientX: 200, clientY: 200 }] });
    fireEvent.touchEnd(pieza, { changedTouches: [{ clientX: 200 + dx, clientY: 200 + dy }] });
  };
  deslizar(-60, 120);
  expect(screen.getByText('1 de 2')).toBeTruthy();
  deslizar(-80, 10);
  expect(screen.getByText('2 de 2')).toBeTruthy();
  deslizar(80, 10);
  expect(screen.getByText('1 de 2')).toBeTruthy();
});
```

- [ ] **Step 2:** Run: `npx vitest run src/features/barbero` — Expected: FAIL.

- [ ] **Step 3: Implementar**

`redes.ts`:

```ts
export const RED_VIDEO: Record<string, string> = {
  youtube: 'YouTube',
  tiktok: 'TikTok',
  instagram: 'Instagram',
  facebook: 'Facebook',
  drive: 'Drive',
};
```

`Muro.tsx` (en Drive puede ser foto o video):

```tsx
        const clase = p.red === 'drive' ? 'Drive' : red ? `Video en ${red}` : 'Foto';
        const nombre = clase + (p.texto ? `: ${p.texto}` : '');
```

y el icono: `{p.red !== 'drive' && <Play size={10} fill="currentColor" />}`.

`Visor.tsx`:

```tsx
import { ChevronLeft, ChevronRight, ExternalLink, Play } from 'lucide-react';
import { useEffect, useRef, useState, type TouchEvent } from 'react';
import { Link, useSearchParams } from 'react-router';
import type { PublicacionPortafolio } from '../../api/tipos';
import { RED_VIDEO } from '../portafolio/redes';

/** Lo mínimo para que el reproductor funcione y deje abrir el video en su sitio. */
const SANDBOX =
  'allow-scripts allow-same-origin allow-presentation allow-popups allow-popups-to-escape-sandbox';
/** Píxeles de lado a partir de los cuales un toque es un deslizamiento. */
const DESLIZ = 50;

function Pieza({ p, alt }: { p: PublicacionPortafolio; alt: string }) {
  const [viendo, setViendo] = useState(false);
  if (viendo && p.reproductor) {
    return (
      <iframe
        src={p.reproductor}
        title={alt}
        sandbox={SANDBOX}
        allow="autoplay; encrypted-media; fullscreen; picture-in-picture"
        className="size-full rounded-3xl border-0"
      />
    );
  }
  return (
    <>
      <img src={p.portada} alt={alt} className="bg-borde max-h-full max-w-full rounded-3xl" />
      {p.reproductor && (
        <button type="button" className="boton-principal absolute" onClick={() => setViendo(true)}>
          <Play aria-hidden size={18} fill="currentColor" />
          Reproducir
        </button>
      )}
    </>
  );
}

/** Un trabajo a pantalla completa; se pasa al siguiente sin salir (spec 33). */
export function Visor({
  publicaciones,
  actual,
  barbero,
  reservar,
}: {
  publicaciones: PublicacionPortafolio[];
  actual: PublicacionPortafolio;
  barbero: string;
  reservar: string | null;
}) {
  const [, setBusqueda] = useSearchParams();
  const i = publicaciones.findIndex((p) => p.id === actual.id);
  const toque = useRef<{ x: number; y: number } | null>(null);
  const red = actual.red ? RED_VIDEO[actual.red] : null;

  // Reemplaza la entrada: «atrás» vuelve al muro y no pieza por pieza.
  function ir(n: number) {
    const otra = publicaciones[n];
    if (otra) setBusqueda({ trabajo: otra.id }, { replace: true });
  }

  useEffect(() => {
    function tecla(e: KeyboardEvent) {
      if (e.key === 'ArrowLeft') ir(i - 1);
      else if (e.key === 'ArrowRight') ir(i + 1);
      else if (e.key === 'Escape') setBusqueda({}, { replace: true });
    }
    window.addEventListener('keydown', tecla);
    return () => window.removeEventListener('keydown', tecla);
  });

  function empieza(e: TouchEvent) {
    // Con dos dedos se está ampliando.
    const t = e.touches.length === 1 ? e.touches[0] : null;
    toque.current = t && { x: t.clientX, y: t.clientY };
  }

  function termina(e: TouchEvent) {
    const desde = toque.current;
    toque.current = null;
    if (!desde) return;
    const dx = e.changedTouches[0].clientX - desde.x;
    const dy = e.changedTouches[0].clientY - desde.y;
    if (Math.abs(dx) > DESLIZ && Math.abs(dx) > Math.abs(dy)) ir(dx < 0 ? i + 1 : i - 1);
  }

  return (
    <div className="bg-fondo fixed inset-0 z-30 overflow-y-auto">
      <div className="mx-auto max-w-md space-y-3 px-4 pt-2 pb-4">
        <Link
          to={{ search: '' }}
          replace
          className="text-acento inline-flex min-h-11 items-center gap-1 font-bold"
        >
          <ChevronLeft aria-hidden size={18} />
          {barbero}
        </Link>
        <h1 className="sr-only">Trabajo de {barbero}</h1>
        <div
          data-testid="pieza"
          className="relative flex h-[62dvh] touch-pan-y items-center justify-center"
          onTouchStart={empieza}
          onTouchEnd={termina}
        >
          <Pieza key={actual.id} p={actual} alt={actual.texto || `Trabajo de ${barbero}`} />
        </div>
        <div className="flex items-center justify-between gap-3">
          <button
            type="button"
            aria-label="Anterior"
            className="boton size-11 px-0"
            disabled={i === 0}
            onClick={() => ir(i - 1)}
          >
            <ChevronLeft aria-hidden size={20} />
          </button>
          <p aria-live="polite" className="text-suave font-bold tabular-nums">
            {i + 1} de {publicaciones.length}
          </p>
          <button
            type="button"
            aria-label="Siguiente"
            className="boton size-11 px-0"
            disabled={i === publicaciones.length - 1}
            onClick={() => ir(i + 1)}
          >
            <ChevronRight aria-hidden size={20} />
          </button>
        </div>
        {actual.texto && <p className="break-words">{actual.texto}</p>}
        {red && actual.enlace && (
          <a className="boton w-full" href={actual.enlace} target="_blank" rel="noopener noreferrer">
            <ExternalLink aria-hidden size={18} />
            Abrir en {red}
          </a>
        )}
        {reservar && (
          <Link className="boton-principal w-full py-2 text-center whitespace-normal" to={reservar}>
            Reservar con {barbero}
          </Link>
        )}
      </div>
    </div>
  );
}
```

En `PaginaBarbero.tsx`:

```tsx
import { Trabajos } from './Trabajos';
import { Visor } from './Visor';
// ...
  if (abierta) {
    return (
      <Visor
        publicaciones={publicaciones}
        actual={abierta}
        barbero={barbero.nombre}
        reservar={reservar}
      />
    );
  }
```

`Trabajos.tsx` queda con `Trabajos` y las importaciones `useSearchParams`, `PublicacionPortafolio` y `Muro`.

- [ ] **Step 4:** Run: `npx vitest run src/features/barbero src/features/portafolio` y `npm run lint` — Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add web/src
git commit -m "feat: visor del portafolio con reproductor (spec 33)"
```

---

### Task 6: Publicar desde Facebook y Drive

**Files:**
- Modify: `web/src/features/portafolio/Publicar.tsx` (`PublicarVideo`)
- Modify: `web/src/componentes/Mensaje.tsx:62`
- Test: `web/src/features/portafolio/Portafolio.test.tsx`

- [ ] **Step 1: Pruebas que fallan.** En «un enlace de otro sitio se explica», cambiar el texto esperado por el nuevo. Añadir:

```tsx
test('a Facebook le pide la portada de entrada; a Drive, no', async () => {
  api({ [RUTA]: [200, album(0)] });
  await abrir();
  pulsar('Agregar video');
  escribirEnlace('https://fb.watch/abc');
  expect(screen.getByText(/Facebook no entrega la portada/)).toBeTruthy();
  escribirEnlace('https://drive.google.com/file/d/abc/view');
  expect(screen.queryByLabelText('Elegir portada')).toBeNull();
  expect(screen.getByText(/cualquiera con el enlace/)).toBeTruthy();
});
```

- [ ] **Step 2:** Run: `npx vitest run src/features/portafolio` — Expected: FAIL.

- [ ] **Step 3: Implementar.** En `Mensaje.tsx`:

```ts
  enlace_no_valido:
    'Pega el enlace de un video de YouTube, TikTok, Instagram o Facebook, o de un archivo de Drive. No sirven perfiles ni carpetas.',
```

En `PublicarVideo`, reemplazar la detección de Instagram:

```tsx
  // Instagram y Facebook no la entregan nunca: se pide sin preguntarle al servidor.
  const sinEntrega = /^\s*https:\/\/((www|m)\.)?instagram\.com\/./i.test(enlace)
    ? 'Instagram'
    : /^\s*https:\/\/(((www|m)\.)?facebook\.com|fb\.watch)\/./i.test(enlace)
      ? 'Facebook'
      : null;
  if (error?.codigo === 'portada_requerida' && !sinPortada) setSinPortada(true);
  const pidePortada = sinEntrega !== null || sinPortada;
```

El texto del aviso:

```tsx
            {sinEntrega ? `${sinEntrega} no entrega la portada.` : 'No pudimos traer la portada.'}{' '}
            Sube una imagen, por ejemplo una captura del video.
```

El `placeholder` pasa a `"Pega aquí el enlace"` y, debajo de la etiqueta del enlace:

```tsx
      <p className="text-suave text-sm">
        De YouTube, TikTok, Instagram, Facebook o Drive. En Drive pega el enlace de un archivo (foto
        o video), no de una carpeta, compartido con «cualquiera con el enlace».
      </p>
```

- [ ] **Step 4:** Run: `npx vitest run src/features/portafolio` — Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add web/src
git commit -m "feat: publicar desde Facebook y Drive (spec 33)"
```

---

### Task 7: Política de contenido del Worker

**Files:**
- Modify: `web/worker/index.ts:31`
- Test: `web/worker/index.test.ts`

- [ ] **Step 1: Prueba que falla**

```ts
  test('solo deja incrustar los reproductores del portafolio', async () => {
    const csp = (await pedir('/')).headers.get('content-security-policy')!;
    expect(csp.split('; ').find((d) => d.startsWith('frame-src'))).toBe(
      'frame-src https://proyecto.firebaseapp.com https://challenges.cloudflare.com https://www.youtube-nocookie.com https://www.tiktok.com https://www.instagram.com https://www.facebook.com https://drive.google.com',
    );
  });
```

(va después de la definición de `pedir`).

- [ ] **Step 2:** Run: `npx vitest run worker` — Expected: FAIL.

- [ ] **Step 3: Implementar**

```ts
/** Los únicos que se pueden incrustar además del inicio de sesión y la verificación. */
const REPRODUCTORES =
  'https://www.youtube-nocookie.com https://www.tiktok.com https://www.instagram.com https://www.facebook.com https://drive.google.com';
```

```ts
    `frame-src https://${env.FIREBASE_AUTH_DOMAIN} https://challenges.cloudflare.com ${REPRODUCTORES}`,
```

- [ ] **Step 4:** Run: `npx vitest run worker` — Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add web/worker
git commit -m "feat: la política permite los reproductores del portafolio (spec 33)"
```

---

### Task 8: Privacidad, ayuda, pantallas y cierre

**Files:**
- Modify: `web/src/features/reserva/Privacidad.tsx`, `Privacidad.test.tsx`
- Modify: `backend/crates/application/src/reservas.rs:27`
- Modify: `web/src/features/ayuda/temas.ts:314`
- Modify: `web/e2e/datos.ts:42-49`, `web/e2e/pantallas.spec.ts`
- Modify: `docs/superpowers/pendientes.md`

- [ ] **Step 1: Prueba que falla** en `Privacidad.test.tsx`: `'Versión 2027-01-02'` y `expect(texto).toContain('puede guardar cookies');`. Run: `npx vitest run src/features/reserva/Privacidad` — Expected: FAIL.

- [ ] **Step 2: Política.** `VERSION = '2027-01-02'`, «Rige desde el 2 de enero de 2027.» (si se publica otro día, esa fecha) y el párrafo de «Qué se ve en público» pasa a:

```tsx
        <p>
          Puedes pedir que se quite una foto o un comentario. Los videos y los enlaces son de sitios
          de terceros (YouTube, TikTok, Instagram, Facebook y Google Drive), que tienen sus propias
          políticas: al tocar «Reproducir» o abrirlos, ese sitio puede guardar cookies y recibir
          datos de tu dispositivo.
        </p>
```

En `reservas.rs`: `pub const AUTORIZACION_VERSION: &str = "2027-01-02";`

- [ ] **Step 3: Ayuda.** La línea del portafolio en `temas.ts` pasa a:

```ts
      'En «Portafolio» sube fotos, o pega el enlace de un video de YouTube, TikTok, Instagram, Facebook o de un archivo de Drive compartido con «cualquiera con el enlace». Publica solo con permiso de quien aparece.',
```

- [ ] **Step 4: Pantallas.** En `datos.ts`, dentro de `TRABAJOS`:

```ts
  reproductor: i % 3 === 1 ? 'https://www.instagram.com/reel/abc/embed' : null,
```

En `pantallas.spec.ts`:

```ts
const agregarVideo = (page: Page) => page.getByRole('button', { name: 'Agregar video' }).click();
```

y en `PANTALLAS`, junto a las de `con/maximiliano`:

```ts
  { ruta: `${B}/barberos/b1/perfil/portafolio`, antes: agregarVideo },
```

- [ ] **Step 5: Pendientes.** En «Siguiente»:

```markdown
| Probar el visor con un enlace real de cada sitio en Android y iPhone | Spec 33: YouTube, TikTok (también `vm.tiktok.com`), Instagram, Facebook (también `share/v` y `fb.watch`) y Drive (foto y video): que reproduzca con el `sandbox` puesto, que Drive traiga la portada y deslizar sobre la portada |
| La portada de TikTok puede no llegar sola | Spec 33: el 2027-01-02 su oEmbed no mandaba `thumbnail_url`; entonces la sube el barbero. Revisar desde pruebas |
```

- [ ] **Step 6: Comprobarlo todo**

En `backend/`: `cargo fmt --all -- --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked`
En `web/`: `npm run lint && npm test && npm run build && npx playwright test e2e/pantallas.spec.ts`
Expected: todo en verde.

Probar en local (API y web encendidas) con un enlace público real de YouTube y uno de Drive: publicar, abrir el visor, «Reproducir» y revisar en la consola que no haya avisos de CSP (en `npm run dev` no hay Worker: la política se comprueba en pruebas).

- [ ] **Step 7: Commit y subir**

```bash
git add web backend docs
git commit -m "feat: privacidad, ayuda y pantallas del visor (spec 33)"
git push -u origin feature/catalogo-reproductor
```

Entregar título y descripción del pull request a `develop`, y avisar: si tras publicar hay que volver a la API anterior, los portafolios con algo de Facebook o Drive no cargarán (no conoce esas redes).
