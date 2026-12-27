# Despliegue (06a), plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Publicar parce-flow en pruebas y en producción, sin pago mensual, con respaldos y vigilancia.

**Architecture:** Un Worker de Cloudflare sirve la web y reenvía `/v1` a Cloud Run con un secreto y la IP del cliente. La API guarda las fotos y las marcas de borrado en R2. GitHub Actions publica y respalda.

**Tech Stack:** Rust (axum, sqlx), TypeScript (Cloudflare Workers, Vitest), GitHub Actions, Google Cloud Run y Secret Manager, Neon (PostgreSQL 18), Cloudflare R2 y Turnstile, `age`.

**Spec:** `docs/superpowers/specs/2026-12-26-06a-despliegue-design.md` (aprobado el 2026-12-26) y ADR 013.

**Orden:** las tareas 1 a 7 no necesitan cuentas. La 8 se hace con el usuario, paso a paso. La 9 publica.

## Global Constraints

- Sin pago mensual. Región: Cloud Run `us-east4`, Neon `us-east-1`. Cloud Run: 0 a 2 instancias.
- Nombres: Workers `parce-flow-pruebas` y `parce-flow`; servicio de Cloud Run `parce-api`; repositorio de imágenes `parce`; secretos `parce-api-env` y `parce-firebase`; buckets `parce-flow-fotos-pruebas`, `parce-flow-fotos` y `parce-flow-respaldos`.
- Registros: sin nombres, celulares, códigos de enlace ni IP.
- Ningún secreto entra al repositorio ni se escribe en el chat.
- El PC no tiene Docker ni WSL. Los comandos de Google Cloud se corren en Cloud Shell (navegador).
- PostgreSQL local en el puerto 5433. Con la API corriendo, compilar con `CARGO_TARGET_DIR=target/despliegue`. No detener programas del usuario.
- Rama `feature/spec-despliegue`. Cada commit termina con `Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>`. Nunca agregar `backend/.sqlx/`.
- Antes de cada commit, en `backend/`: `cargo fmt --all` y `cargo clippy --all-targets -- -D warnings`. En `web/`, Prettier solo en los archivos tocados: `npx prettier --write --single-quote --print-width 100 <archivos>`.

## Archivos

| Archivo | Responsabilidad |
|---|---|
| `backend/crates/api/src/borde.rs` | Secreto del proxy y registro por petición |
| `backend/crates/infrastructure/src/r2.rs` | Firma S3, fotos y marcas en R2 |
| `backend/crates/application/src/puertos_clientes.rs` | Puerto `RegistroDeBorrados` |
| `backend/crates/infrastructure/src/postgres/borrados.rs` | Aplicar una marca tras restaurar |
| `web/worker/index.ts`, `web/wrangler.jsonc` | El Worker y sus dos entornos |
| `backend/Dockerfile` | Imagen con el binario ya compilado |
| `.github/workflows/publicar.yml`, `respaldo.yml` | Publicación y respaldo |
| `backend/scripts/restaurar.ps1` | Restaurar en el PC del fundador |
| `docs/operacion/despliegue.md` | Cómo operar lo publicado |

---

### Task 1: Secreto del proxy y registro por petición

**Files:**
- Create: `backend/crates/api/src/borde.rs`
- Create: `backend/crates/api/tests/borde.rs`
- Modify: `backend/crates/api/src/lib.rs`, `backend/crates/api/src/main.rs`, `backend/crates/api/Cargo.toml`, `backend/.env.example`
- Modify: `docs/superpowers/specs/2026-12-26-06a-despliegue-design.md:3`, `docs/superpowers/specs/2026-12-25-plan-maestro-design.md` (fila 06a)

**Interfaces:**
- Produces: `api::borde(app: Router, secreto: Option<String>) -> Router` y `api::borde_con(app, secreto, salida: api::Salida) -> Router`, con `Salida = Arc<dyn Fn(String) + Send + Sync>`. Cabeceras `x-proxy-secreto` y `x-peticion-id`.

- [ ] **Step 1: Marcar el spec como aprobado**

En el spec, línea 3: `**Fecha:** 2026-12-26 · **Estado:** aprobado el 2026-12-26.` En el plan maestro, quitar `(en revisión)` de la fila 06a y poner `(aprobado)`.

- [ ] **Step 2: Escribir las pruebas que fallan** (`backend/crates/api/tests/borde.rs`)

```rust
//! El secreto del proxy y el registro por petición.

use std::sync::{Arc, Mutex};

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
    routing::get,
};
use serde_json::Value;
use tower::ServiceExt;

fn montar(secreto: Option<&str>) -> (Router, Arc<Mutex<Vec<String>>>) {
    let lineas = Arc::new(Mutex::new(Vec::new()));
    let guardadas = lineas.clone();
    let app = Router::new().route("/v1/barberias/{id}/clientes", get(|| async { "ok" }));
    let app = api::borde_con(
        app,
        secreto.map(str::to_owned),
        Arc::new(move |linea| guardadas.lock().unwrap().push(linea)),
    );
    (app, lineas)
}

async fn estado(app: &Router, ruta: &str, cabeceras: &[(&str, &str)]) -> StatusCode {
    let mut peticion = Request::builder().uri(ruta);
    for (nombre, valor) in cabeceras {
        peticion = peticion.header(*nombre, *valor);
    }
    app.clone()
        .oneshot(peticion.body(Body::empty()).unwrap())
        .await
        .unwrap()
        .status()
}

#[tokio::test]
async fn con_secreto_solo_entra_lo_que_lo_trae() {
    let (app, _) = montar(Some("abc123"));
    let ruta = "/v1/barberias/1/clientes";
    assert_eq!(estado(&app, ruta, &[]).await, StatusCode::FORBIDDEN);
    for otro in ["abc124", "abc", "abc1234"] {
        let cabeceras = [("x-proxy-secreto", otro)];
        assert_eq!(estado(&app, ruta, &cabeceras).await, StatusCode::FORBIDDEN);
    }
    let cabeceras = [("x-proxy-secreto", "abc123")];
    assert_eq!(estado(&app, ruta, &cabeceras).await, StatusCode::OK);
    // Lo que no existe tampoco se asoma sin el secreto.
    assert_eq!(estado(&app, "/nada", &[]).await, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn sin_secreto_todo_sigue_como_antes() {
    let (app, _) = montar(None);
    assert_eq!(estado(&app, "/v1/barberias/1/clientes", &[]).await, StatusCode::OK);
}

#[tokio::test]
async fn el_registro_no_lleva_datos() {
    let (app, lineas) = montar(None);
    estado(
        &app,
        "/v1/barberias/b4rb3r14/clientes?buscar=Camila",
        &[("x-peticion-id", "8f1c-BOG"), ("x-cliente-ip", "181.1.2.3")],
    )
    .await;
    estado(&app, "/camila/3000000000", &[("x-peticion-id", "con espacio")]).await;

    let lineas = lineas.lock().unwrap();
    let todo = lineas.join("\n");
    for dato in ["Camila", "camila", "b4rb3r14", "181.1.2.3", "3000000000", "con espacio"] {
        assert!(!todo.contains(dato), "{dato}");
    }
    let primera: Value = serde_json::from_str(&lineas[0]).unwrap();
    assert_eq!(primera["id"], "8f1c-BOG");
    assert_eq!(primera["metodo"], "GET");
    assert_eq!(primera["ruta"], "/v1/barberias/{id}/clientes");
    assert_eq!(primera["estado"], 200);
    assert_eq!(primera["severity"], "INFO");
    assert!(primera["ms"].is_u64());
    let segunda: Value = serde_json::from_str(&lineas[1]).unwrap();
    assert_eq!(segunda["ruta"], "sin_ruta");
}
```

- [ ] **Step 3: Verificar que fallan**

Run: `cargo test -p api --test borde`
Expected: FAIL, `cannot find function borde_con in crate api`.

- [ ] **Step 4: Implementar** (`backend/crates/api/src/borde.rs`)

```rust
//! Lo que envuelve a la API publicada: el secreto del proxy y un registro por petición.

use std::sync::Arc;
use std::time::Instant;

use axum::{
    Router,
    extract::{MatchedPath, Request, State},
    http::{HeaderMap, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
};
use serde_json::json;
use uuid::Uuid;

/// A dónde va cada línea del registro.
pub type Salida = Arc<dyn Fn(String) + Send + Sync>;

#[derive(Clone)]
struct Borde {
    secreto: Option<Arc<str>>,
    salida: Salida,
}

pub fn borde(app: Router, secreto: Option<String>) -> Router {
    borde_con(app, secreto, Arc::new(|linea| println!("{linea}")))
}

pub fn borde_con(app: Router, secreto: Option<String>, salida: Salida) -> Router {
    let estado = Borde {
        secreto: secreto.map(Into::into),
        salida,
    };
    app.layer(middleware::from_fn_with_state(estado, atender))
}

async fn atender(State(borde): State<Borde>, peticion: Request, siguiente: Next) -> Response {
    let inicio = Instant::now();
    let metodo = peticion.method().clone();
    // La plantilla de la ruta, nunca la dirección: ahí pueden ir datos.
    let ruta = peticion
        .extensions()
        .get::<MatchedPath>()
        .map_or_else(|| "sin_ruta".to_owned(), |r| r.as_str().to_owned());
    let id = identificador(peticion.headers());
    let respuesta = if autorizada(borde.secreto.as_deref(), peticion.headers()) {
        siguiente.run(peticion).await
    } else {
        StatusCode::FORBIDDEN.into_response()
    };
    let estado = respuesta.status();
    (borde.salida)(
        json!({
            "severity": if estado.is_server_error() { "ERROR" } else { "INFO" },
            "id": id,
            "metodo": metodo.as_str(),
            "ruta": ruta,
            "estado": estado.as_u16(),
            "ms": u64::try_from(inicio.elapsed().as_millis()).unwrap_or(u64::MAX),
        })
        .to_string(),
    );
    respuesta
}

/// El del Worker, si tiene forma de identificador; si no, uno nuevo.
fn identificador(cabeceras: &HeaderMap) -> String {
    cabeceras
        .get("x-peticion-id")
        .and_then(|v| v.to_str().ok())
        .filter(|v| v.len() <= 64 && v.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
        .map_or_else(|| Uuid::new_v4().to_string(), str::to_owned)
}

fn autorizada(secreto: Option<&str>, cabeceras: &HeaderMap) -> bool {
    let Some(secreto) = secreto else { return true };
    cabeceras
        .get("x-proxy-secreto")
        .is_some_and(|v| iguales(v.as_bytes(), secreto.as_bytes()))
}

/// No corta en el primer byte distinto, para no delatar cuánto se acertó.
fn iguales(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |d, (x, y)| d | (x ^ y)) == 0
}
```

