# Enlaces de cualquier sitio: plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Publicar cualquier enlace `https`, con portada automática cuando se pueda y reproducción dentro del visor cuando el sitio lo permita ([spec 34](../specs/2027-01-02-34-enlaces-de-cualquier-sitio-design.md)).

**Architecture:** Un medio nuevo `Medio::Web` junto a `Medio::Video`. `domain` decide qué enlace se acepta, qué dirección IP es pública y qué anuncia un HTML; `infrastructure` hace la consulta con un resolvedor de DNS que solo entrega direcciones públicas. La portada y el reproductor se averiguan al publicar y se guardan.

**Tech Stack:** Rust (reqwest 0.13, sqlx), React, Vitest, Cloudflare Worker.

## Global Constraints

- Solo `https`, con nombre de dominio, puerto 443, máximo 500 caracteres.
- Solo direcciones IP públicas, también en cada salto (máximo 3). 5 segundos, 1 MiB de imagen, 512 KiB de HTML.
- `iframe` de otro sitio: `sandbox="allow-scripts allow-same-origin allow-presentation"`.
- Interfaz en español, de tú; iconos SVG, sin emojis; 360 px y controles de 44 px.
- Migración 0038; la 0037 no se edita.

---

### Task 1: Dominio

**Files:** Create `backend/crates/domain/src/web.rs`; modify `domain/src/lib.rs`.

**Produces:** `MAX_ENLACE_WEB: usize = 500`; `leer_web(&str) -> Option<String>`; `es_archivo_de_video(&str) -> bool`; `direccion_publica(IpAddr) -> bool`; `Anuncio { imagen, archivo, marco: Option<String> }`; `leer_anuncio(&str) -> Anuncio`.

- [ ] **Step 1: `web.rs` con sus pruebas**

