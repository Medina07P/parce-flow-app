# Historia 1: Base del proyecto y CI. Plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Dejar un backend en Rust y una web en React que compilan, se prueban y se verifican solos en cada push.

**Architecture:** Workspace de Cargo con cuatro crates hexagonales (`domain`, `application`, `infrastructure`, `api`) y una prueba que impide dependencias hacia afuera. La web es una aplicación Vite aparte. GitHub Actions comprueba ambas.

**Tech Stack:** Rust 1.101.0, Axum 0.8, Tokio; React 19, Vite 8, TypeScript 6.0, Tailwind CSS 4, Vitest 5; GitHub Actions.

## Global Constraints

- Desarrollo en Windows sin Docker ni WSL (ADR 008).
- El crate `domain` no tiene dependencias externas ni internas (spec 02).
- Cobertura de líneas del dominio de 90 % o más (RNF-08).
- TypeScript `~6.0.3`: `typescript-eslint` 8.77 no admite TypeScript 7.
- Node 24.
- Términos del negocio en español y sin tildes en el código (spec 04).
- Commits convencionales (`feat:`, `test:`, `ci:`, `docs:`) con la línea de coautoría que corresponda.
- Rama `feature/base-proyecto` desde `develop`. El pull request lo crea el usuario.

**Fuera de este plan:** base de datos (entra con la historia 2), despliegue (falta una historia en el backlog del spec 01) y diseño de pantallas (desde la historia 2, con `frontend-design` e `impeccable`).

## Antes de empezar

- [ ] `feature/plan-maestro` está integrada en `develop`.
- [ ] Instalar Rust: `winget install Rustlang.Rustup`, abrir una terminal nueva y comprobar `rustup --version`. Las herramientas de C++ de Visual Studio ya están instaladas.

```bash
git switch develop && git pull && git switch -c feature/base-proyecto
```

---

### Task 1: Workspace y primer objeto de valor (`Slug`)

**Files:**
- Create: `.gitignore`, `.gitattributes`
- Create: `backend/Cargo.toml`, `backend/rust-toolchain.toml`
- Create: `backend/crates/domain/Cargo.toml`, `backend/crates/domain/src/lib.rs`, `backend/crates/domain/src/slug.rs`

**Interfaces:**
- Produces: `domain::Slug::new(&str) -> Result<Slug, SlugInvalido>`, `Slug::as_str(&self) -> &str`, `enum SlugInvalido { Longitud, Caracteres, Reservado }`.

- [ ] **Step 1: Archivos base**

`.gitignore`:

```gitignore
target/
node_modules/
dist/
coverage/
.env
.env.*
!.env.example
```

`.gitattributes`:

```gitattributes
* text=auto eol=lf
```

`backend/Cargo.toml`:

```toml
[workspace]
resolver = "3"
members = ["crates/*"]

[workspace.package]
version = "0.1.0"
edition = "2024"
publish = false
```

`backend/rust-toolchain.toml`:

```toml
[toolchain]
channel = "1.101.0"
components = ["rustfmt", "clippy", "llvm-tools-preview"]
```

`backend/crates/domain/Cargo.toml`:

```toml
[package]
name = "domain"
version.workspace = true
edition.workspace = true
publish.workspace = true

[dependencies]
```

`backend/crates/domain/src/lib.rs`:

```rust
//! Entidades y reglas de negocio. Sin dependencias externas.

mod slug;

pub use slug::{Slug, SlugInvalido};
```

- [ ] **Step 2: Escribir las pruebas que fallan**