En `lib.rs`: agregar `mod borde;` y `pub use borde::{Salida, borde, borde_con};`.
En `api/Cargo.toml`: `uuid = { version = "1", features = ["serde", "v4"] }`.
En `main.rs`, envolver la aplicación ya unida:

```rust
    let app = api::borde(app, variable("PROXY_SECRETO").ok());
```

(justo antes de `into_make_service_with_connect_info`).

En `.env.example`, al final:

```
# Secreto que el Worker manda en cada petición. Vacío en desarrollo: no se exige.
PROXY_SECRETO=
```

- [ ] **Step 5: Verificar que pasan**

Run: `cargo test -p api`
Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add backend/crates/api backend/.env.example docs/superpowers
git commit -m "feat(api): secreto del proxy y registro por petición sin datos"
```

---

### Task 2: Fotos en R2

**Files:**
- Create: `backend/crates/infrastructure/src/r2.rs`
- Create: `backend/crates/infrastructure/tests/r2.rs`
- Modify: `backend/crates/infrastructure/src/lib.rs`, `backend/crates/infrastructure/src/disco.rs`

**Interfaces:**
- Consumes: `application::{AlmacenDeImagenes, ErrorRepositorio}`, `domain::TipoImagen`.
- Produces: `infrastructure::r2::R2` con `R2::new(cuenta: &str, bucket: &str, id: String, secreto: String) -> Result<R2, String>`, `R2::en(extremo: &str, bucket, id, secreto)`, `async fn poner(&self, clave: &str, cuerpo: Vec<u8>) -> Result<(), ErrorRepositorio>`; `r2::autorizacion(...)`; `disco::tipo_de(nombre: &str) -> Option<TipoImagen>`.

- [ ] **Step 1: Escribir las pruebas que fallan** (`tests/r2.rs`)

```rust
//! Las fotos en R2 contra un servidor de mentira.

use application::AlmacenDeImagenes;
use domain::TipoImagen;
use infrastructure::r2::{R2, autorizacion};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::oneshot;

/// Responde una sola petición y entrega lo que le llegó.
async fn servidor(
    estado: &'static str,
    cuerpo: &'static [u8],
) -> (String, oneshot::Receiver<String>) {
    let escucha = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", escucha.local_addr().unwrap());
    let (enviar, recibida) = oneshot::channel();
    tokio::spawn(async move {
        let (mut conexion, _) = escucha.accept().await.unwrap();
        let mut leido = Vec::new();
        let mut trozo = [0; 4096];
        loop {
            let n = conexion.read(&mut trozo).await.unwrap();
            leido.extend_from_slice(&trozo[..n]);
            let texto = String::from_utf8_lossy(&leido);
            let completa = texto.split_once("\r\n\r\n").is_some_and(|(cabeza, resto)| {
                let largo = cabeza
                    .to_ascii_lowercase()
                    .lines()
                    .find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok())
                    .unwrap_or(0_usize);
                resto.len() >= largo
            });
            if completa || n == 0 {
                break;
            }
        }
        let cabeza = format!(
            "HTTP/1.1 {estado}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
            cuerpo.len()
        );
        let _ = conexion.write_all(cabeza.as_bytes()).await;
        let _ = conexion.write_all(cuerpo).await;
        let _ = enviar.send(String::from_utf8_lossy(&leido).into_owned());
    });
    (url, recibida)
}

fn r2(url: &str) -> R2 {
    R2::en(url, "fotos", "CLAVE".into(), "secreto".into()).unwrap()
}

/// El ejemplo «GET object» de la documentación de AWS Signature V4.
#[test]
fn firma_como_el_ejemplo_de_aws() {
    const VACIO: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    let firma = autorizacion(
        "AKIAIOSFODNN7EXAMPLE",                    // gitleaks:allow
        "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY", // gitleaks:allow
        "us-east-1",
        "GET",
        "/test.txt",
        &[
            ("host", "examplebucket.s3.amazonaws.com"),
            ("range", "bytes=0-9"),
            ("x-amz-content-sha256", VACIO),
            ("x-amz-date", "20130524T000000Z"),
        ],
        VACIO,
        "20130524T000000Z",
    );
    assert!(
        firma.ends_with("Signature=f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41"),
        "{firma}"
    );
}

#[tokio::test]
async fn guarda_con_nombre_propio_y_firma() {
    let (url, recibida) = servidor("200 OK", b"").await;
    let nombre = r2(&url).guardar(TipoImagen::Png, b"datos").await.unwrap();
    assert!(nombre.ends_with(".png"));
    let peticion = recibida.await.unwrap().to_ascii_lowercase();
    assert!(peticion.starts_with(&format!("put /fotos/{nombre} ")));
    assert!(peticion.contains("authorization: aws4-hmac-sha256 credential=clave/"));
    assert!(peticion.contains("x-amz-date: "));
    assert!(peticion.ends_with("datos"));
}

#[tokio::test]
async fn lee_lo_que_hay_y_nada_si_no_esta() {
    let nombre = "00000000-0000-0000-0000-000000000000.png";
    let (url, _r) = servidor("200 OK", b"foto").await;
    assert_eq!(
        r2(&url).leer(nombre).await.unwrap(),
        Some((TipoImagen::Png, b"foto".to_vec()))
    );
    let (url, _r) = servidor("404 Not Found", b"").await;
    assert_eq!(r2(&url).leer(nombre).await.unwrap(), None);
}

#[tokio::test]
async fn borra() {
    let nombre = "00000000-0000-0000-0000-000000000000.png";
    let (url, recibida) = servidor("204 No Content", b"").await;
    r2(&url).borrar(nombre).await.unwrap();
    assert!(recibida.await.unwrap().starts_with(&format!("DELETE /fotos/{nombre} ")));
}

/// Nadie escucha: un nombre ajeno no llega a la red y una falla no suelta la dirección.
#[tokio::test]
async fn no_pide_nombres_ajenos_ni_cuenta_de_mas() {
    let almacen = r2("http://127.0.0.1:1");
    for nombre in ["../borrados/x", "borrados/a/b", "foto.png", ""] {
        assert_eq!(almacen.leer(nombre).await.unwrap(), None, "{nombre}");
        almacen.borrar(nombre).await.unwrap();
    }
    let error = almacen
        .guardar(TipoImagen::Png, b"x")
        .await
        .unwrap_err();
    assert!(!error.0.contains("127.0.0.1"), "{}", error.0);
}
```

- [ ] **Step 2: Verificar que fallan**

Run: `cargo test -p infrastructure --test r2`
Expected: FAIL, `could not find r2 in infrastructure`.

- [ ] **Step 3: Implementar**

En `disco.rs`, sacar la validación del método `ruta` a una función del módulo y usarla:

```rust
/// Solo los nombres que generan los almacenes: `uuid.extensión`.
pub(crate) fn tipo_de(nombre: &str) -> Option<TipoImagen> {
    let (base, extension) = nombre.split_once('.')?;
    let id: Uuid = base.parse().ok()?;
    if id.to_string() != base {
        return None;
    }
    TipoImagen::desde_extension(extension)
}
```

```rust
    fn ruta(&self, nombre: &str) -> Option<(PathBuf, TipoImagen)> {
        Some((self.0.join(nombre), tipo_de(nombre)?))
    }
```

`src/r2.rs`:

```rust
//! Cloudflare R2 por su interfaz de S3, con la firma V4 de AWS.

use std::time::Duration;

use application::{AlmacenDeImagenes, ErrorRepositorio};
use async_trait::async_trait;
use aws_lc_rs::{digest, hmac};
use domain::TipoImagen;
use reqwest::{Method, StatusCode, Url};
use uuid::Uuid;

use crate::disco::tipo_de;