```rust
//! Enlaces de cualquier sitio (spec 34).

use std::net::{IpAddr, Ipv4Addr};

use crate::leer_video;
use crate::perfil::dominio_https;

pub const MAX_ENLACE_WEB: usize = 500;

/// Los sitios con reglas propias: de ellos se sigue pidiendo una pieza.
const CONOCIDOS: [&str; 6] = [
    "youtube.com", "youtu.be", "tiktok.com", "instagram.com", "facebook.com", "fb.watch",
];
const PROPIOS: [&str; 1] = ["parceflow.com"];

fn es_de(dominio: &str, raiz: &str) -> bool {
    dominio == raiz || dominio.strip_suffix(raiz).is_some_and(|a| a.ends_with('.'))
}

/// Un enlace `https` a un sitio con nombre, que no sea de los conocidos ni nuestro.
pub fn leer_web(texto: &str) -> Option<String> {
    let texto = texto.trim();
    if texto.len() > MAX_ENLACE_WEB || leer_video(texto).is_some() {
        return None;
    }
    let dominio = dominio_https(texto)?;
    // Sin usuario ni puerto, y con un final de letras: así no pasa una dirección IP.
    let (nombre, fin) = dominio.rsplit_once('.')?;
    let con_nombre = !dominio.contains(['@', ':', '%', '[', ']'])
        && !nombre.is_empty()
        && fin.len() >= 2
        && fin.bytes().all(|b| b.is_ascii_alphabetic() || b == b'-');
    let vetado = CONOCIDOS
        .iter()
        .chain(&PROPIOS)
        .chain(&["drive.google.com", "localhost"])
        .any(|r| es_de(&dominio, r));
    (con_nombre && !vetado).then(|| texto.to_owned())
}

pub fn es_archivo_de_video(enlace: &str) -> bool {
    let ruta = enlace.split(['?', '#']).next().unwrap_or_default();
    let ruta = ruta.to_ascii_lowercase();
    ruta.ends_with(".mp4") || ruta.ends_with(".webm")
}

fn publica_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_multicast()
        || a == 0
        || a >= 240
        || (a == 100 && (64..128).contains(&b))
        || (a == 192 && b == 0 && c == 0)
        || (a == 198 && (b == 18 || b == 19)))
}

/// Si es de internet y no de la red interna ni del servidor de metadatos.
pub fn direccion_publica(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => publica_v4(ip),
        IpAddr::V6(ip) => {
            if let Some(v4) = ip.to_ipv4_mapped() {
                return publica_v4(v4);
            }
            let s = ip.segments();
            // Solo el espacio global (2000::/3), menos documentación y los túneles a IPv4.
            (s[0] & 0xe000) == 0x2000
                && !(s[0] == 0x2001 && (s[1] == 0x0db8 || s[1] == 0))
                && s[0] != 0x2002
        }
    }
}

/// Lo que una página dice de sí misma en sus etiquetas `meta`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Anuncio {
    pub imagen: Option<String>,
    /// Un archivo de video.
    pub archivo: Option<String>,
    /// Un reproductor para incrustar.
    pub marco: Option<String>,
}

fn atributo(etiqueta: &str, nombre: &str) -> Option<String> {
    let bajo = etiqueta.to_ascii_lowercase();
    let mut desde = 0;
    while let Some(i) = bajo[desde..].find(nombre) {
        let i = desde + i;
        desde = i + nombre.len();
        if !bajo[..i].ends_with(char::is_whitespace) {
            continue;
        }
        let resto = etiqueta[desde..].trim_start();
        let Some(resto) = resto.strip_prefix('=').map(str::trim_start) else {
            continue;
        };
        let comilla = resto.chars().next().filter(|c| *c == '"' || *c == '\'')?;
        let valor = resto[1..].split(comilla).next()?;
        return Some(valor.replace("&amp;", "&").trim().to_owned());
    }
    None
}

pub fn leer_anuncio(html: &str) -> Anuncio {
    let mut a = Anuncio::default();
    let (mut video, mut tipo) = (None, String::new());
    for trozo in html.split('<').filter(|t| {
        t.get(..5).is_some_and(|i| i.eq_ignore_ascii_case("meta "))
    }) {
        let etiqueta = trozo.split('>').next().unwrap_or_default();
        let clave = atributo(etiqueta, "property").or_else(|| atributo(etiqueta, "name"));
        let (Some(clave), Some(valor)) = (clave, atributo(etiqueta, "content")) else {
            continue;
        };
        match clave.to_ascii_lowercase().as_str() {
            "og:image" | "og:image:secure_url" | "twitter:image" => a.imagen = a.imagen.or(Some(valor)),
            "og:video" | "og:video:url" | "og:video:secure_url" => video = video.or(Some(valor)),
            "og:video:type" => tipo = valor.to_ascii_lowercase(),
            "twitter:player" => a.marco = Some(valor),
            _ => {}
        }
    }
    if let Some(video) = video {
        if matches!(tipo.as_str(), "video/mp4" | "video/webm") || es_archivo_de_video(&video) {
            a.archivo = Some(video);
        } else if tipo == "text/html" {
            a.marco = a.marco.or(Some(video));
        }
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acepta_paginas_de_otros_sitios() {
        for url in [
            "https://www.pexels.com/video/corte-123/",
            "https://videos.mi-servidor.com.co/a.mp4?x=1",
        ] {
            assert_eq!(leer_web(url).as_deref(), Some(url), "{url}");
        }
        for url in [
            "http://pexels.com/a",
            "https://127.0.0.1/a",
            "https://[::1]/a",
            "https://2130706433/a",
            "https://localhost/a",
            "https://equipo/a",
            "https://a.com:8080/a",
            "https://a.com@malo.co/a",
            "https://parceflow.com/a",
            "https://pruebas.parceflow.com/a",
            "https://instagram.com/juan",
            "https://drive.google.com/drive/folders/abc",
        ] {
            assert_eq!(leer_web(url), None, "{url}");
        }
        assert!(es_archivo_de_video("https://a.co/v.MP4?t=1"));
        assert!(!es_archivo_de_video("https://a.co/v.mp4.html"));
    }

    #[test]
    fn solo_las_direcciones_de_internet() {
        for ip in ["8.8.8.8", "2606:4700::1111"] {
            assert!(direccion_publica(ip.parse().unwrap()), "{ip}");
        }
        for ip in [
            "127.0.0.1", "10.0.0.1", "192.168.1.1", "172.16.0.1", "169.254.169.254", "0.0.0.0",
            "100.64.0.1", "224.0.0.1", "::1", "fe80::1", "fc00::1", "::ffff:10.0.0.1",
            "2002:a00:1::", "64:ff9b::a00:1",
        ] {
            assert!(!direccion_publica(ip.parse().unwrap()), "{ip}");
        }
    }

    #[test]
    fn lee_lo_que_anuncia_la_pagina() {
        let html = r#"<head><META content="https://a.co/i.jpg?x=1&amp;y=2" property="og:image">
            <meta property='og:video' content='https://a.co/v'>
            <meta property="og:video:type" content="video/mp4">
            <meta name="twitter:player" content="https://a.co/embed/1"></head>"#;
        assert_eq!(
            leer_anuncio(html),
            Anuncio {
                imagen: Some("https://a.co/i.jpg?x=1&y=2".into()),
                archivo: Some("https://a.co/v".into()),
                marco: Some("https://a.co/embed/1".into()),
            }
        );
        assert_eq!(leer_anuncio("<meta property=og:image>ñ<metaño"), Anuncio::default());
    }
}
```