`backend/crates/domain/src/slug.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acepta_minusculas_numeros_y_guiones() {
        assert_eq!(Slug::new("barberia-el-corte-2").unwrap().as_str(), "barberia-el-corte-2");
    }

    #[test]
    fn exige_entre_3_y_40_caracteres() {
        assert_eq!(Slug::new("ab"), Err(SlugInvalido::Longitud));
        assert_eq!(Slug::new(&"a".repeat(41)), Err(SlugInvalido::Longitud));
        assert!(Slug::new("abc").is_ok());
        assert!(Slug::new(&"a".repeat(40)).is_ok());
    }

    #[test]
    fn rechaza_caracteres_no_permitidos_y_guiones_sueltos() {
        for valor in ["Barberia", "el corte", "peluquería", "-abc", "abc-", "a--b"] {
            assert_eq!(Slug::new(valor), Err(SlugInvalido::Caracteres), "{valor}");
        }
    }

    #[test]
    fn rechaza_palabras_reservadas() {
        for valor in ["admin", "api", "barberias", "entrar", "legal", "panel", "static", "www"] {
            assert_eq!(Slug::new(valor), Err(SlugInvalido::Reservado), "{valor}");
        }
    }
}
```

- [ ] **Step 3: Comprobar que fallan**

Run: `cd backend && cargo test -p domain`
Expected: error de compilación, `cannot find type Slug`.

- [ ] **Step 4: Implementar**

Agregar al inicio de `slug.rs`:

```rust
use std::fmt;

const RESERVADOS: [&str; 8] = [
    "admin", "api", "barberias", "entrar", "legal", "panel", "static", "www",
];

/// Identificador de una barbería en su enlace público.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Slug(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlugInvalido {
    Longitud,
    Caracteres,
    Reservado,
}

impl Slug {
    pub fn new(valor: &str) -> Result<Self, SlugInvalido> {
        if !(3..=40).contains(&valor.len()) {
            return Err(SlugInvalido::Longitud);
        }
        let partes_validas = valor.split('-').all(|parte| {
            !parte.is_empty()
                && parte
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        });
        if !partes_validas {
            return Err(SlugInvalido::Caracteres);
        }
        if RESERVADOS.contains(&valor) {
            return Err(SlugInvalido::Reservado);
        }
        Ok(Self(valor.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Slug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Display for SlugInvalido {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Longitud => "el enlace debe tener entre 3 y 40 caracteres",
            Self::Caracteres => "el enlace solo admite minúsculas, números y guiones",
            Self::Reservado => "ese enlace está reservado",
        })
    }
}

impl std::error::Error for SlugInvalido {}
```

- [ ] **Step 5: Verificar y confirmar**

Run: `cargo fmt && cargo test -p domain && cargo clippy --all-targets -- -D warnings`
Expected: `4 passed`, sin advertencias.

```bash
git add .gitignore .gitattributes backend
git commit -m "feat: crear workspace y objeto de valor Slug"
```

---

### Task 2: Capas y prueba de arquitectura

**Files:**
- Create: `backend/crates/{application,infrastructure,api}/Cargo.toml`
- Create: `backend/crates/{application,infrastructure,api}/src/lib.rs`
- Test: `backend/crates/api/tests/arquitectura.rs`

**Interfaces:**
- Consumes: crate `domain`.
- Produces: crates `application`, `infrastructure` y `api`, con las dependencias permitidas.

- [ ] **Step 1: Crear los crates**

`backend/crates/application/Cargo.toml`:

```toml
[package]
name = "application"
version.workspace = true
edition.workspace = true
publish.workspace = true

[dependencies]
domain = { path = "../domain" }
```

`backend/crates/application/src/lib.rs`:

```rust
//! Casos de uso y puertos.
```

`backend/crates/infrastructure/Cargo.toml`:

```toml
[package]
name = "infrastructure"
version.workspace = true
edition.workspace = true
publish.workspace = true

[dependencies]
application = { path = "../application" }
domain = { path = "../domain" }
```

`backend/crates/infrastructure/src/lib.rs`:

```rust
//! Adaptadores de salida: implementan los puertos de `application`.
```

`backend/crates/api/Cargo.toml`:

```toml
[package]
name = "api"
version.workspace = true
edition.workspace = true
publish.workspace = true

[dependencies]
application = { path = "../application" }
domain = { path = "../domain" }
infrastructure = { path = "../infrastructure" }

[dev-dependencies]
serde_json = "1"
```

`backend/crates/api/src/lib.rs`:

```rust
//! Adaptador de entrada HTTP.
```

- [ ] **Step 2: Escribir la prueba de arquitectura**

`backend/crates/api/tests/arquitectura.rs`:

```rust
use std::process::Command;

use serde_json::Value;

const PERMITIDAS: [(&str, &[&str]); 4] = [
    ("domain", &[]),
    ("application", &["domain"]),
    ("infrastructure", &["application", "domain"]),
    ("api", &["application", "domain", "infrastructure"]),
];

#[test]
fn las_dependencias_apuntan_hacia_adentro() {
    let salida = Command::new(env!("CARGO"))
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("no se pudo ejecutar cargo metadata");
    assert!(salida.status.success());
    let meta: Value = serde_json::from_slice(&salida.stdout).unwrap();
    let paquetes = meta["packages"].as_array().unwrap();

    for (nombre, permitidas) in PERMITIDAS {
        let paquete = paquetes
            .iter()
            .find(|p| p["name"] == nombre)
            .unwrap_or_else(|| panic!("falta el crate {nombre}"));
        for dependencia in paquete["dependencies"].as_array().unwrap() {
            // `kind` nulo = dependencia normal; las de pruebas no cuentan.
            if !dependencia["kind"].is_null() {
                continue;
            }
            let usada = dependencia["name"].as_str().unwrap();
            assert!(nombre != "domain", "domain no admite dependencias: {usada}");
            if dependencia["path"].is_string() {
                assert!(permitidas.contains(&usada), "{nombre} no puede depender de {usada}");
            }
        }
    }
}
```

- [ ] **Step 3: Ver que la prueba detecta una violación**

Agregar `serde = "1"` bajo `[dependencies]` en `crates/domain/Cargo.toml`.
Run: `cargo test -p api --test arquitectura`
Expected: FAIL con `domain no admite dependencias: serde`.

- [ ] **Step 4: Quitar la línea y comprobar**

Run: `cargo test -p api --test arquitectura`
Expected: `1 passed`.

- [ ] **Step 5: Confirmar**

```bash
cargo fmt && cargo clippy --all-targets -- -D warnings
git add .
git commit -m "test: impedir dependencias hacia afuera entre capas"
```

(El commit se ejecuta desde `backend/`.)

---

### Task 3: API con ruta de salud

**Files:**
- Modify: `backend/crates/api/Cargo.toml`, `backend/crates/api/src/lib.rs`
- Create: `backend/crates/api/src/main.rs`
- Test: `backend/crates/api/tests/salud.rs`

**Interfaces:**
- Produces: `api::app() -> axum::Router`; `GET /v1/salud` responde 200 `{"estado":"ok"}` sin tocar la base de datos. El binario escucha en `PORT` (8080 por defecto).

- [ ] **Step 1: Dependencias**

En `crates/api/Cargo.toml`, agregar:

```toml
# en [dependencies]
axum = "0.8"
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["macros", "net", "rt-multi-thread"] }

# en [dev-dependencies]
http-body-util = "0.1"
tower = { version = "0.5", features = ["util"] }
```

- [ ] **Step 2: Escribir la prueba que falla**

`backend/crates/api/tests/salud.rs`:

```rust
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use tower::ServiceExt;

#[tokio::test]
async fn salud_responde_ok() {
    let peticion = Request::get("/v1/salud").body(Body::empty()).unwrap();

    let respuesta = api::app().oneshot(peticion).await.unwrap();

    assert_eq!(respuesta.status(), StatusCode::OK);
    let cuerpo = respuesta.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&cuerpo[..], br#"{"estado":"ok"}"#);
}
```

- [ ] **Step 3: Comprobar que falla**

Run: `cargo test -p api --test salud`
Expected: error `cannot find function app in crate api`.

- [ ] **Step 4: Implementar**

`backend/crates/api/src/lib.rs`:

```rust
//! Adaptador de entrada HTTP.

use axum::{Json, Router, routing::get};
use serde::Serialize;

#[derive(Serialize)]
struct Salud {
    estado: &'static str,
}

pub fn app() -> Router {
    Router::new().route("/v1/salud", get(salud))
}

/// No consulta la base de datos, para que un monitor no la despierte.
async fn salud() -> Json<Salud> {
    Json(Salud { estado: "ok" })
}
```

`backend/crates/api/src/main.rs`:

```rust
use std::net::{Ipv4Addr, SocketAddr};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let puerto: u16 = match std::env::var("PORT") {
        Ok(valor) => valor.parse()?,
        Err(_) => 8080,
    };
    let direccion = SocketAddr::from((Ipv4Addr::UNSPECIFIED, puerto));
    let escucha = tokio::net::TcpListener::bind(direccion).await?;
    axum::serve(escucha, api::app()).await?;
    Ok(())
}
```

- [ ] **Step 5: Verificar**

Run: `cargo fmt && cargo test && cargo clippy --all-targets -- -D warnings`
Expected: `6 passed` en total.
Run: `cargo run -p api` y en otra terminal `curl http://localhost:8080/v1/salud`
Expected: `{"estado":"ok"}`. Detener con Ctrl+C.

- [ ] **Step 6: Confirmar**

```bash
git add .
git commit -m "feat: agregar API con ruta de salud"
```

---

### Task 4: Web con React, Vite y Tailwind

**Files:**
- Create: `web/package.json`, `web/tsconfig.json`, `web/vite.config.ts`, `web/eslint.config.js`, `web/index.html`
- Create: `web/src/main.tsx`, `web/src/App.tsx`, `web/src/index.css`
- Test: `web/src/App.test.tsx`

**Interfaces:**
- Produces: scripts `dev`, `build`, `lint`, `typecheck` y `test` en `web/`.

- [ ] **Step 1: Proyecto y dependencias**

`web/package.json`:

```json
{
  "name": "web",
  "private": true,
  "version": "0.1.0",
  "type": "module",
  "engines": { "node": ">=24" },
  "scripts": {
    "dev": "vite",
    "build": "tsc -p tsconfig.json && vite build",
    "lint": "eslint .",
    "typecheck": "tsc -p tsconfig.json",
    "test": "vitest run"
  }
}
```

```bash
cd web
npm install react@19 react-dom@19
npm install -D vite@8 @vitejs/plugin-react@6 typescript@~6.0.3 vitest@5 jsdom@31 @testing-library/react@16 @testing-library/dom @types/react@19 @types/react-dom@19 eslint@10 @eslint/js@10 typescript-eslint@8 globals@17 tailwindcss@4 @tailwindcss/vite@4
```

Expected: termina sin errores `ERESOLVE`.

- [ ] **Step 2: Configuración**

`web/tsconfig.json`:

```json
{
  "compilerOptions": {
    "target": "ES2023",
    "lib": ["ES2023", "DOM", "DOM.Iterable"],
    "module": "ESNext",
    "moduleResolution": "bundler",
    "jsx": "react-jsx",
    "strict": true,
    "noEmit": true,
    "skipLibCheck": true,
    "noUnusedLocals": true,
    "noUnusedParameters": true,
    "types": ["vite/client"]
  },
  "include": ["src", "vite.config.ts"]
}
```

`web/vite.config.ts`:

```ts
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  plugins: [react(), tailwindcss()],
  test: { environment: 'jsdom' },
});
```

`web/eslint.config.js`:

```js
import js from '@eslint/js';
import { defineConfig, globalIgnores } from 'eslint/config';
import globals from 'globals';
import tseslint from 'typescript-eslint';

export default defineConfig([
  globalIgnores(['dist']),
  js.configs.recommended,
  tseslint.configs.recommended,
  { files: ['**/*.{ts,tsx}'], languageOptions: { globals: globals.browser } },
]);
```

`web/index.html`:

```html
<!doctype html>
<html lang="es">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover" />
    <title>parce-flow</title>
  </head>
  <body>
    <div id="raiz"></div>
    <script type="module" src="/src/main.tsx"></script>
  </body>
</html>
```

`web/src/index.css`:

```css
@import 'tailwindcss';
```

- [ ] **Step 3: Escribir la prueba que falla**

`web/src/App.test.tsx`:

```tsx
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, test } from 'vitest';
import { App } from './App';

afterEach(cleanup);

test('muestra el nombre del producto', () => {
  render(<App />);

  expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('parce-flow');
});
```

- [ ] **Step 4: Comprobar que falla**