pub struct R2 {
    cliente: reqwest::Client,
    /// `extremo/bucket`.
    base: String,
    id: String,
    secreto: String,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn huella(bytes: &[u8]) -> String {
    hex(digest::digest(&digest::SHA256, bytes).as_ref())
}

fn hmac_de(clave: &[u8], dato: &str) -> hmac::Tag {
    hmac::sign(&hmac::Key::new(hmac::HMAC_SHA256, clave), dato.as_bytes())
}

/// La cabecera `Authorization`. `cabeceras` van en minúsculas y en orden alfabético.
#[allow(clippy::too_many_arguments)]
pub fn autorizacion(
    id: &str,
    secreto: &str,
    region: &str,
    metodo: &str,
    ruta: &str,
    cabeceras: &[(&str, &str)],
    cuerpo: &str,
    fecha: &str,
) -> String {
    let dia = &fecha[..8];
    let canonicas: String = cabeceras
        .iter()
        .map(|(n, v)| format!("{n}:{v}\n"))
        .collect();
    let firmadas = cabeceras
        .iter()
        .map(|(n, _)| *n)
        .collect::<Vec<_>>()
        .join(";");
    // La segunda línea vacía es la consulta: aquí nunca hay.
    let peticion = format!("{metodo}\n{ruta}\n\n{canonicas}\n{firmadas}\n{cuerpo}");
    let alcance = format!("{dia}/{region}/s3/aws4_request");
    let texto = format!(
        "AWS4-HMAC-SHA256\n{fecha}\n{alcance}\n{}",
        huella(peticion.as_bytes())
    );
    let mut clave = hmac_de(format!("AWS4{secreto}").as_bytes(), dia);
    for parte in [region, "s3", "aws4_request"] {
        clave = hmac_de(clave.as_ref(), parte);
    }
    let firma = hex(hmac_de(clave.as_ref(), &texto).as_ref());
    format!(
        "AWS4-HMAC-SHA256 Credential={id}/{alcance},SignedHeaders={firmadas},Signature={firma}"
    )
}

fn sin_direccion(error: reqwest::Error) -> ErrorRepositorio {
    ErrorRepositorio(format!("R2: {}", error.without_url()))
}

impl R2 {
    pub fn new(cuenta: &str, bucket: &str, id: String, secreto: String) -> Result<Self, String> {
        Self::en(
            &format!("https://{cuenta}.r2.cloudflarestorage.com"),
            bucket,
            id,
            secreto,
        )
    }

    pub fn en(extremo: &str, bucket: &str, id: String, secreto: String) -> Result<Self, String> {
        let base = format!("{extremo}/{bucket}");
        Url::parse(&base).map_err(|_| "la dirección de R2 no es válida".to_owned())?;
        Ok(Self {
            cliente: reqwest::Client::new(),
            base,
            id,
            secreto,
        })
    }

    async fn pedir(
        &self,
        metodo: Method,
        clave: &str,
        cuerpo: Vec<u8>,
    ) -> Result<reqwest::Response, ErrorRepositorio> {
        let url = Url::parse(&format!("{}/{clave}", self.base))
            .map_err(|_| ErrorRepositorio("R2: clave no válida".into()))?;
        let mut anfitrion = url.host_str().unwrap_or_default().to_owned();
        if let Some(puerto) = url.port() {
            anfitrion = format!("{anfitrion}:{puerto}");
        }
        let fecha = jiff::Timestamp::now()
            .strftime("%Y%m%dT%H%M%SZ")
            .to_string();
        let contenido = huella(&cuerpo);
        let firma = autorizacion(
            &self.id,
            &self.secreto,
            "auto",
            metodo.as_str(),
            url.path(),
            &[
                ("host", &anfitrion),
                ("x-amz-content-sha256", &contenido),
                ("x-amz-date", &fecha),
            ],
            &contenido,
            &fecha,
        );
        self.cliente
            .request(metodo, url)
            .timeout(Duration::from_secs(10))
            .header("authorization", firma)
            .header("x-amz-content-sha256", contenido)
            .header("x-amz-date", fecha)
            .body(cuerpo)
            .send()
            .await
            .map_err(sin_direccion)
    }

    pub async fn poner(&self, clave: &str, cuerpo: Vec<u8>) -> Result<(), ErrorRepositorio> {
        self.pedir(Method::PUT, clave, cuerpo)
            .await?
            .error_for_status()
            .map_err(sin_direccion)?;
        Ok(())
    }
}

#[async_trait]
impl AlmacenDeImagenes for R2 {
    async fn guardar(&self, tipo: TipoImagen, bytes: &[u8]) -> Result<String, ErrorRepositorio> {
        let nombre = format!("{}.{}", Uuid::new_v4(), tipo.extension());
        self.poner(&nombre, bytes.to_vec()).await?;
        Ok(nombre)
    }

    async fn leer(&self, nombre: &str) -> Result<Option<(TipoImagen, Vec<u8>)>, ErrorRepositorio> {
        let Some(tipo) = tipo_de(nombre) else {
            return Ok(None);
        };
        let respuesta = self.pedir(Method::GET, nombre, Vec::new()).await?;
        if respuesta.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let bytes = respuesta
            .error_for_status()
            .map_err(sin_direccion)?
            .bytes()
            .await
            .map_err(sin_direccion)?;
        Ok(Some((tipo, bytes.to_vec())))
    }