- [ ] **Step 2:** En `lib.rs`: `mod web;` y `pub use web::{Anuncio, MAX_ENLACE_WEB, direccion_publica, es_archivo_de_video, leer_anuncio, leer_web};`
- [ ] **Step 3:** `cargo test -p domain web` — PASS. Commit.

---

### Task 2: Migración y repositorio

**Files:** Create `backend/migrations/0038_enlaces_web.sql`; modify `application/src/puertos_portafolio.rs`, `infrastructure/src/postgres/{portafolio,publico}.rs`; test `infrastructure/tests/esquema_portafolio.rs`.

**Produces:** `Reproductor::{Archivo(String), Marco(String)}`, `Medio::Web { enlace: String, reproductor: Option<Reproductor> }`.

- [ ] **Step 1:** En la prueba de esquema, fila `("video", "'web'", "'https://pexels.com/v'", true)`. Falla.
- [ ] **Step 2: Migración**

```sql
-- Enlaces de cualquier sitio (spec 34).
ALTER TABLE publicacion DROP CONSTRAINT publicacion_red_check;
ALTER TABLE publicacion ADD CONSTRAINT publicacion_red_check
  CHECK (red IN ('youtube', 'tiktok', 'instagram', 'facebook', 'drive', 'web'));
ALTER TABLE publicacion DROP CONSTRAINT publicacion_enlace_check;
ALTER TABLE publicacion ADD CONSTRAINT publicacion_enlace_check
  CHECK (char_length(enlace) <= 500);
ALTER TABLE publicacion ADD COLUMN reproductor text CHECK (char_length(reproductor) <= 1000);
ALTER TABLE publicacion ADD COLUMN es_archivo boolean NOT NULL DEFAULT false;
GRANT SELECT (reproductor, es_archivo) ON publicacion TO parce_publico;
```

- [ ] **Step 3: Puerto**

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reproductor {
    Archivo(String),
    Marco(String),
}
// en Medio:
    /// De cualquier otro sitio (spec 34).
    Web { enlace: String, reproductor: Option<Reproductor> },
```

- [ ] **Step 4: Repositorio.** Las dos consultas pasan a `SELECT id, red, enlace, reproductor, es_archivo, portada, texto` y `medio` a:

```rust
pub(super) fn medio(
    red: Option<String>,
    enlace: Option<String>,
    reproductor: Option<String>,
    es_archivo: bool,
) -> Result<Medio, ErrorRepositorio> {
    match (red, enlace) {
        (None, None) => Ok(Medio::Foto),
        (Some(red), Some(enlace)) if red == "web" => Ok(Medio::Web {
            enlace,
            reproductor: reproductor.map(|r| match es_archivo {
                true => Reproductor::Archivo(r),
                false => Reproductor::Marco(r),
            }),
        }),
        // lo demás como hoy
    }
}
```

Al insertar:

```rust
        let (tipo, red, enlace, reproductor, es_archivo) = match medio {
            Medio::Foto => ("foto", None, None, None, false),
            Medio::Video { red, enlace } => {
                ("video", Some(red.codigo()), Some(enlace.as_str()), None, false)
            }
            Medio::Web { enlace, reproductor } => {
                let (direccion, archivo) = match reproductor {
                    Some(Reproductor::Archivo(r)) => (Some(r.as_str()), true),
                    Some(Reproductor::Marco(r)) => (Some(r.as_str()), false),
                    None => (None, false),
                };
                ("video", Some("web"), Some(enlace.as_str()), direccion, archivo)
            }
        };