Run: `npm test`
Expected: FAIL, no se puede resolver `./App`.

- [ ] **Step 5: Implementar**

`web/src/App.tsx`:

```tsx
export function App() {
  return (
    <main className="mx-auto max-w-md p-6">
      <h1 className="text-2xl font-semibold">parce-flow</h1>
      <p>Reservas para barberías.</p>
    </main>
  );
}
```

`web/src/main.tsx`:

```tsx
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './App';
import './index.css';

createRoot(document.getElementById('raiz')!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
```

- [ ] **Step 6: Verificar y confirmar**

Run: `npm test && npm run lint && npm run build`
Expected: `1 passed`, lint sin errores y carpeta `dist/` creada.

```bash
git add . 
git commit -m "feat: agregar web base con React, Vite y Tailwind"
```

---

### Task 5: Integración continua

**Files:**
- Create: `.github/workflows/ci.yml`, `backend/deny.toml`
- Modify: `README.md`

**Interfaces:**
- Consumes: el workspace de `backend/` y los scripts de `web/`.

- [ ] **Step 1: Política de dependencias**

`backend/deny.toml`:

```toml
[graph]
all-features = true

[advisories]
version = 2

[licenses]
allow = ["Apache-2.0", "Apache-2.0 WITH LLVM-exception", "BSD-3-Clause", "ISC", "MIT", "Unicode-3.0", "Zlib"]
private = { ignore = true }

[bans]
multiple-versions = "warn"

[sources]
unknown-registry = "deny"
unknown-git = "deny"
```

- [ ] **Step 2: Flujo de CI**

`.github/workflows/ci.yml`:

```yaml
name: CI

on: push

permissions:
  contents: read

concurrency:
  group: ci-${{ github.ref }}
  cancel-in-progress: true

jobs:
  backend:
    runs-on: ubuntu-latest
    defaults:
      run:
        working-directory: backend
    steps:
      - uses: actions/checkout@v7
      - run: rustup toolchain install
      - uses: Swatinem/rust-cache@v2
        with:
          workspaces: backend
      - uses: taiki-e/install-action@v2
        with:
          tool: cargo-llvm-cov,cargo-deny
      - run: cargo fmt --all -- --check
      - run: cargo clippy --all-targets --locked -- -D warnings
      - run: cargo test --locked
      - run: cargo llvm-cov -p domain --fail-under-lines 90
      - run: cargo deny check

  web:
    runs-on: ubuntu-latest
    defaults:
      run:
        working-directory: web
    steps:
      - uses: actions/checkout@v7
      - uses: actions/setup-node@v7
        with:
          node-version: 24
          cache: npm
          cache-dependency-path: web/package-lock.json
      - run: npm ci
      - run: npm run lint
      - run: npm test
      - run: npm run build
      - run: npm audit --audit-level=high

  secretos:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
        with:
          fetch-depth: 0
      - uses: gitleaks/gitleaks-action@v3
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
```

- [ ] **Step 3: Documentar cómo ejecutar**

Agregar al final de `README.md`:

````markdown
## Cómo ejecutar

Requisitos: Rust (rustup) y Node 24.

```bash
cd backend && cargo test && cargo run -p api   # API en http://localhost:8080/v1/salud
cd web && npm ci && npm run dev                # web en http://localhost:5173
```
````

En `README.md`, cambiar además la línea de estado a:

```markdown
> **Estado:** en construcción. Ver el [plan maestro](docs/superpowers/specs/2026-12-25-plan-maestro-design.md).
```

- [ ] **Step 4: Subir y comprobar en GitHub**

```bash
git add .github backend/deny.toml README.md
git commit -m "ci: verificar backend, web y secretos en cada push"
git push -u origin feature/base-proyecto
```

Expected: en la pestaña Actions del repositorio, los trabajos `backend`, `web` y `secretos` terminan en verde. Si alguno falla, corregirlo antes de abrir el pull request.

- [ ] **Step 5: Entregar**

Dar al usuario el enlace para abrir el pull request hacia `develop`: `https://github.com/Medina07P/parce-flow-app/pull/new/feature/base-proyecto`.