    async fn borrar(&self, nombre: &str) -> Result<(), ErrorRepositorio> {
        if tipo_de(nombre).is_none() {
            return Ok(());
        }
        self.pedir(Method::DELETE, nombre, Vec::new())
            .await?
            .error_for_status()
            .map_err(sin_direccion)?;
        Ok(())
    }
}
```

En `infrastructure/src/lib.rs`: `pub mod r2;`.

- [ ] **Step 4: Verificar que pasan**

Run: `cargo test -p infrastructure --test r2 --test disco`
Expected: PASS. Si `firma_como_el_ejemplo_de_aws` falla, el error está en la petición canónica: no tocar el valor esperado.

- [ ] **Step 5: Commit**

```bash
git add backend/crates/infrastructure
git commit -m "feat(fotos): almacén en R2 con firma V4"
```

---

### Task 3: Marcas de borrado (RS-05) y elección del almacén

**Files:**
- Modify: `backend/crates/application/src/puertos_clientes.rs`, `src/clientes.rs`, `src/lib.rs`
- Modify: `backend/crates/infrastructure/src/r2.rs`, `src/disco.rs`, `src/postgres.rs`
- Create: `backend/crates/infrastructure/src/postgres/borrados.rs`, `tests/borrados.rs`
- Modify: `backend/crates/api/src/main.rs`, `src/bin/parce.rs`, `tests/clientes.rs`, `backend/.env.example`

**Interfaces:**
- Consumes: `R2::new`, `R2::poner` (Task 2).
- Produces: `application::RegistroDeBorrados { async fn anotar(&self, barberia: Uuid, cliente: Uuid) -> Result<(), ErrorRepositorio> }`; `Clientes::new(identidades, repositorio, borrados: Arc<dyn RegistroDeBorrados>)`; `infrastructure::postgres::aplicar_borrado(pool: &PgPool, barberia: Uuid, cliente: Uuid) -> Result<bool, ErrorRepositorio>`; comando `parce borrados aplicar` (lee de la entrada estándar). Marca: objeto `borrados/{barberia}/{cliente}`.

- [ ] **Step 1: Escribir las pruebas que fallan**

En `api/tests/clientes.rs`, agregar el registro de mentira:

```rust
/// Guarda las marcas; la primera vez puede fallar.
#[derive(Default)]
struct Marcas {
    hechas: std::sync::Mutex<Vec<(Uuid, Uuid)>>,
    fallar: std::sync::atomic::AtomicBool,
}

#[async_trait]
impl application::RegistroDeBorrados for Marcas {
    async fn anotar(
        &self,
        barberia: Uuid,
        cliente: Uuid,
    ) -> Result<(), application::ErrorRepositorio> {
        if self.fallar.swap(false, std::sync::atomic::Ordering::SeqCst) {
            return Err(application::ErrorRepositorio("sin R2".into()));
        }
        self.hechas.lock().unwrap().push((barberia, cliente));
        Ok(())
    }
}
```

En `Prueba` agregar `marcas: Arc<Marcas>`; en `preparar`:

```rust
    let marcas = Arc::new(Marcas::default());
    let clientes = Clientes::new(
        identidades,
        Arc::new(RepositorioPostgres::new(api)),
        marcas.clone(),
    );
```

y devolver `marcas`. Al final del archivo:

```rust
#[sqlx::test(migrations = "../../migrations")]
async fn el_borrado_deja_marca_y_el_reintento_la_repone(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    let clave = Uuid::new_v4().to_string();
    let borrar = || {
        let peticion = Request::builder()
            .method(Method::DELETE)
            .uri(format!("{}/clientes/{}", p.mia, p.camila))
            .header(header::AUTHORIZATION, format!("Bearer {ANA}"))
            .header("idempotency-key", &clave)
            .body(Body::empty())
            .unwrap();
        let app = p.app.clone();
        async move { app.oneshot(peticion).await.unwrap().status() }
    };
    p.marcas.fallar.store(true, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(borrar().await, StatusCode::SERVICE_UNAVAILABLE);
    assert!(p.marcas.hechas.lock().unwrap().is_empty());
    assert_eq!(borrar().await, StatusCode::OK);
    let hechas = p.marcas.hechas.lock().unwrap().clone();
    assert_eq!(hechas.len(), 1);
    assert_eq!(hechas[0].1, p.camila);
    assert!(p.mia.ends_with(&hechas[0].0.to_string()));
}
```

`infrastructure/tests/borrados.rs`:

```rust
//! Volver a borrar a un cliente sobre una copia restaurada. PostgreSQL real.

use infrastructure::postgres::aplicar_borrado;
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use uuid::Uuid;

async fn id(base: &PgPool, sentencia: String) -> Uuid {
    sqlx::query_scalar(AssertSqlSafe(sentencia))
        .fetch_one(base)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_cliente_borrado_sigue_borrado(_: PgPoolOptions, opciones: PgConnectOptions) {
    let dueno = PgPool::connect_with(opciones).await.unwrap();
    let barberia = id(
        &dueno,
        "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
         VALUES ('el-corte', 'El Corte', 'America/Bogota', 'COP', current_date) RETURNING id"
            .into(),
    )
    .await;
    let sede = id(
        &dueno,
        format!("INSERT INTO sede (barberia_id, nombre) VALUES ('{barberia}', 'P') RETURNING id"),
    )
    .await;
    let servicio = id(
        &dueno,
        format!(
            "INSERT INTO servicio (barberia_id, nombre, duracion_min, precio)
             VALUES ('{barberia}', 'Corte', 30, 20000) RETURNING id"
        ),
    )
    .await;
    let barbero = id(
        &dueno,
        format!(
            "INSERT INTO barbero (barberia_id, sede_id, nombre, color)
             VALUES ('{barberia}', '{sede}', 'Santiago', 0) RETURNING id"
        ),
    )
    .await;
    let cliente = id(
        &dueno,
        format!(
            "INSERT INTO cliente (barberia_id, nombre, apellido, celular)
             VALUES ('{barberia}', 'Camila', 'Pérez', '+573000000000') RETURNING id"
        ),
    )
    .await;
    let cita = id(
        &dueno,
        format!(
            "INSERT INTO cita (barberia_id, barbero_id, servicio_id, cliente_id, periodo, estado,
                 precio, duracion_min, nombre, apellido, nota, clave, autorizacion_version)
             VALUES ('{barberia}', '{barbero}', '{servicio}', '{cliente}',
                 tstzrange('2020-01-06 10:00-05', '2020-01-06 10:30-05'), 'completada',
                 20000, 30, 'Camila', 'Pérez', 'Sin máquina', gen_random_uuid(), 'v')
             RETURNING id"
        ),
    )
    .await;

    // Con la barbería equivocada no toca nada.
    assert!(!aplicar_borrado(&dueno, Uuid::new_v4(), cliente).await.unwrap());
    assert!(aplicar_borrado(&dueno, barberia, cliente).await.unwrap());
    assert!(!aplicar_borrado(&dueno, barberia, cliente).await.unwrap());

    let (nombre, nota): (String, String) =
        sqlx::query_as("SELECT nombre || apellido, nota FROM cita WHERE id = $1")
            .bind(cita)
            .fetch_one(&dueno)
            .await
            .unwrap();
    assert_eq!((nombre.as_str(), nota.as_str()), ("Cliente eliminado", ""));
    let fichas: i64 = sqlx::query_scalar("SELECT count(*) FROM cliente")
        .fetch_one(&dueno)
        .await
        .unwrap();
    assert_eq!(fichas, 0);
}
```

Al final de `bin/parce.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_una_marca_de_la_lista_de_r2() {
        let (b, c) = (uuid::Uuid::from_u128(1), uuid::Uuid::from_u128(2));
        let linea = format!("2026-12-26 10:00:00          8 borrados/{b}/{c}");
        assert_eq!(leer_marca(&linea), Some((b, c)));
        assert_eq!(leer_marca(&format!("borrados/{b}/{c}")), Some((b, c)));
        for mala in ["", "borrados/x/y", "otra/cosa", &format!("borrados/{b}")] {
            assert_eq!(leer_marca(mala), None, "{mala}");
        }
    }
}
```

- [ ] **Step 2: Verificar que fallan**

Run: `cargo test -p api -p infrastructure`
Expected: FAIL al compilar (`RegistroDeBorrados`, `aplicar_borrado`, `leer_marca` no existen).

- [ ] **Step 3: Implementar**

`puertos_clientes.rs`, al final (y exportarlo en `application/src/lib.rs` junto a `RepositorioClientes`):

```rust
/// Deja constancia, fuera de la base, de a quién se borró (RS-05).
#[async_trait]
pub trait RegistroDeBorrados: Send + Sync {
    async fn anotar(&self, barberia: Uuid, cliente: Uuid) -> Result<(), ErrorRepositorio>;
}
```

`clientes.rs`: campo `borrados: Arc<dyn RegistroDeBorrados>`, tercer parámetro de `new`, y:

```rust
    pub async fn anonimizar(
        &self,
        token: &str,
        barberia: Uuid,
        cliente: Uuid,
        clave: Uuid,
    ) -> Result<(), ErrorAcceso> {
        let m = self.del_dueno(token, barberia).await?;
        match self.repositorio.anonimizar(&m, cliente, clave).await? {
            Borrado::Hecho => {}
            // Un reintento: si la marca falló la primera vez, se deja ahora. La clave la
            // pone quien llama, así que se comprueba que la ficha de verdad ya no esté.
            Borrado::Repetido => {
                if self.repositorio.cliente(&m, cliente).await?.is_some() {
                    return Ok(());
                }
            }
            Borrado::ConCitas => return Err(ErrorAcceso::ClienteConCitas),
            Borrado::NoExiste => return Err(ErrorAcceso::NoEncontrada),
        }
        self.borrados.anotar(m.barberia_id, cliente).await?;
        Ok(())
    }
```

En `r2.rs`:

```rust
#[async_trait]
impl RegistroDeBorrados for R2 {
    async fn anotar(&self, barberia: Uuid, cliente: Uuid) -> Result<(), ErrorRepositorio> {
        self.poner(
            &format!("borrados/{barberia}/{cliente}"),
            b"borrado\n".to_vec(),
        )
        .await
    }
}
```

En `disco.rs`:

```rust
#[async_trait]
impl RegistroDeBorrados for AlmacenEnDisco {
    async fn anotar(&self, barberia: Uuid, cliente: Uuid) -> Result<(), ErrorRepositorio> {
        let carpeta = self.0.join("borrados").join(barberia.to_string());
        tokio::fs::create_dir_all(&carpeta).await.map_err(fallo)?;
        tokio::fs::write(carpeta.join(cliente.to_string()), b"borrado\n")
            .await
            .map_err(fallo)
    }
}
```

`postgres/borrados.rs`:

```rust
use application::ErrorRepositorio;
use sqlx::postgres::PgPool;
use uuid::Uuid;

use super::fallo;

/// Repite el borrado sobre una copia restaurada. Con el rol dueño de las tablas; sin el
/// candado ni la comprobación de citas por venir de `anonimizar_cliente`, porque el
/// borrado ya ocurrió. `false` si la ficha no estaba.
pub async fn aplicar_borrado(
    dueno: &PgPool,
    barberia: Uuid,
    cliente: Uuid,
) -> Result<bool, ErrorRepositorio> {
    let mut tx = dueno.begin().await.map_err(fallo)?;
    sqlx::query!(
        "UPDATE cita SET nombre = 'Cliente eliminado', apellido = '', nota = '',
             cliente_id = NULL, anonimizada_en = now()
         WHERE barberia_id = $1 AND cliente_id = $2",
        barberia,
        cliente
    )
    .execute(&mut *tx)
    .await
    .map_err(fallo)?;
    let ficha = sqlx::query!(
        "DELETE FROM cliente WHERE barberia_id = $1 AND id = $2",
        barberia,
        cliente
    )
    .execute(&mut *tx)
    .await
    .map_err(fallo)?;
    tx.commit().await.map_err(fallo)?;
    Ok(ficha.rows_affected() > 0)
}
```

En `postgres.rs`: `mod borrados;` y `pub use borrados::aplicar_borrado;`.

`bin/parce.rs`, completo (sin el módulo de pruebas):

```rust
//! Tareas de operación: `parce admin agregar <correo>` y `parce borrados aplicar`.

use infrastructure::postgres::{agregar_superadmin, aplicar_borrado, conectar};
use uuid::Uuid;

/// Una línea de la lista de R2 que termina en `borrados/{barbería}/{cliente}`.
fn leer_marca(linea: &str) -> Option<(Uuid, Uuid)> {
    let clave = linea.split_whitespace().next_back()?;
    let (barberia, cliente) = clave.strip_prefix("borrados/")?.split_once('/')?;
    Some((barberia.parse().ok()?, cliente.parse().ok()?))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    match argumentos.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["admin", "agregar", correo] if correo.contains('@') => {
            let pool = conectar(&std::env::var("DATABASE_URL")?)?;
            agregar_superadmin(&pool, correo).await?;
            println!("Listo. Entra con ese correo, ya verificado.");
            Ok(())
        }
        ["borrados", "aplicar"] => {
            let pool = conectar(&std::env::var("DATABASE_URL")?)?;
            let (mut marcas, mut borradas) = (0, 0);
            for linea in std::io::stdin().lines() {
                let linea = linea?;
                if linea.trim().is_empty() {
                    continue;
                }
                let (barberia, cliente) =
                    leer_marca(&linea).ok_or_else(|| format!("línea no reconocida: {linea}"))?;
                marcas += 1;
                if aplicar_borrado(&pool, barberia, cliente).await? {
                    borradas += 1;
                }
            }
            println!("{marcas} marcas revisadas, {borradas} fichas vueltas a borrar.");
            Ok(())
        }
        _ => Err("uso: parce admin agregar <correo> | parce borrados aplicar".into()),
    }
}
```

(`uuid` ya es dependencia de `api`.)

En `main.rs`, reemplazar la carpeta de fotos y pasar el almacén a `Catalogo` y `Clientes`:

```rust
    // Con R2 configurado las fotos y las marcas van allá; si no, a una carpeta local.
    let (fotos, borrados): (Arc<dyn AlmacenDeImagenes>, Arc<dyn RegistroDeBorrados>) =
        match variable("R2_BUCKET") {
            Ok(bucket) => {
                let r2 = Arc::new(R2::new(
                    &variable("R2_CUENTA")?,
                    &bucket,
                    variable("R2_ACCESS_KEY_ID")?,
                    variable("R2_SECRET_ACCESS_KEY")?,
                )?);
                (r2.clone(), r2)
            }
            Err(_) => {
                let carpeta = variable("CARPETA_FOTOS").unwrap_or_else(|_| "datos/fotos".into());
                let disco = Arc::new(AlmacenEnDisco::new(carpeta.into()));
                (disco.clone(), disco)
            }
        };