```

con las dos columnas en el `INSERT` (`$8`, `$9`).

- [ ] **Step 5:** `sqlx migrate run`, `cargo test -p infrastructure` — PASS. Commit.

---

### Task 3: Consultar la página

**Files:** Create `infrastructure/src/web.rs`; modify `infrastructure/src/portadas.rs`, `application/src/puertos_portafolio.rs`; test `infrastructure/tests/web.rs`.

**Produces:** `DeLaWeb { portada: Option<Vec<u8>>, reproductor: Option<Reproductor> }`; `ObtenedorDePortadas::de_la_web(&self, enlace: &str) -> DeLaWeb`; `ConsultaWeb::{new(), en(permitida: fn(&Url) -> bool, ip: fn(IpAddr) -> bool)}`.

- [ ] **Step 1: Pruebas** con un servidor local como el de `tests/portadas.rs`, con rutas: `/foto` (`content-type: image/jpeg`), `/pagina` (HTML con `og:image` = `/foto` y `twitter:player` = `/embed`), `/video` (HTML con `og:video` = `/v.mp4`), `/salta` (302 a `/pagina`), `/vueltas` (302 a sí misma). Casos: portada de `/foto` y `/pagina`; `Marco`, `Archivo`; `/salta` sigue; `/vueltas` no entrega nada; con `ip: domain::direccion_publica` y el enlace `https://127.0.0.1…` o `localtest.me` no entrega nada; un enlace que termina en `.mp4` entrega `Archivo` sin consultar.
- [ ] **Step 2: Puerto**

```rust
#[derive(Debug, Default, Clone)]
pub struct DeLaWeb {
    pub portada: Option<Vec<u8>>,
    pub reproductor: Option<Reproductor>,
}
// en el trait:
    async fn de_la_web(&self, _enlace: &str) -> DeLaWeb {
        DeLaWeb::default()
    }
```

- [ ] **Step 3: Adaptador**

```rust
//! Consulta la página de un enlace de cualquier sitio, solo en internet (spec 34, §3).

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use application::{DeLaWeb, Reproductor};
use domain::{MAX_PORTADA, direccion_publica, es_archivo_de_video, leer_anuncio, leer_web};
use reqwest::{Url, dns, header};

const MAX_HTML: usize = 512 * 1024;
const SALTOS: usize = 3;

/// Entrega solo las direcciones permitidas: es a las que se conecta el cliente.
struct SoloPublicas(fn(IpAddr) -> bool);

impl dns::Resolve for SoloPublicas {
    fn resolve(&self, nombre: dns::Name) -> dns::Resolving {
        let permitida = self.0;
        Box::pin(async move {
            let todas = tokio::net::lookup_host((nombre.as_str(), 0)).await?;
            let buenas: Vec<SocketAddr> = todas.filter(|d| permitida(d.ip())).collect();
            if buenas.is_empty() {
                return Err("sin dirección pública".into());
            }
            Ok(Box::new(buenas.into_iter()) as dns::Addrs)
        })
    }
}

pub struct ConsultaWeb {
    cliente: reqwest::Client,
    permitida: fn(&Url) -> bool,
}

impl ConsultaWeb {
    pub fn new() -> Result<Self, reqwest::Error> {
        // Cada salto se vuelve a validar; una IP escrita no pasa por el resolvedor y aquí se rechaza.
        Self::en(|url| leer_web(url.as_str()).is_some(), direccion_publica)
    }

    pub fn en(
        permitida: fn(&Url) -> bool,
        ip: fn(IpAddr) -> bool,
    ) -> Result<Self, reqwest::Error> {
        let cliente = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(5))
            .no_proxy()
            .dns_resolver(Arc::new(SoloPublicas(ip)))
            .user_agent("parce-flow (+https://parceflow.com)")
            .build()?;
        Ok(Self { cliente, permitida })
    }

    /// Sigue hasta tres saltos comprobando cada destino.
    async fn pedir(&self, mut url: Url) -> Option<(Url, reqwest::Response)> {
        for _ in 0..=SALTOS {
            if !(self.permitida)(&url) {
                return None;
            }
            let respuesta = self.cliente.get(url.clone()).send().await.ok()?;
            if !respuesta.status().is_redirection() {
                return respuesta.status().is_success().then_some((url, respuesta));
            }
            let destino = respuesta.headers().get(header::LOCATION)?.to_str().ok()?;
            url = url.join(destino).ok()?;
        }
        None
    }

    async fn imagen(&self, url: Url) -> Option<Vec<u8>> {
        let (_, respuesta) = self.pedir(url).await?;
        leer(respuesta, MAX_PORTADA, false).await
    }

    /// Lo que la página anuncia sirve si es `https` y de un sitio que podríamos aceptar.
    fn aceptable(&self, base: &Url, direccion: Option<String>) -> Option<String> {
        let url = base.join(&direccion?).ok()?;
        ((self.permitida)(&url) && url.as_str().len() <= 1000).then(|| url.into())
    }

    pub async fn consultar(&self, enlace: &str) -> DeLaWeb {
        if es_archivo_de_video(enlace) {
            return DeLaWeb {
                portada: None,
                reproductor: Some(Reproductor::Archivo(enlace.into())),
            };
        }
        self.de_la_pagina(enlace).await.unwrap_or_default()
    }

    async fn de_la_pagina(&self, enlace: &str) -> Option<DeLaWeb> {
        let (url, respuesta) = self.pedir(Url::parse(enlace).ok()?).await?;
        let tipo = respuesta.headers().get(header::CONTENT_TYPE);
        let tipo = tipo.and_then(|v| v.to_str().ok()).unwrap_or_default().to_owned();
        if tipo.starts_with("image/") {
            return Some(DeLaWeb {
                portada: leer(respuesta, MAX_PORTADA, false).await,
                reproductor: None,
            });
        }
        if !tipo.starts_with("text/html") {
            return None;
        }
        let html = leer(respuesta, MAX_HTML, true).await?;
        let anuncio = leer_anuncio(&String::from_utf8_lossy(&html));
        let portada = match anuncio.imagen.and_then(|i| url.join(&i).ok()) {
            Some(imagen) => self.imagen(imagen).await,
            None => None,
        };
        let reproductor = self
            .aceptable(&url, anuncio.archivo)
            .map(Reproductor::Archivo)
            .or_else(|| self.aceptable(&url, anuncio.marco).map(Reproductor::Marco));
        Some(DeLaWeb { portada, reproductor })
    }
}

/// Hasta `maximo` bytes. Si `recorta`, se queda con el comienzo; si no, rechaza.
async fn leer(mut respuesta: reqwest::Response, maximo: usize, recorta: bool) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    while let Some(trozo) = respuesta.chunk().await.ok()? {
        if bytes.len() + trozo.len() > maximo {
            if !recorta {
                return None;
            }
            bytes.extend_from_slice(&trozo[..maximo - bytes.len()]);
            break;
        }
        bytes.extend_from_slice(&trozo);
    }
    Some(bytes)
}
```