```

`Catalogo::new(identidades.clone(), Arc::new(RepositorioPostgres::new(base.clone())), fotos)` y `Clientes::new(identidades.clone(), Arc::new(RepositorioPostgres::new(base.clone())), borrados)`. Importar `AlmacenDeImagenes`, `RegistroDeBorrados` y `infrastructure::r2::R2`.

En `.env.example`:

```
# Fotos y marcas de borrado en R2 (publicado). Vacío: van a CARPETA_FOTOS.
R2_BUCKET=
R2_CUENTA=
R2_ACCESS_KEY_ID=
R2_SECRET_ACCESS_KEY=
```

- [ ] **Step 4: Verificar**

Run: `cargo test`
Expected: PASS, incluido `las_dependencias_apuntan_hacia_adentro`.

- [ ] **Step 5: Commit**

```bash
git add backend/crates backend/.env.example
git commit -m "feat(borrados): marcas fuera de la base y volver a aplicarlas"
```

---

### Task 4: El Worker

**Files:**
- Create: `web/worker/index.ts`, `web/worker/index.test.ts`, `web/wrangler.jsonc`
- Modify: `web/vite.config.ts` (`test.include`), `web/tsconfig.json` (`include`), `web/src/pruebas/preparar.ts`, `.gitignore`, `.github/workflows/ci.yml` (job `web`)

**Interfaces:**
- Produces: Worker con variables `API_URL`, `PROXY_SECRETO`, `FIREBASE_AUTH_DOMAIN` y binding `ASSETS`; entornos `pruebas` y `produccion`.

- [ ] **Step 1: Escribir la prueba que falla** (`web/worker/index.test.ts`)

```ts
// @vitest-environment node
import { afterEach, describe, expect, test, vi } from 'vitest';
import worker from './index';

const env = {
  API_URL: 'https://api.ejemplo.run.app',
  PROXY_SECRETO: 'secreto',
  FIREBASE_AUTH_DOMAIN: 'proyecto.firebaseapp.com',
  ASSETS: { fetch: async () => new Response('<html>', { headers: { etag: '"1"' } }) },
};

afterEach(() => vi.unstubAllGlobals());

function api() {
  const llamada = vi.fn(async (_: Request, __?: RequestInit) => new Response('{}'));
  vi.stubGlobal('fetch', llamada);
  return llamada;
}

describe('Worker', () => {
  test('reenvía /v1 con el secreto y la IP real, sin creer lo que llega', async () => {
    const llamada = api();
    await worker.fetch(
      new Request('https://parceflow.com/v1/publico/cita/asistencia?x=1', {
        method: 'POST',
        body: '{"a":1}',
        headers: {
          'cf-connecting-ip': '181.1.2.3',
          'cf-ray': '8f1c-BOG',
          'x-cliente-ip': '1.1.1.1',
          'x-proxy-secreto': 'inventado',
          'x-codigo-cita': 'codigo',
          cookie: 'a=1',
        },
      }),
      env,
    );
    const [peticion, opciones] = llamada.mock.calls[0];
    expect(peticion.url).toBe('https://api.ejemplo.run.app/v1/publico/cita/asistencia?x=1');
    expect(peticion.method).toBe('POST');
    expect(await peticion.text()).toBe('{"a":1}');
    expect(peticion.headers.get('x-proxy-secreto')).toBe('secreto');
    expect(peticion.headers.get('x-cliente-ip')).toBe('181.1.2.3');
    expect(peticion.headers.get('x-peticion-id')).toBe('8f1c-BOG');
    expect(peticion.headers.get('x-codigo-cita')).toBe('codigo');
    expect(peticion.headers.get('cookie')).toBeNull();
    expect(opciones?.redirect).toBe('manual');
  });

  test('lo demás es la web', async () => {
    const llamada = api();
    const respuesta = await worker.fetch(new Request('https://parceflow.com/v1x'), env);
    expect(await respuesta.text()).toBe('<html>');
    expect(respuesta.headers.get('etag')).toBe('"1"');
    expect(llamada).not.toHaveBeenCalled();
  });

  test('pone las cabeceras de seguridad en todo', async () => {
    api();
    for (const ruta of ['/', '/v1/salud']) {
      const { headers } = await worker.fetch(new Request(`https://parceflow.com${ruta}`), env);
      const csp = headers.get('content-security-policy') ?? '';
      expect(csp).toContain("default-src 'self'");
      expect(csp).toContain("frame-ancestors 'none'");
      expect(csp).toContain('https://proyecto.firebaseapp.com');
      expect(csp).not.toContain('unsafe');
      expect(headers.get('strict-transport-security')).toContain('max-age=31536000');
      expect(headers.get('x-content-type-options')).toBe('nosniff');
      expect(headers.get('referrer-policy')).toBe('strict-origin-when-cross-origin');
      expect(headers.get('cross-origin-opener-policy')).toBe('same-origin-allow-popups');
    }
  });
});
```

En `vite.config.ts`: `include: ['src/**/*.test.{ts,tsx}', 'worker/**/*.test.ts']`.
En `tsconfig.json`: `"include": ["src", "worker", "e2e", "playwright.config.ts", "vite.config.ts"]`.
En `preparar.ts`, para que sirva también sin navegador:

```ts
import { cleanup } from '@testing-library/react';
import { afterEach, vi } from 'vitest';

// Las pruebas del Worker corren sin navegador.
if (typeof window !== 'undefined') {
  // jsdom no implementa los diálogos modales.
  HTMLDialogElement.prototype.showModal ??= function () {
    this.setAttribute('open', '');
  };

  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
    localStorage.clear();
    delete document.documentElement.dataset.tema;
  });
}
```

- [ ] **Step 2: Verificar que falla**

Run (en `web/`): `npx vitest run worker`
Expected: FAIL, no encuentra `./index`.

- [ ] **Step 3: Implementar** (`web/worker/index.ts`)

```ts
/** Sirve la web y reenvía `/v1` a Cloud Run (ADR 013). */
interface Env {
  ASSETS: { fetch(peticion: Request): Promise<Response> };
  API_URL: string;
  PROXY_SECRETO: string;
  FIREBASE_AUTH_DOMAIN: string;
}

function reenviar(peticion: Request, { pathname, search }: URL, env: Env) {
  const envio = new Request(new URL(pathname + search, env.API_URL), peticion);
  // `set` pisa lo que haya escrito el cliente.
  envio.headers.set('x-proxy-secreto', env.PROXY_SECRETO);
  envio.headers.set('x-cliente-ip', peticion.headers.get('cf-connecting-ip') ?? '');
  envio.headers.set('x-peticion-id', peticion.headers.get('cf-ray') ?? crypto.randomUUID());
  envio.headers.delete('cookie');
  return fetch(envio, { redirect: 'manual' });
}

function asegurar(respuesta: Response, env: Env) {
  const salida = new Response(respuesta.body, respuesta);
  const csp = [
    "default-src 'self'",
    "script-src 'self' https://apis.google.com https://challenges.cloudflare.com",
    "style-src 'self'",
    "img-src 'self' data: blob:",
    "font-src 'self' data:",
    "connect-src 'self' https://identitytoolkit.googleapis.com https://securetoken.googleapis.com https://firestore.googleapis.com",
    `frame-src https://${env.FIREBASE_AUTH_DOMAIN} https://challenges.cloudflare.com`,
    "object-src 'none'",
    "base-uri 'self'",
    "form-action 'self'",
    "frame-ancestors 'none'",
  ];
  const cabeceras = {
    'content-security-policy': csp.join('; '),
    'strict-transport-security': 'max-age=31536000; includeSubDomains',
    'x-content-type-options': 'nosniff',
    'referrer-policy': 'strict-origin-when-cross-origin',
    // El inicio con Google abre una ventana que debe poder contestar.
    'cross-origin-opener-policy': 'same-origin-allow-popups',
    'permissions-policy': 'camera=(), microphone=(), geolocation=()',
  };
  for (const [nombre, valor] of Object.entries(cabeceras)) salida.headers.set(nombre, valor);
  return salida;
}

export default {
  async fetch(peticion: Request, env: Env) {
    const url = new URL(peticion.url);
    const respuesta = url.pathname.startsWith('/v1/')
      ? await reenviar(peticion, url, env)
      : await env.ASSETS.fetch(peticion);
    return asegurar(respuesta, env);
  },
};
```

`web/wrangler.jsonc`:

```jsonc
{
  "name": "parce-flow-pruebas",
  "main": "worker/index.ts",
  "compatibility_date": "2026-12-01",
  "assets": {
    "directory": "dist",
    "binding": "ASSETS",
    "not_found_handling": "single-page-application",
    // El Worker atiende todo, para poner las cabeceras también a los archivos.
    "run_worker_first": true,
  },
  // Sus registros guardarían la IP de cada visita.
  "observability": { "enabled": false },
  "env": {
    "pruebas": { "name": "parce-flow-pruebas", "workers_dev": true },
    "produccion": {
      "name": "parce-flow",
      "workers_dev": false,
      "preview_urls": false,
      "routes": [{ "pattern": "parceflow.com", "custom_domain": true }],
    },
  },
}
```

En `.gitignore`: `.wrangler/`.

En el job `web` de `ci.yml`, después de `npm run build`:

```yaml
      - run: npx --yes wrangler@4 deploy --dry-run --env produccion
```

- [ ] **Step 4: Verificar**

Run (en `web/`): `npm test; npm run lint; npm run build; npx --yes wrangler@4 deploy --dry-run --env produccion; npx --yes wrangler@4 deploy --dry-run --env pruebas`
Expected: pruebas, lint y build en verde; los dos `--dry-run` muestran el binding `ASSETS` sin avisos de configuración.

- [ ] **Step 5: Commit**

```bash
git add web .gitignore .github/workflows/ci.yml
git commit -m "feat(web): Worker que sirve la web, reenvía /v1 y pone la CSP"
```

---

### Task 5: Imagen de la API y configuración publicada

**Files:**
- Create: `backend/Dockerfile`
- Modify: `backend/Cargo.toml`, `backend/crates/api/src/main.rs`, `backend/.env.example`

**Interfaces:**
- Produces: variable `ENV_ARCHIVO` (ruta de un archivo `.env`); en Cloud Run (`K_SERVICE`) son obligatorias `PROXY_SECRETO` y `R2_BUCKET`.

- [ ] **Step 1: Implementar en `main.rs`**, reemplazando `dotenvy::dotenv().ok();`:

```rust
    // Publicada, los secretos llegan juntos en un archivo montado.
    match std::env::var("ENV_ARCHIVO") {
        Ok(ruta) => dotenvy::from_path(ruta)?,
        Err(_) => {
            dotenvy::dotenv().ok();
        }
    }
    // En Cloud Run, sin estas dos quedaría abierta o perdería las fotos al reiniciar.
    if std::env::var_os("K_SERVICE").is_some() {
        variable("PROXY_SECRETO")?;
        variable("R2_BUCKET")?;
    }
```

`backend/Cargo.toml`, al final:

```toml
[profile.release]
strip = true
```

`backend/Dockerfile` (el contexto es una carpeta con solo el binario `api`):

```dockerfile
# trixie: su glibc no es más vieja que la del ejecutor que compila (ubuntu-24.04).
FROM gcr.io/distroless/cc-debian13:nonroot
COPY api /usr/local/bin/api
ENTRYPOINT ["/usr/local/bin/api"]
```

En `.env.example`:

```
# Publicada: ruta del archivo con los secretos. En desarrollo no se usa.
# ENV_ARCHIVO=/secretos/api/.env
```

- [ ] **Step 2: Verificar el fallo cerrado y la lectura del archivo**

En `backend/`, con Git Bash:

Run: `K_SERVICE=x PROXY_SECRETO= R2_BUCKET= cargo run -p api --bin api`
Expected: termina con `falta la variable PROXY_SECRETO`.

Run: `ENV_ARCHIVO=no-existe.env cargo run -p api --bin api`
Expected: termina con un error de archivo no encontrado.

- [ ] **Step 3: Commit**

```bash
git add backend/Dockerfile backend/Cargo.toml backend/crates/api/src/main.rs backend/.env.example
git commit -m "feat(api): imagen para Cloud Run y secretos desde archivo"
```

---

### Task 6: Publicación automática

**Files:**
- Create: `.github/workflows/publicar.yml`
- Modify: `.github/workflows/ci.yml:1-12`

**Interfaces:**
- Consumes: `backend/Dockerfile` (Task 5), `web/wrangler.jsonc` (Task 4).
- Produces: variables del repositorio `{P}_GCP_PROYECTO`, `{P}_GCP_IDENTIDAD`, `{P}_WEB_URL`, `{P}_FIREBASE_API_KEY`, `{P}_FIREBASE_AUTH_DOMAIN`, `{P}_FIREBASE_APP_ID`, `{P}_TURNSTILE_SITE_KEY`, `{P}_R2_BUCKET` y `CLOUDFLARE_ACCOUNT_ID`; secretos `{P}_BASE_DUENO`, `{P}_PROXY_SECRETO` y `CLOUDFLARE_API_TOKEN`. `{P}` es `PRUEBAS` o `PROD`.

- [ ] **Step 1: Hacer reutilizable el CI.** En `ci.yml` reemplazar `on: push` por:

```yaml
on:
  push:
    # `develop` y las etiquetas corren estas pruebas desde publicar.yml.
    branches-ignore: [develop]
  workflow_call:
```

- [ ] **Step 2: Escribir `publicar.yml`**

```yaml
name: Publicar

on:
  push:
    branches: [develop]
    tags: ['v*']

permissions:
  contents: read

concurrency:
  group: publicar-${{ github.ref_type }}
  cancel-in-progress: false

jobs:
  pruebas:
    uses: ./.github/workflows/ci.yml

  entorno:
    runs-on: ubuntu-24.04
    outputs:
      prefijo: ${{ steps.elegir.outputs.prefijo }}
      nombre: ${{ steps.elegir.outputs.nombre }}
    steps:
      - uses: actions/checkout@v7
        with:
          fetch-depth: 0
      - id: elegir
        run: |
          set -euo pipefail
          if [ "$GITHUB_REF_TYPE" = tag ]; then
            git merge-base --is-ancestor "$GITHUB_SHA" origin/main \
              || { echo "La etiqueta no está en main"; exit 1; }
            echo "prefijo=PROD" >> "$GITHUB_OUTPUT"
            echo "nombre=produccion" >> "$GITHUB_OUTPUT"
          else
            echo "prefijo=PRUEBAS" >> "$GITHUB_OUTPUT"
            echo "nombre=pruebas" >> "$GITHUB_OUTPUT"
          fi

  publicar:
    needs: [pruebas, entorno]
    runs-on: ubuntu-24.04
    permissions:
      contents: read
      id-token: write
    services:
      postgres:
        image: postgres:18
        env:
          POSTGRES_PASSWORD: postgres
        ports:
          - 5432:5432
        options: >-
          --health-cmd pg_isready --health-interval 5s
          --health-timeout 5s --health-retries 10
    env:
      # Base temporal: solo para que sqlx revise las consultas al compilar.
      DATABASE_URL: postgres://parce_owner:parce_owner_local@localhost:5432/parce_dev
      ENTORNO: ${{ needs.entorno.outputs.nombre }}
      REGION: us-east4
      PROYECTO: ${{ vars[format('{0}_GCP_PROYECTO', needs.entorno.outputs.prefijo)] }}
      WEB_URL: ${{ vars[format('{0}_WEB_URL', needs.entorno.outputs.prefijo)] }}
      AUTH_DOMAIN: ${{ vars[format('{0}_FIREBASE_AUTH_DOMAIN', needs.entorno.outputs.prefijo)] }}
      CLOUDFLARE_ACCOUNT_ID: ${{ vars.CLOUDFLARE_ACCOUNT_ID }}
      CLOUDFLARE_API_TOKEN: ${{ secrets.CLOUDFLARE_API_TOKEN }}
    steps:
      - uses: actions/checkout@v7
      - run: rustup toolchain install
        working-directory: backend
      - uses: Swatinem/rust-cache@v2
        with:
          workspaces: backend
      - uses: taiki-e/install-action@v2
        with:
          tool: sqlx-cli
      - uses: actions/setup-node@v7
        with:
          node-version: 24
          cache: npm
          cache-dependency-path: web/package-lock.json

      - name: Compilar la API
        working-directory: backend
        run: |
          set -euo pipefail
          PGPASSWORD=postgres psql -v ON_ERROR_STOP=1 -h localhost -U postgres -f scripts/crear_base.sql
          sqlx migrate run
          cargo build --release --locked -p api --bin api
          mkdir imagen && cp target/release/api imagen/

      - name: Compilar la web
        working-directory: web
        env:
          VITE_FIREBASE_API_KEY: ${{ vars[format('{0}_FIREBASE_API_KEY', needs.entorno.outputs.prefijo)] }}
          VITE_FIREBASE_AUTH_DOMAIN: ${{ env.AUTH_DOMAIN }}
          VITE_FIREBASE_PROJECT_ID: ${{ env.PROYECTO }}
          VITE_FIREBASE_APP_ID: ${{ vars[format('{0}_FIREBASE_APP_ID', needs.entorno.outputs.prefijo)] }}
          VITE_TURNSTILE_SITE_KEY: ${{ vars[format('{0}_TURNSTILE_SITE_KEY', needs.entorno.outputs.prefijo)] }}
        run: npm ci && npm run build

      - uses: google-github-actions/auth@v3
        with:
          workload_identity_provider: ${{ vars[format('{0}_GCP_IDENTIDAD', needs.entorno.outputs.prefijo)] }}
          service_account: parce-publica@${{ env.PROYECTO }}.iam.gserviceaccount.com
      - uses: google-github-actions/setup-gcloud@v3

      - name: Subir la imagen
        run: |
          set -euo pipefail
          imagen="$REGION-docker.pkg.dev/$PROYECTO/parce/api:$GITHUB_SHA"
          gcloud auth configure-docker "$REGION-docker.pkg.dev" --quiet
          docker build -f backend/Dockerfile -t "$imagen" backend/imagen
          docker push "$imagen"
          echo "IMAGEN=$imagen" >> "$GITHUB_ENV"

      - name: Migrar la base
        working-directory: backend
        env:
          DATABASE_URL: ${{ secrets[format('{0}_BASE_DUENO', needs.entorno.outputs.prefijo)] }}
        run: sqlx migrate run

      - name: Publicar la API
        env:
          R2_BUCKET: ${{ vars[format('{0}_R2_BUCKET', needs.entorno.outputs.prefijo)] }}
        run: |
          set -euo pipefail
          gcloud run deploy parce-api --project "$PROYECTO" --region "$REGION" --image "$IMAGEN" \
            --service-account "parce-api@$PROYECTO.iam.gserviceaccount.com" \
            --allow-unauthenticated --min-instances 0 --max-instances 2 --cpu 1 --memory 256Mi \
            --set-env-vars "FIREBASE_PROJECT_ID=$PROYECTO,CABECERA_IP=X-Cliente-IP,R2_CUENTA=$CLOUDFLARE_ACCOUNT_ID,R2_BUCKET=$R2_BUCKET,ENV_ARCHIVO=/secretos/api/.env,FIREBASE_CUENTA_SERVICIO=/secretos/firebase/cuenta.json" \
            --set-secrets "/secretos/api/.env=parce-api-env:latest,/secretos/firebase/cuenta.json=parce-firebase:latest"
          # Si antes se volvió a una revisión anterior, el tráfico quedó fijo en ella.
          gcloud run services update-traffic parce-api --project "$PROYECTO" --region "$REGION" --to-latest
          url=$(gcloud run services describe parce-api --project "$PROYECTO" --region "$REGION" --format='value(status.url)')
          echo "API_URL=$url" >> "$GITHUB_ENV"

      - name: Publicar el Worker
        working-directory: web
        env:
          PROXY_SECRETO: ${{ secrets[format('{0}_PROXY_SECRETO', needs.entorno.outputs.prefijo)] }}
        run: |
          set -euo pipefail
          npx --yes wrangler@4 deploy --env "$ENTORNO" \
            --var "API_URL:$API_URL" --var "FIREBASE_AUTH_DOMAIN:$AUTH_DOMAIN"
          printf '%s' "$PROXY_SECRETO" | npx --yes wrangler@4 secret put PROXY_SECRETO --env "$ENTORNO"

      - name: Comprobar
        run: |
          set -euo pipefail
          curl --fail --silent --show-error --retry 6 --retry-delay 5 --retry-all-errors "$WEB_URL/v1/salud"
          curl --fail --silent --show-error -o /dev/null "$WEB_URL/"
          directa=$(curl --silent -o /dev/null -w '%{http_code}' "$API_URL/v1/salud")
          test "$directa" = 403 || { echo "La dirección directa respondió $directa"; exit 1; }