`PortadasPorOembed` guarda un `ConsultaWeb` (creado en `new` y en `en`) y su `de_la_web` llama a `self.web.consultar(enlace)`. `tokio` necesita la función `net` en `infrastructure`.

Las pruebas usan `en` con `permitida = |u| u.host_str() == Some("127.0.0.1")`.

- [ ] **Step 4:** `cargo test -p infrastructure --test web` — PASS. Commit.

---

### Task 4: Caso de uso y API

**Files:** `application/src/portafolio.rs`, `api/src/portafolio.rs`, sus pruebas, contrato y `esquema.d.ts`.

- [ ] **Step 1: Pruebas.** Caso de uso: un enlace de Pexels usa la portada y el reproductor de `de_la_web`; sin portada responde `PortadaRequerida`; con imagen propia se publica igual. La prueba `rechaza_lo_que_no_vale` pasa a usar `http://vimeo.com/1`, igual que la de la API. API: `archivo` es `true` para un `.mp4`.
- [ ] **Step 2: Caso de uso.** Se decide el medio antes de guardar:

```rust
        let video = match enlace.filter(|e| !e.is_empty()) {
            Some(enlace) => Some(match leer_video(enlace) {
                Some((red, enlace)) => Enlace::Red(red, enlace),
                None => Enlace::Web(leer_web(enlace).ok_or(ErrorAcceso::EnlaceNoValido)?),
            }),
            None => None,
        };
```

con `enum Enlace { Red(RedVideo, String), Web(String) }`, y en el `match`:

```rust
            (Some(Enlace::Web(enlace)), propia) => {
                let hallado = self.portadas.de_la_web(&enlace).await;
                let portada = match propia {
                    Some(propia) => propia,
                    None => hallado
                        .portada
                        .and_then(|bytes| imagen(bytes, MAX_PORTADA))
                        .ok_or(ErrorAcceso::PortadaRequerida)?,
                };
                (portada, Medio::Web { enlace, reproductor: hallado.reproductor })
            }
```