```

- [ ] **Step 3: Verificar la sintaxis**

Run: `npx --yes @action-validator/cli .github/workflows/publicar.yml` y lo mismo con `ci.yml`.
Expected: sin errores. Si la herramienta no corre en Windows, revisar el resultado del CI al subir la rama.

- [ ] **Step 4: Commit**

```bash
git add .github/workflows
git commit -m "ci: publicar pruebas al integrar y producción al etiquetar"
```

`publicar.yml` no corre hasta que la rama llegue a `develop`; antes debe estar hecha la Task 8 para pruebas.

---

### Task 7: Respaldos, restauración y guía de operación

**Files:**
- Create: `.github/workflows/respaldo.yml`, `backend/scripts/restaurar.ps1`, `docs/operacion/despliegue.md`

**Interfaces:**
- Consumes: `parce borrados aplicar` (Task 3).
- Produces: variable `RESPALDO_CLAVE_PUBLICA`; secretos `R2_RESPALDOS_ID` y `R2_RESPALDOS_SECRETO`.

- [ ] **Step 1: `respaldo.yml`**

```yaml
name: Respaldo

on:
  schedule:
    # 3:17 en Colombia. Las tareas programadas corren desde `main`.
    - cron: '17 8 * * *'
  workflow_dispatch:

permissions:
  contents: read

jobs:
  respaldo:
    runs-on: ubuntu-24.04
    env:
      AWS_ACCESS_KEY_ID: ${{ secrets.R2_RESPALDOS_ID }}
      AWS_SECRET_ACCESS_KEY: ${{ secrets.R2_RESPALDOS_SECRETO }}
      AWS_DEFAULT_REGION: auto
      AWS_REQUEST_CHECKSUM_CALCULATION: when_required
      EXTREMO: https://${{ vars.CLOUDFLARE_ACCOUNT_ID }}.r2.cloudflarestorage.com
    steps:
      - run: sudo apt-get update && sudo apt-get install -y age
      - name: Copiar, cifrar y subir
        env:
          BASE: ${{ secrets.PROD_BASE_DUENO }}
          CLAVE: ${{ vars.RESPALDO_CLAVE_PUBLICA }}
        run: |
          set -euo pipefail
          nombre="parce-$(date -u +%F).dump.age"
          docker run --rm -e PGSSLROOTCERT=system postgres:18 pg_dump --format=custom "$BASE" \
            | age --recipient "$CLAVE" > "$nombre"
          destino="s3://parce-flow-respaldos"
          aws s3 cp "$nombre" "$destino/diarios/$nombre" --endpoint-url "$EXTREMO"
          if [ "$(date -u +%d)" = 01 ]; then
            aws s3 cp "$nombre" "$destino/mensuales/$nombre" --endpoint-url "$EXTREMO"
          fi
```

La retención (30 días en `diarios/`, 365 en `mensuales/`) la hacen las reglas del bucket (Task 8).

- [ ] **Step 2: `backend/scripts/restaurar.ps1`**

```powershell
# Restaura un respaldo en una base vacía y vuelve a aplicar los borrados (RS-05).
# Necesita: aws (AWS CLI), age, cargo y el PostgreSQL local. Las claves de R2 van en
# AWS_ACCESS_KEY_ID y AWS_SECRET_ACCESS_KEY (lectura de respaldos y de fotos).
param(
    [Parameter(Mandatory)][string]$Nombre,        # p. ej. diarios/parce-2026-12-26.dump.age
    [Parameter(Mandatory)][string]$ClavePrivada,  # archivo de age
    [Parameter(Mandatory)][string]$BaseDestino,   # base vacía, con el rol dueño
    [Parameter(Mandatory)][string]$CuentaR2,
    [string]$PgBin = 'D:\PostgreSQL\bin'
)
$ErrorActionPreference = 'Stop'

function Assert-Exito($paso) {
    if ($LASTEXITCODE -ne 0) { throw "Falló: $paso" }
}

$extremo = "https://$CuentaR2.r2.cloudflarestorage.com"
$env:AWS_DEFAULT_REGION = 'auto'
$env:AWS_REQUEST_CHECKSUM_CALCULATION = 'when_required'
$backend = Split-Path $PSScriptRoot -Parent
$temporal = Join-Path $env:TEMP "parce-restauracion-$([guid]::NewGuid())"
New-Item -ItemType Directory $temporal | Out-Null
try {
    # Antes de tocar DATABASE_URL: sqlx revisa las consultas contra la base de desarrollo.
    Push-Location $backend
    try { cargo build --quiet -p api --bin parce; Assert-Exito 'compilar' } finally { Pop-Location }

    $cifrado = Join-Path $temporal 'respaldo.age'
    $copia = Join-Path $temporal 'respaldo.dump'
    aws s3 cp "s3://parce-flow-respaldos/$Nombre" $cifrado --endpoint-url $extremo
    Assert-Exito 'descargar'
    age --decrypt --identity $ClavePrivada --output $copia $cifrado
    Assert-Exito 'descifrar'
    & "$PgBin\pg_restore.exe" --no-owner --exit-on-error --dbname $BaseDestino $copia
    Assert-Exito 'restaurar'

    # Sin marcas, `ls` sale con 1 y no escribe nada.
    $marcas = aws s3 ls 's3://parce-flow-fotos/borrados/' --recursive --endpoint-url $extremo
    if ($LASTEXITCODE -ne 0 -and ($LASTEXITCODE -ne 1 -or $marcas)) { throw 'Falló: listar marcas' }
    $anterior = $env:DATABASE_URL
    $env:DATABASE_URL = $BaseDestino
    try {
        $marcas | & "$backend\target\debug\parce.exe" borrados aplicar
        Assert-Exito 'aplicar borrados'
    } finally { $env:DATABASE_URL = $anterior }
} finally {
    Remove-Item -Recurse -Force $temporal
}
```

El archivo se guarda en UTF-8 con BOM, para que PowerShell 5.1 lea las tildes.

- [ ] **Step 3: `docs/operacion/despliegue.md`**

```markdown
# Operación del entorno publicado

## Publicar

- Pruebas: integrar en `develop`.
- Producción: integrar en `main` y crear una etiqueta `v0.x.y`.

## Volver a la versión anterior

En Cloud Shell:

    gcloud run revisions list --service parce-api --region us-east4 --project PROYECTO
    gcloud run services update-traffic parce-api --region us-east4 --project PROYECTO --to-revisions REVISION=100

La siguiente publicación vuelve a mandar el tráfico a la última. Cada migración debe funcionar
también con la versión anterior.

## Superadministrador

Desde el PC, en `backend/`, con la dirección del rol dueño solo en esa consola:

    $env:DATABASE_URL = Read-Host "Dirección de parce_owner"
    cargo run -p api --bin parce -- admin agregar correo@ejemplo.com
    Remove-Item Env:DATABASE_URL

`cargo` revisa las consultas contra esa misma base, así que debe estar migrada.

## Cambiar un secreto

    gcloud secrets versions add parce-api-env --data-file=api.env --project PROYECTO
    gcloud secrets versions destroy VERSION_ANTERIOR --secret=parce-api-env --project PROYECTO

Destruir la anterior: las activas cuentan en la cuota gratuita. Después, volver a publicar.

## Restaurar un respaldo (ensayo mensual)

1. Crear una base vacía local:

       & D:\PostgreSQL\bin\psql.exe -p 5433 -U postgres -c "CREATE DATABASE parce_restauracion OWNER parce_owner"

2. Poner en `AWS_ACCESS_KEY_ID` y `AWS_SECRET_ACCESS_KEY` las claves de lectura de R2.
3. Ejecutar:

       .\backend\scripts\restaurar.ps1 -Nombre diarios/parce-AAAA-MM-DD.dump.age `
         -ClavePrivada RUTA\parce-respaldo.key -CuentaR2 ID_DE_CUENTA `
         -BaseDestino postgres://parce_owner:parce_owner_local@localhost:5433/parce_restauracion

4. Comprobar que están las barberías y que un cliente borrado sigue borrado.
5. Borrar la base `parce_restauracion`: tiene datos personales reales.

Si se pierde la clave privada, los respaldos no sirven.

## Vigilancia

- Google Cloud avisa por correo si `/v1/salud` no responde, si hay errores 5xx o si el gasto
  pasa de 1 USD.
- GitHub avisa si falla la publicación o el respaldo.
- Cada semana: consumo de Neon. Al 70 % de la cuota se decide si pasar al plan de pago.
```

- [ ] **Step 4: Verificar el guion**

Run (PowerShell): `$e = $null; [System.Management.Automation.Language.Parser]::ParseFile("$PWD\backend\scripts\restaurar.ps1", [ref]$null, [ref]$e) | Out-Null; $e`
Expected: sin salida.

- [ ] **Step 5: Commit**

```bash
git add .github/workflows/respaldo.yml backend/scripts/restaurar.ps1 docs/operacion
git commit -m "feat(operación): respaldo diario cifrado, restauración y guía"
```

---

### Task 8: Cuentas (guiada, con el usuario)

Se hace paso a paso: se da un paso, el usuario lo hace y confirma, y se sigue. Los secretos se escriben en la consola de cada servicio, nunca en el chat. Primero todo lo de pruebas; producción, antes de la primera etiqueta. Si una pantalla no coincide con lo escrito aquí, se consulta la documentación actual antes de seguir.

- [ ] **Step 1: Firebase.** El proyecto de desarrollo (`parce-flow`) sirve a pruebas. Crear el de producción (`parce-flow-prod` o el identificador disponible). En producción: Authentication con correo y Google; Firestore en modo producción con las reglas de `firebase/firestore.rules`; registrar una app web y anotar `apiKey`, `authDomain` y `appId`.
- [ ] **Step 2: Facturación.** Vincular la cuenta de facturación a los dos proyectos (Cloud Run lo pide). Crear en Facturación un presupuesto de 1 USD con aviso por correo.
- [ ] **Step 3: Google Cloud**, una vez por proyecto, en Cloud Shell:

```bash
P=ID_DEL_PROYECTO
REPO=Medina07P/parce-flow-app
gcloud config set project $P
gcloud services enable run.googleapis.com artifactregistry.googleapis.com secretmanager.googleapis.com \
  iam.googleapis.com iamcredentials.googleapis.com sts.googleapis.com firestore.googleapis.com \
  monitoring.googleapis.com

gcloud artifacts repositories create parce --repository-format=docker --location=us-east4
cat > limpieza.json <<'EOF'
[{"name":"conservar-3","action":{"type":"Keep"},"mostRecentVersions":{"keepCount":3}},
 {"name":"borrar-resto","action":{"type":"Delete"},"condition":{"tagState":"any"}}]
EOF
gcloud artifacts repositories set-cleanup-policies parce --location=us-east4 \
  --policy=limpieza.json --no-dry-run

for c in parce-api parce-publica parce-senal; do gcloud iam service-accounts create $c; done
for rol in roles/run.admin roles/artifactregistry.writer; do
  gcloud projects add-iam-policy-binding $P --condition=None \
    --member=serviceAccount:parce-publica@$P.iam.gserviceaccount.com --role=$rol
done
gcloud iam service-accounts add-iam-policy-binding parce-api@$P.iam.gserviceaccount.com \
  --member=serviceAccount:parce-publica@$P.iam.gserviceaccount.com --role=roles/iam.serviceAccountUser
gcloud projects add-iam-policy-binding $P --condition=None \
  --member=serviceAccount:parce-senal@$P.iam.gserviceaccount.com --role=roles/datastore.user

# GitHub entra sin claves guardadas, solo desde este repositorio.
gcloud iam workload-identity-pools create github --location=global
gcloud iam workload-identity-pools providers create-oidc github --location=global \
  --workload-identity-pool=github --issuer-uri=https://token.actions.githubusercontent.com \
  --attribute-mapping=google.subject=assertion.sub,attribute.repository=assertion.repository \
  --attribute-condition="assertion.repository=='$REPO'"
NUM=$(gcloud projects describe $P --format='value(projectNumber)')
gcloud iam service-accounts add-iam-policy-binding parce-publica@$P.iam.gserviceaccount.com \
  --role=roles/iam.workloadIdentityUser \
  --member="principalSet://iam.googleapis.com/projects/$NUM/locations/global/workloadIdentityPools/github/attribute.repository/$REPO"
# Este valor va en GitHub como {P}_GCP_IDENTIDAD:
echo "projects/$NUM/locations/global/workloadIdentityPools/github/providers/github"

# Los registros automáticos de Cloud Run guardan IP y direcciones con búsquedas: fuera.
gcloud logging sinks update _Default \
  --add-exclusion=name=peticiones-run,filter='logName:"run.googleapis.com%2Frequests"'
```

- [ ] **Step 4: Neon.** Confirmar región `us-east-1` y PostgreSQL 18 del proyecto `parce-flow` (si no coinciden, crearlo de nuevo, que está vacío). Crear `parce-flow-pruebas` igual. En el editor SQL de cada uno, con tres contraseñas distintas generadas en Cloud Shell con `openssl rand -hex 24`:

```sql
CREATE ROLE parce_owner LOGIN CREATEDB PASSWORD 'CONTRASEÑA_1';
CREATE ROLE parce_app LOGIN PASSWORD 'CONTRASEÑA_2';
CREATE ROLE parce_publico LOGIN PASSWORD 'CONTRASEÑA_3';
GRANT parce_owner TO CURRENT_USER WITH SET TRUE;
CREATE DATABASE parce OWNER parce_owner;
SELECT rolname, rolsuper, rolbypassrls FROM pg_roles WHERE rolname LIKE 'parce%';
```

La última consulta debe dar `f` en las dos columnas para los tres. La dirección es la conexión directa (sin `-pooler`): `postgres://ROL:CONTRASEÑA@ep-….us-east-1.aws.neon.tech/parce?sslmode=verify-full`.

- [ ] **Step 5: Cloudflare.** Comprobar que `parceflow.com` es una zona activa de la cuenta y que no hay registros en la raíz. Activar R2 (pide medio de pago). Crear los tres buckets, privados. En `parce-flow-respaldos`, dos reglas de ciclo de vida: borrar `diarios/` a los 30 días y `mensuales/` a los 365. Crear cuatro tokens de R2: lectura y escritura de cada bucket (tres) y uno de solo lectura para respaldos y fotos (restauración). Elegir el subdominio de `workers.dev`. Crear un widget de Turnstile por entorno con su dominio. Crear un token de API con la plantilla «Edit Cloudflare Workers» y anotar el identificador de la cuenta.
- [ ] **Step 6: Dominios autorizados de Firebase.** En desarrollo, agregar `parce-flow-pruebas.SUBDOMINIO.workers.dev`; en producción, `parceflow.com`.
- [ ] **Step 7: Secretos de la API**, en Cloud Shell, una vez por proyecto. `PROXY_SECRETO` y `ENLACE_SECRETO` salen de `openssl rand -hex 32`, distintos en cada entorno.

```bash
umask 077
nano api.env
```

```
APP_DATABASE_URL=postgres://parce_app:…/parce?sslmode=verify-full
PUBLICO_DATABASE_URL=postgres://parce_publico:…/parce?sslmode=verify-full
TURNSTILE_SECRET=…
ENLACE_SECRETO=…
PROXY_SECRETO=…
R2_ACCESS_KEY_ID=…
R2_SECRET_ACCESS_KEY=…
```

```bash
gcloud iam service-accounts keys create cuenta.json --iam-account=parce-senal@$P.iam.gserviceaccount.com
gcloud secrets create parce-api-env --data-file=api.env
gcloud secrets create parce-firebase --data-file=cuenta.json
for s in parce-api-env parce-firebase; do
  gcloud secrets add-iam-policy-binding $s --role=roles/secretmanager.secretAccessor \
    --member=serviceAccount:parce-api@$P.iam.gserviceaccount.com
done
shred -u api.env cuenta.json
```

- [ ] **Step 8: Clave de los respaldos**, en el PC:

```powershell
winget install FiloSottile.age Amazon.AWSCLI
age-keygen -o "$HOME\parce-respaldo.key"
```

Guardar una copia de `parce-respaldo.key` fuera del PC (gestor de contraseñas o memoria USB). La línea `public key: age1…` es `RESPALDO_CLAVE_PUBLICA`.

- [ ] **Step 9: GitHub.** En Settings → Secrets and variables → Actions, crear las variables y secretos listados en las Tasks 6 y 7. `{P}_WEB_URL` es `https://parce-flow-pruebas.SUBDOMINIO.workers.dev` y `https://parceflow.com`.

---

### Task 9: Primera publicación y verificación

- [ ] **Step 1:** Subir `feature/spec-despliegue` y dar al usuario el título y la descripción del PR hacia `develop`. Al fusionarlo, revisar que `Publicar` termine en verde.
- [ ] **Step 2: En pruebas publicadas**, con la consola del navegador abierta (ningún aviso de CSP): iniciar sesión con Google y con correo; superadministrador (ver la guía); dos barberías y comprobar que una no ve la otra; reservar desde un celular con Turnstile; ver la cita llegar sola a la agenda (señal); subir una foto de barbero, publicar otra revisión y comprobar que sigue; anonimizar un cliente y ver la marca en el bucket.
- [ ] **Step 3:** En los registros de Cloud Run, confirmar una línea JSON por petición y ninguna entrada de `requests` con IP.
- [ ] **Step 4: Producción.** Task 8 para producción, PR de `develop` a `main` (lo hace el usuario) y, con su visto bueno, la etiqueta `v0.1.0`.
- [ ] **Step 5:** Repetir en `parceflow.com` la comprobación del spec: iniciar sesión, reservar desde un celular y ver la cita en la agenda.
- [ ] **Step 6: Vigilancia**, en el proyecto de producción: comprobación de disponibilidad HTTPS a `parceflow.com/v1/salud` cada 15 minutos con aviso por correo, y una política de alerta sobre `run.googleapis.com/request_count` con clase de respuesta `5xx`. Revisar en la consola si las alertas tienen costo antes de crearlas.
- [ ] **Step 7: Respaldo.** Ejecutar `Respaldo` a mano (Actions → Run workflow) y hacer el ensayo de restauración de la guía, con un cliente borrado después del respaldo que siga borrado.
- [ ] **Step 8:** Quitar de `docs/superpowers/pendientes.md` la fila de la historia de despliegue, actualizar el estado del README y hacer commit.