- [ ] **Step 3: API.** `PublicacionDato` suma `archivo: bool` («el reproductor es un archivo de video»), y:

```rust
            Medio::Web { enlace, reproductor } => {
                let (reproductor, archivo) = match reproductor {
                    Some(Reproductor::Archivo(r)) => (Some(r), true),
                    Some(Reproductor::Marco(r)) => (Some(r), false),
                    None => (None, false),
                };
                (Some("web".to_owned()), Some(enlace), reproductor, archivo)
            }
```

- [ ] **Step 4:** `cargo test -p application -p api`, contrato y `npm run api:tipos`. Commit.

---

### Task 5: Web, política y privacidad

**Files:** `web/src/features/portafolio/{redes.ts,Muro.tsx,Publicar.tsx}`, `barbero/Visor.tsx`, `componentes/Mensaje.tsx`, `worker/index.ts`, `reserva/Privacidad.tsx`, `ayuda/temas.ts`, sus pruebas y `e2e/datos.ts`.

- [ ] **Step 1: Pruebas.** Visor: con `archivo: true`, «Reproducir» pone un `<video>` y ningún `iframe`; con `red: 'web'` el `iframe` lleva `sandbox="allow-scripts allow-same-origin allow-presentation"`; sin reproductor, solo «Abrir en pexels.com». Worker: `frame-src https:` y `media-src 'self' https:`.
- [ ] **Step 2: Nombre del sitio** en `redes.ts`:

```ts
/** Cómo se llama de dónde viene: la red, o el dominio si es otro sitio. */
export function sitio(p: { red?: string | null; enlace?: string | null }) {
  if (!p.red) return null;
  return RED_VIDEO[p.red] ?? new URL(p.enlace!).hostname.replace(/^www\./, '');
}
```

`Muro` y `Visor` usan `sitio(p)`. En `Muro`, para `web` el nombre accesible es el dominio (más «: texto») y la etiqueta se recorta con `max-w-[calc(100%-0.5rem)] truncate`.

- [ ] **Step 3: Visor.** En `Pieza`, al reproducir:

```tsx
    if (p.archivo) {
      return <video src={p.reproductor} title={alt} controls autoPlay playsInline className="size-full rounded-3xl" />;
    }
    return (
      <iframe
        src={p.reproductor}
        title={alt}
        sandbox={p.red === 'web' ? SANDBOX_AJENO : SANDBOX}
        allow="autoplay; encrypted-media; fullscreen; picture-in-picture"
        className="size-full rounded-3xl border-0"
      />
    );
```

con `const SANDBOX_AJENO = 'allow-scripts allow-same-origin allow-presentation';`. «Abrir en {sitio}» usa `break-all` para dominios largos.

- [ ] **Step 4: Publicar y mensajes.** `maxLength={500}`; ayuda bajo el campo: «De cualquier sitio que empiece por https://. En Drive, un archivo compartido con «cualquiera con el enlace».»; `enlace_no_valido`: «Pega un enlace que empiece por https://. De YouTube, TikTok, Instagram, Facebook o Drive, el de un video o archivo, no el de un perfil o carpeta.»
- [ ] **Step 5: Worker.** `frame-src https:` y `media-src 'self' https:` (se quita `REPRODUCTORES`).
- [ ] **Step 6: Privacidad y ayuda.** «Los videos y los enlaces son de sitios de terceros (YouTube, TikTok, Instagram, Facebook, Google Drive o el que ponga la barbería)…». Versión sin cambio (`2027-01-02`, aún sin publicar en producción). `temas.ts`: «pega el enlace de un video de cualquier sitio».
- [ ] **Step 7:** Comprobaciones completas de `backend/` y `web/`, incluida `e2e/pantallas.spec.ts` (con un trabajo de un dominio largo en `datos.ts`). Commit, subir, PR a `develop`.

---

### Task 6: Probar en pruebas y publicar

- [ ] En pruebas, con la extensión: un enlace de cada sitio conocido, uno de Pexels, un `.mp4`, una página con `og:image` y una sin nada; «Reproducir» en cada uno y la consola sin avisos de CSP.
- [ ] CHANGELOG `v2.4.0` en `develop`, PR `develop` → `main`, etiqueta `v2.4.0`, comprobar `parceflow.com`.
