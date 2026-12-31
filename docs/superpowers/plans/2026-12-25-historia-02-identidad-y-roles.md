# Historia 2: Identidad y roles. Plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** El equipo de una barbería inicia sesión con Firebase y ve su panel; cada rol ve solo lo suyo.

**Architecture:** Se sigue la arquitectura hexagonal de la historia 1: el dominio calcula el estado de la barbería, la aplicación define puertos y casos de uso, y la infraestructura los implementa con PostgreSQL (RLS) y Firebase. La web habla con la API por `/v1` y aísla Firebase detrás de una interfaz `Auth`.

**Tech Stack:** Rust 1.101.0, Axum 0.8, SQLx 0.9, jsonwebtoken 12 (aws_lc_rs), reqwest 0.13, jiff 1; PostgreSQL 18; React 19, React Router 8, Firebase 13, lucide-react 1, Tailwind CSS 4, Vitest 5.

**Spec:** [07a Identidad y barberías](../specs/2026-12-25-07a-identidad-barberias-design.md), historia 2.

## Global Constraints

- Desarrollo en Windows sin Docker ni WSL. PostgreSQL nativo, misma versión mayor que Neon (18).
- El crate `domain` no tiene dependencias externas (lo comprueba `tests/arquitectura.rs`).
- Cobertura de líneas del dominio de 90 % o más.
- No usar `chrono` ni `chrono-tz`: RustSec los marca sin mantenimiento (RUSTSEC-2026-0543 y 0555) y `cargo deny` falla.
- Consultas SQL verificadas al compilar (`sqlx::query!`). Para compilar `infrastructure` hace falta la base migrada y `DATABASE_URL`.
- La API se conecta con `parce_app`, sin privilegios de dueño, para que RLS se aplique.
- Sin datos personales en los registros (RS-03).
- Interfaz: diseño para 360 px, botones de 44 px como mínimo, español de tú, iconos SVG o badges y nunca emojis ni stickers.
- Términos del negocio en español y sin tildes en el código.
- Commits convencionales con la línea de coautoría. El pull request lo crea el usuario.

**Fuera de este plan:** alta de barberías, dueños, pagos, suspensión y pantallas de `/admin` (historia 3); acceso de barberos (07b); correos, cabeceras de seguridad, límites de peticiones y despliegue; OpenAPI y cliente generado (entra en la historia 3, cuando haya rutas de escritura); componentes Radix (la historia 2 solo necesita elementos nativos).

**Verificación de este código:** se compiló y probó en una copia del repositorio (21 pruebas de backend sin base de datos y 10 de web, `clippy` aparte). **No** se han compilado ni probado `postgres.rs`, la migración, `tests/postgres.rs` ni `tests/aislamiento.rs`, porque no había PostgreSQL: en las tareas 3, 4 y 6 hay que corregir lo que fallen.

## Antes de empezar (lo hace el usuario)

- [ ] `feature/spec-07a` está integrada en `develop`.
- [ ] Instalar PostgreSQL 18 y anotar la contraseña de `postgres` que se elija: `winget install --id PostgreSQL.PostgreSQL.18 --interactive`
- [ ] En la [consola de Firebase](https://console.firebase.google.com), crear un proyecto de desarrollo, activar **Authentication** con **Google** y **Correo/contraseña**, registrar una app web y copiar su configuración.
- [ ] Instalar la herramienta de migraciones: `cargo install sqlx-cli@0.9 --locked --no-default-features --features rustls,postgres`

```bash
git switch develop && git pull && git switch -c feature/identidad-roles
```

## Estructura de archivos

| Archivo | Responsabilidad |
|---|---|
| `domain/src/{fecha,estado,rol}.rs` | Fecha sin dependencias, estado de la barbería y roles |
| `application/src/{puertos,identidad}.rs` | Puertos y casos de uso `yo` y `panel` |
| `infrastructure/src/{postgres,firebase,reloj}.rs` | Adaptadores de los puertos |
| `api/src/{lib,identidad,errores}.rs`, `api/src/bin/parce.rs` | Rutas, errores y comando de operación |
| `backend/migrations/0001_identidad.sql` | Tablas, RLS y permisos |
| `web/src/{api,sesion,tema,componentes}/` | Cliente, sesión, tema y estados comunes |
| `web/src/features/{acceso,panel}/` | Pantallas |

---

### Task 1: Estado de la barbería y roles

**Files:**
- Create: `backend/crates/domain/src/{fecha,estado,rol}.rs`
- Modify: `backend/crates/domain/src/lib.rs`

**Interfaces:**
- Consumes: `domain::Slug` de la historia 1.
- Produces: `Fecha::desde_dias(i32)`, `Fecha::dias()`, `EstadoBarberia::calcular(hoy, paga_hasta, suspendida)`, `.permite_entrar()`, `.codigo()`, `Rol::{Dueno, Barbero}`, `Rol::desde_codigo`.

- [ ] **Step 1: Escribir las pruebas que fallan**

`backend/crates/domain/src/estado.rs` (solo las pruebas):

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn estado(atraso: i32, suspendida: bool) -> EstadoBarberia {
        let paga_hasta = Fecha::desde_dias(20_000);
        EstadoBarberia::calcular(Fecha::desde_dias(20_000 + atraso), paga_hasta, suspendida)
    }

    #[test]
    fn cambia_en_las_fechas_limite() {
        assert_eq!(estado(-3, false), EstadoBarberia::AlDia);
        assert_eq!(estado(0, false), EstadoBarberia::AlDia);
        assert_eq!(estado(1, false), EstadoBarberia::EnGracia);
        assert_eq!(estado(5, false), EstadoBarberia::EnGracia);
        assert_eq!(estado(6, false), EstadoBarberia::Vencida);
    }

    #[test]
    fn la_suspension_prevalece() {
        assert_eq!(estado(-3, true), EstadoBarberia::Suspendida);
        assert_eq!(estado(30, true), EstadoBarberia::Suspendida);
    }

    #[test]
    fn cada_estado_define_reservas_entrada_y_codigo() {
        use EstadoBarberia::*;
        for (estado, reservas, entra, codigo) in [
            (AlDia, true, true, "al_dia"),
            (EnGracia, true, true, "en_gracia"),
            (Vencida, false, true, "vencida"),
            (Suspendida, false, false, "suspendida"),
        ] {
            assert_eq!(estado.recibe_reservas(), reservas, "{codigo}");
            assert_eq!(estado.permite_entrar(), entra, "{codigo}");
            assert_eq!(estado.codigo(), codigo);
        }
    }
}
```

`backend/crates/domain/src/rol.rs` (solo las pruebas):

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_codigo_va_y_vuelve() {
        for rol in [Rol::Dueno, Rol::Barbero] {
            assert_eq!(Rol::desde_codigo(rol.codigo()), Some(rol));
        }
        assert_eq!(Rol::desde_codigo("admin"), None);
    }
}
```

`backend/crates/domain/src/lib.rs`:

```rust
//! Entidades y reglas de negocio. Sin dependencias externas.

mod estado;
mod fecha;
mod rol;
mod slug;

pub use estado::{DIAS_DE_GRACIA, EstadoBarberia};
pub use fecha::Fecha;
pub use rol::Rol;
pub use slug::{Slug, SlugInvalido};
```

`backend/crates/domain/src/fecha.rs`:

```rust
/// Día del calendario, contado desde el 1 de enero de 1970.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fecha(i32);

impl Fecha {
    pub fn desde_dias(dias: i32) -> Self {
        Self(dias)
    }

    pub fn dias(self) -> i32 {
        self.0
    }
}
```

- [ ] **Step 2: Comprobar que fallan**

Run: `cargo test -p domain`
Expected: error de compilación, no existe `EstadoBarberia`.

- [ ] **Step 3: Implementar**

Agregar al inicio de `backend/crates/domain/src/estado.rs`:

```rust
use crate::Fecha;

pub const DIAS_DE_GRACIA: i32 = 5;

/// Estado de una barbería. Se calcula, no se guarda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoBarberia {
    AlDia,
    EnGracia,
    Vencida,
    Suspendida,
}

impl EstadoBarberia {
    pub fn calcular(hoy: Fecha, paga_hasta: Fecha, suspendida: bool) -> Self {
        let atraso = hoy.dias() - paga_hasta.dias();
        if suspendida {
            Self::Suspendida
        } else if atraso <= 0 {
            Self::AlDia
        } else if atraso <= DIAS_DE_GRACIA {
            Self::EnGracia
        } else {
            Self::Vencida
        }
    }

    pub fn recibe_reservas(self) -> bool {
        matches!(self, Self::AlDia | Self::EnGracia)
    }

    pub fn permite_entrar(self) -> bool {
        self != Self::Suspendida
    }

    pub fn codigo(self) -> &'static str {
        match self {
            Self::AlDia => "al_dia",
            Self::EnGracia => "en_gracia",
            Self::Vencida => "vencida",
            Self::Suspendida => "suspendida",
        }
    }
}
```

Agregar al inicio de `backend/crates/domain/src/rol.rs`:

```rust
/// Rol de una persona en una barbería.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rol {
    Dueno,
    Barbero,
}

impl Rol {
    pub fn codigo(self) -> &'static str {
        match self {
            Self::Dueno => "dueno",
            Self::Barbero => "barbero",
        }
    }

    pub fn desde_codigo(codigo: &str) -> Option<Self> {
        match codigo {
            "dueno" => Some(Self::Dueno),
            "barbero" => Some(Self::Barbero),
            _ => None,
        }
    }
}
```

- [ ] **Step 4: Verificar**

Run: `cargo fmt && cargo test -p domain`
Expected: 10 pruebas pasan.

- [ ] **Step 5: Confirmar**

```bash
git add .
git commit -m "feat: agregar estado de la barberia y roles al dominio" -m "Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>"
```


---

### Task 2: Puertos y casos de uso

**Files:**
- Create: `backend/crates/application/src/{puertos,identidad}.rs`
- Modify: `backend/crates/application/Cargo.toml`, `backend/crates/application/src/lib.rs`
- Test: `backend/crates/application/tests/identidad.rs`

**Interfaces:**
- Consumes: `Fecha`, `EstadoBarberia`, `Rol`.
- Produces: `Identidades::new(verificador, repositorio, reloj)`, `.yo(token)`, `.panel(token, id)`, `ErrorAcceso`, puertos `VerificadorIdentidad`, `RepositorioIdentidad`, `Reloj`.

- [ ] **Step 1: Dependencias y prueba que falla**

`backend/crates/application/Cargo.toml`:

```toml
[package]
name = "application"
version.workspace = true
edition.workspace = true
publish.workspace = true

[dependencies]
async-trait = "0.1"
domain = { path = "../domain" }
thiserror = "2"
uuid = { version = "1", features = ["v4"] }

[dev-dependencies]
tokio = { version = "1", features = ["macros", "rt"] }
```

`backend/crates/application/tests/identidad.rs`:

```rust
use std::sync::{Arc, Mutex};

use application::*;
use async_trait::async_trait;
use domain::{EstadoBarberia, Fecha, Rol};
use uuid::Uuid;

const HOY: i32 = 20_000;

struct Verificador {
    verificado: bool,
}

#[async_trait]
impl VerificadorIdentidad for Verificador {
    async fn verificar(&self, token: &str) -> Result<IdentidadExterna, TokenInvalido> {
        if token != "bueno" {
            return Err(TokenInvalido);
        }
        Ok(IdentidadExterna {
            uid: "uid-1".into(),
            correo: " Ana@Correo.com ".into(),
            nombre: "Ana".into(),
            correo_verificado: self.verificado,
        })
    }
}

struct RelojFijo;

impl Reloj for RelojFijo {
    fn hoy(&self, _: &str) -> Fecha {
        Fecha::desde_dias(HOY)
    }
}

#[derive(Default)]
struct Repositorio {
    conocido: bool,
    barberia: Option<BarberiaDeUsuario>,
    registrados: Mutex<Vec<String>>,
}

#[async_trait]
impl RepositorioIdentidad for Repositorio {
    async fn conocido(&self, _: &str) -> Result<bool, ErrorRepositorio> {
        Ok(self.conocido)
    }
    async fn registrar(&self, i: &IdentidadExterna) -> Result<Usuario, ErrorRepositorio> {
        self.registrados.lock().unwrap().push(i.correo.clone());
        Ok(Usuario {
            id: Uuid::new_v4(),
            correo: i.correo.clone(),
            nombre: i.nombre.clone(),
            es_superadmin: false,
        })
    }
    async fn membresias(&self, _: Uuid) -> Result<Vec<Membresia>, ErrorRepositorio> {
        Ok(vec![])
    }
    async fn barberia_de(
        &self,
        _: Uuid,
        _: Uuid,
    ) -> Result<Option<BarberiaDeUsuario>, ErrorRepositorio> {
        Ok(self.barberia.clone())
    }
}

fn barberia(atraso: i32, suspendida: bool) -> BarberiaDeUsuario {
    BarberiaDeUsuario {
        id: Uuid::new_v4(),
        slug: "el-corte".into(),
        nombre: "El Corte".into(),
        zona_horaria: "America/Bogota".into(),
        paga_hasta: Fecha::desde_dias(HOY - atraso),
        suspendida,
        rol: Rol::Dueno,
    }
}

fn casos(repositorio: Arc<Repositorio>, verificado: bool) -> Identidades {
    Identidades::new(
        Arc::new(Verificador { verificado }),
        repositorio,
        Arc::new(RelojFijo),
    )
}

#[tokio::test]
async fn rechaza_un_token_malo_y_un_correo_sin_verificar() {
    let repo = Arc::new(Repositorio::default());
    let malo = casos(repo.clone(), true).yo("malo").await;
    assert!(matches!(malo, Err(ErrorAcceso::SinSesion)));
    let sin_verificar = casos(repo, false).yo("bueno").await;
    assert!(matches!(
        sin_verificar,
        Err(ErrorAcceso::CorreoSinVerificar)
    ));
}

#[tokio::test]
async fn no_registra_a_quien_no_fue_invitado() {
    let repo = Arc::new(Repositorio::default());
    let yo = casos(repo.clone(), true).yo("bueno").await.unwrap();
    assert!(yo.barberias.is_empty() && !yo.es_superadmin);
    assert!(repo.registrados.lock().unwrap().is_empty());
}

#[tokio::test]
async fn registra_al_invitado_con_el_correo_en_minusculas() {
    let repo = Arc::new(Repositorio {
        conocido: true,
        ..Default::default()
    });
    casos(repo.clone(), true).yo("bueno").await.unwrap();
    assert_eq!(*repo.registrados.lock().unwrap(), ["ana@correo.com"]);
}

#[tokio::test]
async fn el_panel_muestra_el_estado_y_bloquea_la_suspendida() {
    let abrir = |b: Option<BarberiaDeUsuario>| async move {
        let repo = Arc::new(Repositorio {
            conocido: true,
            barberia: b,
            ..Default::default()
        });
        casos(repo, true).panel("bueno", Uuid::new_v4()).await
    };
    let vencida = abrir(Some(barberia(9, false))).await.unwrap();
    assert_eq!(vencida.estado, EstadoBarberia::Vencida);
    assert!(matches!(
        abrir(Some(barberia(0, true))).await,
        Err(ErrorAcceso::BarberiaSuspendida)
    ));
    assert!(matches!(abrir(None).await, Err(ErrorAcceso::NoEncontrada)));
}
```

- [ ] **Step 2: Comprobar que falla**

Run: `cargo test -p application`
Expected: error de compilación, no existe `Identidades`.

- [ ] **Step 3: Implementar**

`backend/crates/application/src/lib.rs`:

```rust
//! Casos de uso y puertos.

mod identidad;
mod puertos;

pub use identidad::{ErrorAcceso, Identidades, Panel, Yo};
pub use puertos::{
    BarberiaDeUsuario, ErrorRepositorio, IdentidadExterna, Membresia, Reloj, RepositorioIdentidad,
    TokenInvalido, Usuario, VerificadorIdentidad,
};
```

`backend/crates/application/src/puertos.rs`:

```rust
use async_trait::async_trait;
use domain::{Fecha, Rol};
use uuid::Uuid;

/// Lo que dice un token ya validado.
#[derive(Debug, Clone)]
pub struct IdentidadExterna {
    pub uid: String,
    pub correo: String,
    pub nombre: String,
    pub correo_verificado: bool,
}

#[derive(Debug, Clone)]
pub struct Usuario {
    pub id: Uuid,
    pub correo: String,
    pub nombre: String,
    pub es_superadmin: bool,
}

#[derive(Debug, Clone)]
pub struct Membresia {
    pub barberia_id: Uuid,
    pub slug: String,
    pub nombre: String,
    pub rol: Rol,
}

#[derive(Debug, Clone)]
pub struct BarberiaDeUsuario {
    pub id: Uuid,
    pub slug: String,
    pub nombre: String,
    pub zona_horaria: String,
    pub paga_hasta: Fecha,
    pub suspendida: bool,
    pub rol: Rol,
}

#[derive(Debug, thiserror::Error)]
#[error("token no válido")]
pub struct TokenInvalido;

#[derive(Debug, thiserror::Error)]
#[error("fallo de la base de datos: {0}")]
pub struct ErrorRepositorio(pub String);

#[async_trait]
pub trait VerificadorIdentidad: Send + Sync {
    async fn verificar(&self, token: &str) -> Result<IdentidadExterna, TokenInvalido>;
}

pub trait Reloj: Send + Sync {
    /// Fecha de hoy en la zona horaria indicada.
    fn hoy(&self, zona_horaria: &str) -> Fecha;
}

/// Los correos llegan siempre en minúsculas.
#[async_trait]
pub trait RepositorioIdentidad: Send + Sync {
    /// Indica si el correo ya es de un usuario o tiene una invitación.
    async fn conocido(&self, correo: &str) -> Result<bool, ErrorRepositorio>;

    /// Crea o actualiza el usuario y activa sus invitaciones, en una transacción.
    async fn registrar(&self, identidad: &IdentidadExterna) -> Result<Usuario, ErrorRepositorio>;

    async fn membresias(&self, usuario: Uuid) -> Result<Vec<Membresia>, ErrorRepositorio>;

    async fn barberia_de(
        &self,
        usuario: Uuid,
        barberia: Uuid,
    ) -> Result<Option<BarberiaDeUsuario>, ErrorRepositorio>;
}
```

`backend/crates/application/src/identidad.rs`:

```rust
use std::sync::Arc;

use domain::{EstadoBarberia, Rol};
use uuid::Uuid;

use crate::puertos::*;

#[derive(Debug, thiserror::Error)]
pub enum ErrorAcceso {
    #[error("falta iniciar sesión")]
    SinSesion,
    #[error("el correo no está verificado")]
    CorreoSinVerificar,
    #[error("no existe")]
    NoEncontrada,
    #[error("la barbería está suspendida")]
    BarberiaSuspendida,
    #[error(transparent)]
    Repositorio(#[from] ErrorRepositorio),
}

pub struct Yo {
    pub correo: String,
    pub es_superadmin: bool,
    pub barberias: Vec<Membresia>,
}

pub struct Panel {
    pub id: Uuid,
    pub slug: String,
    pub nombre: String,
    pub rol: Rol,
    pub estado: EstadoBarberia,
}

/// Casos de uso de identidad y acceso.
pub struct Identidades {
    verificador: Arc<dyn VerificadorIdentidad>,
    repositorio: Arc<dyn RepositorioIdentidad>,
    reloj: Arc<dyn Reloj>,
}

impl Identidades {
    pub fn new(
        verificador: Arc<dyn VerificadorIdentidad>,
        repositorio: Arc<dyn RepositorioIdentidad>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self {
            verificador,
            repositorio,
            reloj,
        }
    }

    pub async fn yo(&self, token: &str) -> Result<Yo, ErrorAcceso> {
        let (identidad, usuario) = self.ingresar(token).await?;
        let Some(usuario) = usuario else {
            return Ok(Yo {
                correo: identidad.correo,
                es_superadmin: false,
                barberias: vec![],
            });
        };
        Ok(Yo {
            barberias: self.repositorio.membresias(usuario.id).await?,
            correo: usuario.correo,
            es_superadmin: usuario.es_superadmin,
        })
    }

    pub async fn panel(&self, token: &str, barberia: Uuid) -> Result<Panel, ErrorAcceso> {
        let (_, usuario) = self.ingresar(token).await?;
        let usuario = usuario.ok_or(ErrorAcceso::NoEncontrada)?;
        let b = self
            .repositorio
            .barberia_de(usuario.id, barberia)
            .await?
            .ok_or(ErrorAcceso::NoEncontrada)?;
        let hoy = self.reloj.hoy(&b.zona_horaria);
        let estado = EstadoBarberia::calcular(hoy, b.paga_hasta, b.suspendida);
        if !estado.permite_entrar() {
            return Err(ErrorAcceso::BarberiaSuspendida);
        }
        Ok(Panel {
            id: b.id,
            slug: b.slug,
            nombre: b.nombre,
            rol: b.rol,
            estado,
        })
    }

    /// Valida el token. Solo registra a quien ya existe o fue invitado.
    async fn ingresar(
        &self,
        token: &str,
    ) -> Result<(IdentidadExterna, Option<Usuario>), ErrorAcceso> {
        let mut identidad = self
            .verificador
            .verificar(token)
            .await
            .map_err(|_| ErrorAcceso::SinSesion)?;
        if !identidad.correo_verificado {
            return Err(ErrorAcceso::CorreoSinVerificar);
        }
        identidad.correo = identidad.correo.trim().to_lowercase();
        let usuario = if self.repositorio.conocido(&identidad.correo).await? {
            Some(self.repositorio.registrar(&identidad).await?)
        } else {
            None
        };
        Ok((identidad, usuario))
    }
}
```

- [ ] **Step 4: Verificar**

Run: `cargo fmt && cargo test -p application`
Expected: 4 pruebas pasan.

- [ ] **Step 5: Confirmar**

```bash
git add .
git commit -m "feat: agregar casos de uso de identidad y acceso" -m "Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>"
```


---

### Task 3: Base de datos, roles y RLS

**Files:**
- Create: `backend/scripts/crear_base.sql`, `backend/.env.example`, `backend/migrations/0001_identidad.sql`
- Modify: `.github/workflows/ci.yml`

**Interfaces:**
- Consumes: PostgreSQL 18 instalado.
- Produces: Tablas `usuario`, `barberia`, `membresia`, `auditoria`; roles `parce_owner` y `parce_app`; contexto `app.usuario_id`, `app.barberia_id`, `app.correo`, `app.superadmin`.

- [ ] **Step 1: Roles, variables y migración**

`backend/scripts/crear_base.sql`:

```sql
-- Solo para desarrollo y CI. En producción las contraseñas son otras.
CREATE ROLE parce_owner LOGIN CREATEDB PASSWORD 'parce_owner_local';
CREATE ROLE parce_app LOGIN PASSWORD 'parce_app_local';
CREATE DATABASE parce_dev OWNER parce_owner;
```

`backend/.env.example`:

```dotenv
# Dueño de las tablas: migraciones, pruebas y comando `parce`.
DATABASE_URL=postgres://parce_owner:parce_owner_local@localhost:5432/parce_dev
# Rol sin privilegios con el que se conecta la API.
APP_DATABASE_URL=postgres://parce_app:parce_app_local@localhost:5432/parce_dev
FIREBASE_PROJECT_ID=
PORT=8080
```

`backend/migrations/0001_identidad.sql`:

```sql
CREATE TABLE usuario (
  id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  correo        text NOT NULL UNIQUE CHECK (correo = lower(correo)),
  firebase_uid  text,
  nombre        text NOT NULL DEFAULT '',
  es_superadmin boolean NOT NULL DEFAULT false,
  creado_en     timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE barberia (
  id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  slug          text NOT NULL UNIQUE,
  nombre        text NOT NULL,
  zona_horaria  text NOT NULL,
  moneda        text NOT NULL,
  paga_hasta    date NOT NULL,
  suspendida_en timestamptz,
  creada_en     timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE membresia (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  barberia_id uuid NOT NULL REFERENCES barberia (id),
  correo      text NOT NULL CHECK (correo = lower(correo)),
  usuario_id  uuid REFERENCES usuario (id),
  rol         text NOT NULL CHECK (rol IN ('dueno', 'barbero')),
  creada_en   timestamptz NOT NULL DEFAULT now(),
  UNIQUE (barberia_id, correo)
);
CREATE INDEX membresia_usuario ON membresia (usuario_id);
CREATE INDEX membresia_correo ON membresia (correo);

CREATE TABLE auditoria (
  id          bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  barberia_id uuid REFERENCES barberia (id),
  usuario_id  uuid REFERENCES usuario (id),
  accion      text NOT NULL,
  detalle     jsonb NOT NULL DEFAULT '{}',
  creada_en   timestamptz NOT NULL DEFAULT now()
);

-- Contexto que la API fija en cada transacción. Sin contexto no se ve nada.
CREATE FUNCTION ctx_usuario() RETURNS uuid LANGUAGE sql STABLE
  RETURN nullif(current_setting('app.usuario_id', true), '')::uuid;
CREATE FUNCTION ctx_barberia() RETURNS uuid LANGUAGE sql STABLE
  RETURN nullif(current_setting('app.barberia_id', true), '')::uuid;
CREATE FUNCTION ctx_correo() RETURNS text LANGUAGE sql STABLE
  RETURN nullif(current_setting('app.correo', true), '');
CREATE FUNCTION ctx_superadmin() RETURNS boolean LANGUAGE sql STABLE
  RETURN coalesce(current_setting('app.superadmin', true) = 'si', false);

ALTER TABLE usuario ENABLE ROW LEVEL SECURITY;
ALTER TABLE barberia ENABLE ROW LEVEL SECURITY;
ALTER TABLE membresia ENABLE ROW LEVEL SECURITY;
ALTER TABLE auditoria ENABLE ROW LEVEL SECURITY;

CREATE POLICY usuario_propio ON usuario
  USING (id = ctx_usuario() OR correo = ctx_correo() OR ctx_superadmin())
  WITH CHECK (id = ctx_usuario() OR correo = ctx_correo() OR ctx_superadmin());

CREATE POLICY membresia_ver ON membresia FOR SELECT
  USING (usuario_id = ctx_usuario() OR correo = ctx_correo() OR ctx_superadmin());
CREATE POLICY membresia_activar ON membresia FOR UPDATE
  USING (correo = ctx_correo()) WITH CHECK (correo = ctx_correo());

-- Sin membresía no hay acceso, aunque la API pida otra barbería por error.
CREATE POLICY barberia_ver ON barberia FOR SELECT
  USING (
    ctx_superadmin()
    OR (
      (ctx_barberia() IS NULL OR id = ctx_barberia())
      AND EXISTS (
        SELECT 1 FROM membresia m
        WHERE m.barberia_id = barberia.id AND m.usuario_id = ctx_usuario()
      )
    )
  );

CREATE POLICY auditoria_agregar ON auditoria FOR INSERT
  WITH CHECK (usuario_id = ctx_usuario() OR ctx_superadmin());

GRANT USAGE ON SCHEMA public TO parce_app;
-- `es_superadmin` queda fuera: la API no puede otorgarlo.
GRANT SELECT, INSERT (correo, firebase_uid, nombre), UPDATE (firebase_uid, nombre)
  ON usuario TO parce_app;
GRANT SELECT ON barberia TO parce_app;
GRANT SELECT, UPDATE (usuario_id) ON membresia TO parce_app;
GRANT INSERT ON auditoria TO parce_app;
```

- [ ] **Step 2: Crear la base y migrar**

```powershell
cd backend
Copy-Item .env.example .env
& "C:\Program Files\PostgreSQL\18\bin\psql.exe" -v ON_ERROR_STOP=1 -U postgres -f scripts/crear_base.sql
sqlx migrate run
```

Expected: `Applied 1/migrate identidad`. `.env` queda fuera de git por `.gitignore`.

- [ ] **Step 3: Comprobar RLS a mano**

```powershell
$env:PGPASSWORD = 'parce_app_local'
& "C:\Program Files\PostgreSQL\18\bin\psql.exe" -U parce_app -d parce_dev -c "SELECT count(*) FROM barberia" -c "UPDATE usuario SET es_superadmin = true"
```

Expected: `count` 0 y luego `permission denied for table usuario`.

- [ ] **Step 4: PostgreSQL en CI**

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
      DATABASE_URL: postgres://parce_owner:parce_owner_local@localhost:5432/parce_dev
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
          tool: cargo-llvm-cov,cargo-deny,sqlx-cli
      - run: psql -v ON_ERROR_STOP=1 -h localhost -U postgres -f scripts/crear_base.sql
        env:
          PGPASSWORD: postgres
      - run: sqlx migrate run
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

- [ ] **Step 5: Confirmar**

```bash
git add backend .github
git commit -m "feat: agregar esquema de identidad con aislamiento por barberia" -m "Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>"
```


---

### Task 4: Repositorio PostgreSQL

**Files:**
- Create: `backend/crates/infrastructure/src/postgres.rs`
- Modify: `backend/crates/infrastructure/Cargo.toml`, `backend/crates/infrastructure/src/lib.rs`, `backend/deny.toml`
- Test: `backend/crates/infrastructure/tests/postgres.rs`

**Interfaces:**
- Consumes: Puertos de la tarea 2 y esquema de la tarea 3.
- Produces: `conectar(url) -> Result<PgPool, sqlx::Error>`, `RepositorioPostgres::new(pool)`, `agregar_superadmin(&pool, correo)`.

- [ ] **Step 1: Dependencias y pruebas que fallan**

`backend/crates/infrastructure/Cargo.toml`:

```toml
[package]
name = "infrastructure"
version.workspace = true
edition.workspace = true
publish.workspace = true

[dependencies]
application = { path = "../application" }
async-trait = "0.1"
domain = { path = "../domain" }
sqlx = { version = "0.9", default-features = false, features = ["runtime-tokio", "tls-rustls-ring-webpki", "postgres", "macros", "migrate", "uuid"] }
uuid = "1"
```

`backend/crates/infrastructure/src/lib.rs`:

```rust
//! Adaptadores de salida: implementan los puertos de `application`.

pub mod postgres;
```

`backend/crates/infrastructure/tests/postgres.rs`:

```rust
//! Necesita PostgreSQL y `DATABASE_URL` del dueño de las tablas.

use application::{IdentidadExterna, RepositorioIdentidad};
use domain::Rol;
use infrastructure::postgres::{RepositorioPostgres, agregar_superadmin};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use uuid::Uuid;

/// Conexión con el rol de la API, sujeto a RLS.
async fn como_api(opciones: PgConnectOptions) -> PgPool {
    PgPoolOptions::new()
        .max_connections(2)
        .connect_with(opciones.username("parce_app").password("parce_app_local"))
        .await
        .unwrap()
}

async fn barberia_con_invitacion(dueno: &PgPool, slug: &str, correo: &str) -> Uuid {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
         VALUES ($1, $1, 'America/Bogota', 'COP', current_date) RETURNING id",
    )
    .bind(slug)
    .fetch_one(dueno)
    .await
    .unwrap();
    sqlx::query("INSERT INTO membresia (barberia_id, correo, rol) VALUES ($1, $2, 'dueno')")
        .bind(id)
        .bind(correo)
        .execute(dueno)
        .await
        .unwrap();
    id
}

fn identidad(correo: &str) -> IdentidadExterna {
    IdentidadExterna {
        uid: format!("uid-{correo}"),
        correo: correo.into(),
        nombre: "Ana".into(),
        correo_verificado: true,
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn activa_la_invitacion_y_no_deja_ver_otra_barberia(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let mia = barberia_con_invitacion(&dueno, "la-mia", "ana@correo.com").await;
    let ajena = barberia_con_invitacion(&dueno, "la-ajena", "luis@correo.com").await;
    let repo = RepositorioPostgres::new(como_api(opciones).await);

    assert!(repo.conocido("ana@correo.com").await.unwrap());
    assert!(!repo.conocido("nadie@correo.com").await.unwrap());

    let ana = repo.registrar(&identidad("ana@correo.com")).await.unwrap();
    repo.registrar(&identidad("ana@correo.com")).await.unwrap();

    let membresias = repo.membresias(ana.id).await.unwrap();
    assert_eq!(membresias.len(), 1);
    assert_eq!((membresias[0].barberia_id, membresias[0].rol), (mia, Rol::Dueno));
    assert!(repo.barberia_de(ana.id, mia).await.unwrap().is_some());
    assert!(repo.barberia_de(ana.id, ajena).await.unwrap().is_none());

    let auditadas: i64 = sqlx::query_scalar("SELECT count(*) FROM auditoria")
        .fetch_one(&dueno)
        .await
        .unwrap();
    assert_eq!(auditadas, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn sin_contexto_no_se_ve_nada_y_la_api_no_crea_superadmins(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    barberia_con_invitacion(&dueno, "la-mia", "ana@correo.com").await;
    agregar_superadmin(&dueno, " Jefe@Correo.com ").await.unwrap();
    let api = como_api(opciones).await;

    for consulta in [
        "SELECT count(*) FROM usuario",
        "SELECT count(*) FROM barberia",
        "SELECT count(*) FROM membresia",
    ] {
        let filas: i64 = sqlx::query_scalar(consulta).fetch_one(&api).await.unwrap();
        assert_eq!(filas, 0, "{consulta}");
    }

    let ascenso = sqlx::query("UPDATE usuario SET es_superadmin = true")
        .execute(&api)
        .await;
    assert!(ascenso.is_err());

    let jefe = RepositorioPostgres::new(api)
        .registrar(&identidad("jefe@correo.com"))
        .await
        .unwrap();
    assert!(jefe.es_superadmin);
}
```

- [ ] **Step 2: Comprobar que fallan**

Run: `cargo test -p infrastructure`
Expected: error de compilación, no existe `RepositorioPostgres`.

- [ ] **Step 3: Implementar**

`backend/crates/infrastructure/src/postgres.rs`:

```rust
use std::time::Duration;

use application::{
    BarberiaDeUsuario, ErrorRepositorio, IdentidadExterna, Membresia, RepositorioIdentidad,
    Usuario,
};
use async_trait::async_trait;
use domain::{Fecha, Rol};
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

/// No conecta hasta la primera consulta, para que `/v1/salud` no dependa de la base.
pub fn conectar(url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(5))
        .connect_lazy(url)
}

fn fallo(error: sqlx::Error) -> ErrorRepositorio {
    ErrorRepositorio(error.to_string())
}

fn leer_rol(codigo: &str) -> Result<Rol, ErrorRepositorio> {
    Rol::desde_codigo(codigo).ok_or_else(|| ErrorRepositorio(format!("rol desconocido: {codigo}")))
}

/// Fija un valor del contexto de RLS solo durante la transacción.
async fn fijar(
    tx: &mut Transaction<'_, Postgres>,
    nombre: &str,
    valor: &str,
) -> Result<(), ErrorRepositorio> {
    sqlx::query!("SELECT set_config($1, $2, true)", nombre, valor)
        .fetch_one(&mut **tx)
        .await
        .map_err(fallo)?;
    Ok(())
}

pub struct RepositorioPostgres(PgPool);

impl RepositorioPostgres {
    pub fn new(pool: PgPool) -> Self {
        Self(pool)
    }
}

#[async_trait]
impl RepositorioIdentidad for RepositorioPostgres {
    async fn conocido(&self, correo: &str) -> Result<bool, ErrorRepositorio> {
        let mut tx = self.0.begin().await.map_err(fallo)?;
        fijar(&mut tx, "app.correo", correo).await?;
        let fila = sqlx::query!(
            r#"SELECT (EXISTS (SELECT 1 FROM usuario WHERE correo = $1)
                   OR EXISTS (SELECT 1 FROM membresia WHERE correo = $1)) AS "conocido!""#,
            correo
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        Ok(fila.conocido)
    }

    async fn registrar(&self, i: &IdentidadExterna) -> Result<Usuario, ErrorRepositorio> {
        let mut tx = self.0.begin().await.map_err(fallo)?;
        fijar(&mut tx, "app.correo", &i.correo).await?;
        let u = sqlx::query!(
            "INSERT INTO usuario (correo, firebase_uid, nombre) VALUES ($1, $2, $3)
             ON CONFLICT (correo) DO UPDATE SET
               firebase_uid = EXCLUDED.firebase_uid,
               nombre = coalesce(nullif(usuario.nombre, ''), EXCLUDED.nombre)
             RETURNING id, correo, nombre, es_superadmin",
            i.correo,
            i.uid,
            i.nombre
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        fijar(&mut tx, "app.usuario_id", &u.id.to_string()).await?;
        let activadas = sqlx::query!(
            "UPDATE membresia SET usuario_id = $1
             WHERE correo = $2 AND usuario_id IS DISTINCT FROM $1
             RETURNING barberia_id",
            u.id,
            i.correo
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        for activada in activadas {
            sqlx::query!(
                "INSERT INTO auditoria (barberia_id, usuario_id, accion)
                 VALUES ($1, $2, 'acceso_activado')",
                activada.barberia_id,
                u.id
            )
            .execute(&mut *tx)
            .await
            .map_err(fallo)?;
        }
        tx.commit().await.map_err(fallo)?;
        Ok(Usuario {
            id: u.id,
            correo: u.correo,
            nombre: u.nombre,
            es_superadmin: u.es_superadmin,
        })
    }

    async fn membresias(&self, usuario: Uuid) -> Result<Vec<Membresia>, ErrorRepositorio> {
        let mut tx = self.0.begin().await.map_err(fallo)?;
        fijar(&mut tx, "app.usuario_id", &usuario.to_string()).await?;
        let filas = sqlx::query!(
            "SELECT b.id, b.slug, b.nombre, m.rol
             FROM membresia m JOIN barberia b ON b.id = m.barberia_id
             WHERE m.usuario_id = $1
             ORDER BY b.nombre",
            usuario
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fallo)?;
        filas
            .into_iter()
            .map(|f| {
                Ok(Membresia {
                    barberia_id: f.id,
                    slug: f.slug,
                    nombre: f.nombre,
                    rol: leer_rol(&f.rol)?,
                })
            })
            .collect()
    }

    async fn barberia_de(
        &self,
        usuario: Uuid,
        barberia: Uuid,
    ) -> Result<Option<BarberiaDeUsuario>, ErrorRepositorio> {
        let mut tx = self.0.begin().await.map_err(fallo)?;
        fijar(&mut tx, "app.usuario_id", &usuario.to_string()).await?;
        fijar(&mut tx, "app.barberia_id", &barberia.to_string()).await?;
        let fila = sqlx::query!(
            r#"SELECT b.id, b.slug, b.nombre, b.zona_horaria,
                      (b.paga_hasta - DATE '1970-01-01') AS "paga_hasta_dias!",
                      (b.suspendida_en IS NOT NULL) AS "suspendida!", m.rol
               FROM membresia m JOIN barberia b ON b.id = m.barberia_id
               WHERE m.usuario_id = $1 AND b.id = $2"#,
            usuario,
            barberia
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fallo)?;
        fila.map(|f| {
            Ok(BarberiaDeUsuario {
                id: f.id,
                slug: f.slug,
                nombre: f.nombre,
                zona_horaria: f.zona_horaria,
                paga_hasta: Fecha::desde_dias(f.paga_hasta_dias),
                suspendida: f.suspendida,
                rol: leer_rol(&f.rol)?,
            })
        })
        .transpose()
    }
}

/// Se ejecuta con el dueño de las tablas, desde el comando `parce`.
pub async fn agregar_superadmin(pool: &PgPool, correo: &str) -> Result<(), ErrorRepositorio> {
    let correo = correo.trim().to_lowercase();
    let mut tx = pool.begin().await.map_err(fallo)?;
    let u = sqlx::query!(
        "INSERT INTO usuario (correo, es_superadmin) VALUES ($1, true)
         ON CONFLICT (correo) DO UPDATE SET es_superadmin = true
         RETURNING id",
        correo
    )
    .fetch_one(&mut *tx)
    .await
    .map_err(fallo)?;
    sqlx::query!(
        "INSERT INTO auditoria (usuario_id, accion) VALUES ($1, 'superadmin_agregado')",
        u.id
    )
    .execute(&mut *tx)
    .await
    .map_err(fallo)?;
    tx.commit().await.map_err(fallo)
}
```

- [ ] **Step 4: Permitir la licencia de los certificados raíz**

SQLx y reqwest traen los certificados de Mozilla, con licencia `CDLA-Permissive-2.0`.

`backend/deny.toml`:

```toml
[graph]
all-features = true

[advisories]
version = 2

[licenses]
allow = [
    "Apache-2.0",
    "Apache-2.0 WITH LLVM-exception",
    "BSD-3-Clause",
    "CDLA-Permissive-2.0",
    "ISC",
    "MIT",
    "Unicode-3.0",
    "Zlib",
]
private = { ignore = true }

[bans]
multiple-versions = "warn"

[sources]
unknown-registry = "deny"
unknown-git = "deny"
```

- [ ] **Step 5: Verificar**

Run: `cargo fmt && cargo test -p infrastructure && cargo deny check`
Expected: 2 pruebas pasan; `advisories ok, bans ok, licenses ok, sources ok`.

- [ ] **Step 6: Confirmar**

```bash
git add .
git commit -m "feat: agregar repositorio PostgreSQL de identidad" -m "Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>"
```


---

### Task 5: Verificador de Firebase y reloj

**Files:**
- Create: `backend/crates/infrastructure/src/{firebase,reloj}.rs`
- Modify: `backend/crates/infrastructure/Cargo.toml`, `backend/crates/infrastructure/src/lib.rs`
- Test: `backend/crates/infrastructure/tests/firebase.rs`

**Interfaces:**
- Consumes: Puertos `VerificadorIdentidad` y `Reloj`.
- Produces: `VerificadorFirebase::new(proyecto, Box::new(ClavesDeGoogle::new()))`, `RelojSistema`.

- [ ] **Step 1: Dependencias y pruebas que fallan**

La prueba genera sus claves en cada ejecución; no se guarda ninguna clave privada.

`backend/crates/infrastructure/Cargo.toml`:

```toml
[package]
name = "infrastructure"
version.workspace = true
edition.workspace = true
publish.workspace = true

[dependencies]
application = { path = "../application" }
async-trait = "0.1"
domain = { path = "../domain" }
jiff = "1"
jsonwebtoken = { version = "12", features = ["aws_lc_rs"] }
reqwest = { version = "0.13", default-features = false, features = ["rustls", "json"] }
serde = { version = "1", features = ["derive"] }
sqlx = { version = "0.9", default-features = false, features = ["runtime-tokio", "tls-rustls-ring-webpki", "postgres", "macros", "migrate", "uuid"] }
tokio = { version = "1", features = ["sync"] }
uuid = "1"

[dev-dependencies]
aws-lc-rs = "1"
base64 = "0.22"
serde_json = "1"
tokio = { version = "1", features = ["macros", "rt"] }
```

`backend/crates/infrastructure/src/lib.rs`:

```rust
//! Adaptadores de salida: implementan los puertos de `application`.

pub mod firebase;
pub mod postgres;
pub mod reloj;
```

`backend/crates/infrastructure/tests/firebase.rs`:

```rust
use std::time::{SystemTime, UNIX_EPOCH};

use application::{TokenInvalido, VerificadorIdentidad};
use async_trait::async_trait;
use aws_lc_rs::encoding::{AsDer, Pkcs8V1Der};
use aws_lc_rs::rsa::{KeyPair, KeySize};
use aws_lc_rs::signature::KeyPair as _;
use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use infrastructure::firebase::{FuenteDeClaves, VerificadorFirebase};
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode, jwk::JwkSet};
use serde_json::{Value, json};

struct Fijas(JwkSet);

#[async_trait]
impl FuenteDeClaves for Fijas {
    async fn obtener(&self) -> Result<JwkSet, TokenInvalido> {
        Ok(self.0.clone())
    }
}

/// Genera una clave de prueba en cada ejecución: no se guarda ninguna.
fn par() -> (EncodingKey, JwkSet) {
    let par = KeyPair::generate(KeySize::Rsa2048).unwrap();
    let der = AsDer::<Pkcs8V1Der>::as_der(&par).unwrap();
    let pem = format!(
        "-----BEGIN {0}-----\n{1}\n-----END {0}-----\n",
        "PRIVATE KEY",
        STANDARD.encode(der.as_ref())
    );
    let publica = par.public_key();
    let n = publica.modulus().big_endian_without_leading_zero().to_vec();
    let e = publica
        .exponent()
        .big_endian_without_leading_zero()
        .to_vec();
    let claves = serde_json::from_value(json!({"keys": [{
        "kty": "RSA", "alg": "RS256", "use": "sig", "kid": "prueba",
        "n": URL_SAFE_NO_PAD.encode(n), "e": URL_SAFE_NO_PAD.encode(e),
    }]}))
    .unwrap();
    (EncodingKey::from_rsa_pem(pem.as_bytes()).unwrap(), claves)
}

fn reclamos() -> Value {
    let ahora = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    json!({
        "sub": "uid-1", "email": "ana@correo.com", "email_verified": true, "name": "Ana",
        "aud": "mi-proyecto", "iss": "https://securetoken.google.com/mi-proyecto",
        "exp": ahora + 600, "iat": ahora,
    })
}

fn firmar(clave: &EncodingKey, reclamos: &Value) -> String {
    let mut cabecera = Header::new(Algorithm::RS256);
    cabecera.kid = Some("prueba".into());
    encode(&cabecera, reclamos, clave).unwrap()
}

#[tokio::test]
async fn acepta_un_token_valido_y_rechaza_los_alterados() {
    let (clave, claves) = par();
    let verificador = VerificadorFirebase::new("mi-proyecto".into(), Box::new(Fijas(claves)));

    let ok = verificador
        .verificar(&firmar(&clave, &reclamos()))
        .await
        .unwrap();
    assert_eq!(
        (ok.correo.as_str(), ok.correo_verificado),
        ("ana@correo.com", true)
    );

    for (campo, valor) in [
        ("aud", json!("otro")),
        ("iss", json!("https://securetoken.google.com/otro")),
        ("exp", json!(1_000_000)),
        ("sub", json!("")),
    ] {
        let mut malos = reclamos();
        malos[campo] = valor;
        let token = firmar(&clave, &malos);
        assert!(verificador.verificar(&token).await.is_err(), "{campo}");
    }

    let (otra_clave, _) = par();
    let falso = firmar(&otra_clave, &reclamos());
    assert!(verificador.verificar(&falso).await.is_err());
    assert!(verificador.verificar("basura").await.is_err());
}
```

Crear `firebase.rs` vacío y `reloj.rs` con solo las pruebas:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_dia_depende_de_la_zona_horaria() {
        let instante: Timestamp = "2026-12-26T03:00:00Z".parse().unwrap();
        let utc = fecha_en(instante, "UTC").dias();
        assert_eq!(fecha_en(instante, "America/Bogota").dias(), utc - 1);
        assert_eq!(fecha_en(instante, "no/existe").dias(), utc);
    }
}
```

- [ ] **Step 2: Comprobar que fallan**

Run: `cargo test -p infrastructure`
Expected: errores de compilación, no existen `VerificadorFirebase` ni `fecha_en`.

- [ ] **Step 3: Implementar**

`backend/crates/infrastructure/src/firebase.rs`:

```rust
use std::time::{Duration, Instant};

use application::{IdentidadExterna, TokenInvalido, VerificadorIdentidad};
use async_trait::async_trait;
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header, jwk::JwkSet};
use serde::Deserialize;
use tokio::sync::Mutex;

const URL_CLAVES: &str =
    "https://www.googleapis.com/service_accounts/v1/jwk/securetoken@system.gserviceaccount.com";
const VIGENCIA: Duration = Duration::from_secs(3600);
/// Evita pedir las claves una y otra vez por tokens con un `kid` inventado.
const ESPERA_MINIMA: Duration = Duration::from_secs(60);

#[async_trait]
pub trait FuenteDeClaves: Send + Sync {
    async fn obtener(&self) -> Result<JwkSet, TokenInvalido>;
}

pub struct ClavesDeGoogle(reqwest::Client);

impl ClavesDeGoogle {
    pub fn new() -> Self {
        Self(reqwest::Client::new())
    }
}

impl Default for ClavesDeGoogle {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl FuenteDeClaves for ClavesDeGoogle {
    async fn obtener(&self) -> Result<JwkSet, TokenInvalido> {
        let respuesta = self
            .0
            .get(URL_CLAVES)
            .timeout(Duration::from_secs(5))
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|_| TokenInvalido)?;
        respuesta.json().await.map_err(|_| TokenInvalido)
    }
}

#[derive(Deserialize)]
struct Reclamos {
    sub: String,
    email: Option<String>,
    #[serde(default)]
    email_verified: bool,
    name: Option<String>,
}

/// Valida tokens de Firebase: firma, emisor, audiencia y vencimiento.
pub struct VerificadorFirebase {
    proyecto: String,
    fuente: Box<dyn FuenteDeClaves>,
    cache: Mutex<Option<(Instant, JwkSet)>>,
}

impl VerificadorFirebase {
    pub fn new(proyecto: String, fuente: Box<dyn FuenteDeClaves>) -> Self {
        Self {
            proyecto,
            fuente,
            cache: Mutex::new(None),
        }
    }

    async fn clave(&self, kid: &str) -> Result<DecodingKey, TokenInvalido> {
        let mut cache = self.cache.lock().await;
        let renovar = match cache.as_ref() {
            None => true,
            Some((momento, claves)) => {
                let edad = momento.elapsed();
                edad > VIGENCIA || (claves.find(kid).is_none() && edad > ESPERA_MINIMA)
            }
        };
        if renovar {
            *cache = Some((Instant::now(), self.fuente.obtener().await?));
        }
        let jwk = cache
            .as_ref()
            .and_then(|(_, c)| c.find(kid))
            .ok_or(TokenInvalido)?;
        DecodingKey::from_jwk(jwk).map_err(|_| TokenInvalido)
    }
}

#[async_trait]
impl VerificadorIdentidad for VerificadorFirebase {
    async fn verificar(&self, token: &str) -> Result<IdentidadExterna, TokenInvalido> {
        let kid = decode_header(token)
            .map_err(|_| TokenInvalido)?
            .kid
            .ok_or(TokenInvalido)?;
        let clave = self.clave(&kid).await?;
        let mut reglas = Validation::new(Algorithm::RS256);
        reglas.set_audience(&[&self.proyecto]);
        reglas.set_issuer(&[format!("https://securetoken.google.com/{}", self.proyecto)]);
        reglas.set_required_spec_claims(&["exp", "aud", "iss", "sub"]);
        let c = decode::<Reclamos>(token, &clave, &reglas)
            .map_err(|_| TokenInvalido)?
            .claims;
        if c.sub.is_empty() {
            return Err(TokenInvalido);
        }
        let correo = c.email.ok_or(TokenInvalido)?;
        Ok(IdentidadExterna {
            uid: c.sub,
            nombre: c.name.unwrap_or_default(),
            correo,
            correo_verificado: c.email_verified,
        })
    }
}
```

Agregar al inicio de `reloj.rs`:

```rust
use application::Reloj;
use domain::Fecha;
use jiff::{Timestamp, civil::date, tz::TimeZone};

pub struct RelojSistema;

impl Reloj for RelojSistema {
    fn hoy(&self, zona_horaria: &str) -> Fecha {
        fecha_en(Timestamp::now(), zona_horaria)
    }
}

/// Una zona desconocida se trata como UTC.
fn fecha_en(instante: Timestamp, zona_horaria: &str) -> Fecha {
    let zona = TimeZone::get(zona_horaria).unwrap_or(TimeZone::UTC);
    let dia = zona.to_datetime(instante).date();
    let desde_1970 = date(1970, 1, 1)
        .until(dia)
        .expect("la diferencia entre dos fechas válidas cabe en un periodo");
    Fecha::desde_dias(desde_1970.get_days())
}
```

- [ ] **Step 4: Verificar**

Run: `cargo fmt && cargo test -p infrastructure && cargo deny check`
Expected: 4 pruebas pasan y `cargo deny` sigue limpio.

- [ ] **Step 5: Confirmar**

```bash
git add .
git commit -m "feat: validar tokens de Firebase y calcular la fecha por zona" -m "Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>"
```


---

### Task 6: API y comando `parce`

**Files:**
- Create: `backend/crates/api/src/{identidad,errores}.rs`, `backend/crates/api/src/bin/parce.rs`
- Modify: `backend/crates/api/Cargo.toml`, `backend/crates/api/src/{lib,main}.rs`
- Test: `backend/crates/api/tests/{rutas,aislamiento}.rs`

**Interfaces:**
- Consumes: `Identidades`, `RepositorioPostgres`, `VerificadorFirebase`, `RelojSistema`.
- Produces: `api::app(Arc<Identidades>)`; `GET /v1/yo` devuelve `{correo, es_superadmin, barberias:[{id,slug,nombre,rol}]}`; `GET /v1/barberias/{id}` devuelve `{id,slug,nombre,rol,estado}`; errores `{title,status,codigo}`.

- [ ] **Step 1: Dependencias y pruebas que fallan**

Borrar `backend/crates/api/tests/salud.rs`; `rutas.rs` lo reemplaza.

`backend/crates/api/Cargo.toml`:

```toml
[package]
name = "api"
version.workspace = true
edition.workspace = true
publish.workspace = true
default-run = "api"

[dependencies]
application = { path = "../application" }
axum = "0.8"
domain = { path = "../domain" }
dotenvy = "0.15"
infrastructure = { path = "../infrastructure" }
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["macros", "net", "rt-multi-thread"] }
uuid = { version = "1", features = ["serde"] }

[dev-dependencies]
async-trait = "0.1"
http-body-util = "0.1"
serde_json = "1"
tower = { version = "0.5", features = ["util"] }
sqlx = { version = "0.9", default-features = false, features = ["runtime-tokio", "postgres", "macros", "migrate", "uuid"] }
```

`backend/crates/api/tests/rutas.rs`:

```rust
use std::sync::Arc;

use application::*;
use async_trait::async_trait;
use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use domain::Fecha;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

/// El token de prueba es el correo; `nulo` no es válido.
struct Verificador;

#[async_trait]
impl VerificadorIdentidad for Verificador {
    async fn verificar(&self, token: &str) -> Result<IdentidadExterna, TokenInvalido> {
        if token == "nulo" {
            return Err(TokenInvalido);
        }
        Ok(IdentidadExterna {
            uid: "uid".into(),
            correo: token.into(),
            nombre: "Ana".into(),
            correo_verificado: !token.starts_with("sin-verificar"),
        })
    }
}

struct Vacio;

#[async_trait]
impl RepositorioIdentidad for Vacio {
    async fn conocido(&self, correo: &str) -> Result<bool, ErrorRepositorio> {
        if correo == "caida@correo.com" {
            return Err(ErrorRepositorio("sin conexión".into()));
        }
        Ok(false)
    }
    async fn registrar(&self, _: &IdentidadExterna) -> Result<Usuario, ErrorRepositorio> {
        unreachable!()
    }
    async fn membresias(&self, _: Uuid) -> Result<Vec<Membresia>, ErrorRepositorio> {
        unreachable!()
    }
    async fn barberia_de(
        &self,
        _: Uuid,
        _: Uuid,
    ) -> Result<Option<BarberiaDeUsuario>, ErrorRepositorio> {
        unreachable!()
    }
}

impl Reloj for Vacio {
    fn hoy(&self, _: &str) -> Fecha {
        Fecha::desde_dias(0)
    }
}

async fn pedir(ruta: &str, token: Option<&str>) -> (StatusCode, Value) {
    let casos = Identidades::new(Arc::new(Verificador), Arc::new(Vacio), Arc::new(Vacio));
    let mut peticion = Request::get(ruta);
    if let Some(token) = token {
        peticion = peticion.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let respuesta = api::app(Arc::new(casos))
        .oneshot(peticion.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let estado = respuesta.status();
    let cuerpo = respuesta.into_body().collect().await.unwrap().to_bytes();
    (estado, serde_json::from_slice(&cuerpo).unwrap())
}

const PRIVADAS: [&str; 2] = [
    "/v1/yo",
    "/v1/barberias/00000000-0000-0000-0000-000000000000",
];

#[tokio::test]
async fn salud_es_publica() {
    assert_eq!(
        pedir("/v1/salud", None).await,
        (StatusCode::OK, json!({"estado": "ok"}))
    );
}

#[tokio::test]
async fn toda_ruta_privada_exige_un_token_valido() {
    for ruta in PRIVADAS {
        for token in [None, Some("nulo")] {
            let (estado, cuerpo) = pedir(ruta, token).await;
            assert_eq!(estado, StatusCode::UNAUTHORIZED, "{ruta}");
            assert_eq!(cuerpo["codigo"], "sin_sesion", "{ruta}");
        }
        let (estado, cuerpo) = pedir(ruta, Some("sin-verificar@correo.com")).await;
        assert_eq!(estado, StatusCode::FORBIDDEN, "{ruta}");
        assert_eq!(cuerpo["codigo"], "correo_sin_verificar", "{ruta}");
    }
}

#[tokio::test]
async fn un_desconocido_no_tiene_barberias_ni_panel() {
    let (estado, cuerpo) = pedir(PRIVADAS[0], Some("nadie@correo.com")).await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(cuerpo["barberias"], json!([]));
    let (estado, cuerpo) = pedir(PRIVADAS[1], Some("nadie@correo.com")).await;
    assert_eq!(estado, StatusCode::NOT_FOUND);
    assert_eq!(cuerpo["codigo"], "no_encontrada");
}

#[tokio::test]
async fn si_la_base_falla_responde_503_sin_detalles() {
    let (estado, cuerpo) = pedir(PRIVADAS[0], Some("caida@correo.com")).await;
    assert_eq!(estado, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(cuerpo["codigo"], "no_disponible");
    assert!(!cuerpo.to_string().contains("conexión"));
}
```

`backend/crates/api/tests/aislamiento.rs`:

```rust
//! RS-01 por ruta, con PostgreSQL real y el rol de la API.

use std::sync::Arc;

use application::{Identidades, IdentidadExterna, TokenInvalido, VerificadorIdentidad};
use async_trait::async_trait;
use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use infrastructure::postgres::RepositorioPostgres;
use infrastructure::reloj::RelojSistema;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use tower::ServiceExt;
use uuid::Uuid;

/// El token de prueba es el correo.
struct Verificador;

#[async_trait]
impl VerificadorIdentidad for Verificador {
    async fn verificar(&self, token: &str) -> Result<IdentidadExterna, TokenInvalido> {
        Ok(IdentidadExterna {
            uid: token.into(),
            correo: token.into(),
            nombre: String::new(),
            correo_verificado: true,
        })
    }
}

async fn crear(dueno: &PgPool, slug: &str, correo: &str) -> Uuid {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
         VALUES ($1, $1, 'America/Bogota', 'COP', current_date + 7) RETURNING id",
    )
    .bind(slug)
    .fetch_one(dueno)
    .await
    .unwrap();
    sqlx::query("INSERT INTO membresia (barberia_id, correo, rol) VALUES ($1, $2, 'dueno')")
        .bind(id)
        .bind(correo)
        .execute(dueno)
        .await
        .unwrap();
    id
}

async fn pedir(casos: &Arc<Identidades>, ruta: String) -> (StatusCode, Value) {
    let peticion = Request::get(ruta)
        .header(header::AUTHORIZATION, "Bearer ana@correo.com")
        .body(Body::empty())
        .unwrap();
    let respuesta = api::app(casos.clone()).oneshot(peticion).await.unwrap();
    let estado = respuesta.status();
    let cuerpo = respuesta.into_body().collect().await.unwrap().to_bytes();
    (estado, serde_json::from_slice(&cuerpo).unwrap())
}

#[sqlx::test(migrations = "../../migrations")]
async fn ninguna_ruta_entrega_datos_de_otra_barberia(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let dueno = PgPool::connect_with(opciones.clone()).await.unwrap();
    let mia = crear(&dueno, "la-mia", "ana@correo.com").await;
    let ajena = crear(&dueno, "la-ajena", "luis@correo.com").await;
    let api = PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
        .await
        .unwrap();
    let casos = Arc::new(Identidades::new(
        Arc::new(Verificador),
        Arc::new(RepositorioPostgres::new(api)),
        Arc::new(RelojSistema),
    ));

    let (_, yo) = pedir(&casos, "/v1/yo".into()).await;
    assert_eq!(yo["barberias"].as_array().unwrap().len(), 1);
    assert_eq!(yo["barberias"][0]["slug"], json!("la-mia"));

    let (estado, panel) = pedir(&casos, format!("/v1/barberias/{mia}")).await;
    assert_eq!((estado, &panel["estado"]), (StatusCode::OK, &json!("al_dia")));

    let (estado, cuerpo) = pedir(&casos, format!("/v1/barberias/{ajena}")).await;
    assert_eq!(estado, StatusCode::NOT_FOUND);
    assert!(!cuerpo.to_string().contains("la-ajena"));
}
```

- [ ] **Step 2: Comprobar que fallan**

Run: `cargo test -p api`
Expected: error de compilación, `api::app` no recibe argumentos.

- [ ] **Step 3: Implementar**

`backend/crates/api/src/lib.rs`:

```rust
//! Adaptador de entrada HTTP.

mod errores;
mod identidad;

use std::sync::Arc;

use application::Identidades;
use axum::{Json, Router, routing::get};
use serde::Serialize;

#[derive(Serialize)]
struct Salud {
    estado: &'static str,
}

pub fn app(identidades: Arc<Identidades>) -> Router {
    Router::new()
        .route("/v1/salud", get(salud))
        .route("/v1/yo", get(identidad::yo))
        .route("/v1/barberias/{id}", get(identidad::panel))
        .with_state(identidades)
}

/// No consulta la base de datos, para que un monitor no la despierte.
async fn salud() -> Json<Salud> {
    Json(Salud { estado: "ok" })
}
```

`backend/crates/api/src/identidad.rs`:

```rust
use std::sync::Arc;

use application::{ErrorAcceso, Identidades};
use axum::{
    Json,
    extract::{FromRequestParts, Path, State},
    http::{header, request::Parts},
};
use serde::Serialize;
use uuid::Uuid;

use crate::errores::ErrorApi;

/// Token de la cabecera `Authorization: Bearer`. Sin él no hay acceso.
pub struct Token(String);

impl<S: Send + Sync> FromRequestParts<S> for Token {
    type Rejection = ErrorApi;

    async fn from_request_parts(partes: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        partes
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .map(|t| Token(t.to_owned()))
            .ok_or_else(|| ErrorAcceso::SinSesion.into())
    }
}

#[derive(Serialize)]
pub struct BarberiaResumen {
    id: Uuid,
    slug: String,
    nombre: String,
    rol: &'static str,
}

#[derive(Serialize)]
pub struct YoRespuesta {
    correo: String,
    es_superadmin: bool,
    barberias: Vec<BarberiaResumen>,
}

#[derive(Serialize)]
pub struct PanelRespuesta {
    id: Uuid,
    slug: String,
    nombre: String,
    rol: &'static str,
    estado: &'static str,
}

pub async fn yo(
    State(casos): State<Arc<Identidades>>,
    Token(token): Token,
) -> Result<Json<YoRespuesta>, ErrorApi> {
    let yo = casos.yo(&token).await?;
    let barberias = yo
        .barberias
        .into_iter()
        .map(|m| BarberiaResumen {
            id: m.barberia_id,
            slug: m.slug,
            nombre: m.nombre,
            rol: m.rol.codigo(),
        })
        .collect();
    Ok(Json(YoRespuesta {
        correo: yo.correo,
        es_superadmin: yo.es_superadmin,
        barberias,
    }))
}

pub async fn panel(
    State(casos): State<Arc<Identidades>>,
    token: Token,
    Path(id): Path<Uuid>,
) -> Result<Json<PanelRespuesta>, ErrorApi> {
    let p = casos.panel(&token.0, id).await?;
    Ok(Json(PanelRespuesta {
        id: p.id,
        slug: p.slug,
        nombre: p.nombre,
        rol: p.rol.codigo(),
        estado: p.estado.codigo(),
    }))
}
```

`backend/crates/api/src/errores.rs`:

```rust
use application::ErrorAcceso;
use axum::{
    Json,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;

/// `application/problem+json` (RFC 9457) con un código estable.
#[derive(Serialize)]
struct Problema {
    title: String,
    status: u16,
    codigo: &'static str,
}

pub struct ErrorApi(ErrorAcceso);

impl From<ErrorAcceso> for ErrorApi {
    fn from(error: ErrorAcceso) -> Self {
        Self(error)
    }
}

impl IntoResponse for ErrorApi {
    fn into_response(self) -> Response {
        use ErrorAcceso::*;
        let (estado, codigo) = match &self.0 {
            SinSesion => (StatusCode::UNAUTHORIZED, "sin_sesion"),
            CorreoSinVerificar => (StatusCode::FORBIDDEN, "correo_sin_verificar"),
            NoEncontrada => (StatusCode::NOT_FOUND, "no_encontrada"),
            BarberiaSuspendida => (StatusCode::FORBIDDEN, "barberia_suspendida"),
            Repositorio(error) => {
                eprintln!("{error}");
                (StatusCode::SERVICE_UNAVAILABLE, "no_disponible")
            }
        };
        let title = match &self.0 {
            Repositorio(_) => "el servicio no está disponible".to_owned(),
            otro => otro.to_string(),
        };
        let cuerpo = Json(Problema {
            title,
            status: estado.as_u16(),
            codigo,
        });
        (
            estado,
            [(header::CONTENT_TYPE, "application/problem+json")],
            cuerpo,
        )
            .into_response()
    }
}
```

`backend/crates/api/src/main.rs`:

```rust
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use application::Identidades;
use infrastructure::firebase::{ClavesDeGoogle, VerificadorFirebase};
use infrastructure::postgres::{RepositorioPostgres, conectar};
use infrastructure::reloj::RelojSistema;

fn variable(nombre: &str) -> Result<String, String> {
    std::env::var(nombre)
        .ok()
        .filter(|v| !v.is_empty())
        .ok_or_else(|| format!("falta la variable {nombre}"))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let puerto: u16 = match std::env::var("PORT") {
        Ok(valor) => valor.parse()?,
        Err(_) => 8080,
    };
    let verificador = VerificadorFirebase::new(
        variable("FIREBASE_PROJECT_ID")?,
        Box::new(ClavesDeGoogle::new()),
    );
    let repositorio = RepositorioPostgres::new(conectar(&variable("APP_DATABASE_URL")?)?);
    let identidades = Identidades::new(
        Arc::new(verificador),
        Arc::new(repositorio),
        Arc::new(RelojSistema),
    );
    let direccion = SocketAddr::from((Ipv4Addr::UNSPECIFIED, puerto));
    let escucha = tokio::net::TcpListener::bind(direccion).await?;
    axum::serve(escucha, api::app(Arc::new(identidades))).await?;
    Ok(())
}
```

`backend/crates/api/src/bin/parce.rs`:

```rust
//! Tareas de operación: `parce admin agregar <correo>`.

use infrastructure::postgres::{agregar_superadmin, conectar};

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
        _ => Err("uso: parce admin agregar <correo>".into()),
    }
}
```

- [ ] **Step 4: Verificar**

Run: `cargo fmt && cargo test && cargo clippy --all-targets -- -D warnings && cargo llvm-cov -p domain --fail-under-lines 90`
Expected: todas las pruebas pasan, sin advertencias.

- [ ] **Step 5: Probar el comando y la API**

Poner el identificador del proyecto en `FIREBASE_PROJECT_ID` de `backend/.env`.

```powershell
cargo run -p api --bin parce -- admin agregar tu@correo.com
cargo run -p api
```

En otra terminal: `curl.exe -i http://localhost:8080/v1/yo`
Expected: `401` con `"codigo":"sin_sesion"`.

- [ ] **Step 6: Confirmar**

```bash
git add .
git commit -m "feat: agregar rutas de identidad y comando de superadministrador" -m "Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>"
```


---

### Task 7: Prototipo visual (puerta de aprobación)

**Files:**
- Create: `docs/prototipos/07a/index.html`
- Modify: spec 05

**Interfaces:**
- Consumes: Spec 05 y spec 07a §6.
- Produces: Valores de los tokens `--fondo`, `--superficie`, `--texto`, `--suave`, `--borde`, `--acento`, `--sobre-acento`, `--bien`, `--alerta`, `--peligro` y la tipografía.

- [ ] **Step 1: Cargar las skills de diseño**

Invocar `frontend-design` e `impeccable` (regla del usuario y spec 05). Contexto: parce-flow es neutra para que cada barbería se sienta propia; base neutra, un color de acento y colores de estado que siempre van con icono o texto; WCAG 2.2 AA.

- [ ] **Step 2: Hacer el prototipo navegable**

Un solo archivo `docs/prototipos/07a/index.html`, sin compilación, a 360 px, con: entrar, crear cuenta, verificar correo, elegir barbería, panel en cada estado (al día, en gracia, vencida, suspendida), sin permiso, cargando, error y sin conexión, en claro y oscuro. Textos iguales a los de la tarea 9. Sin emojis ni stickers: iconos SVG de Lucide.

- [ ] **Step 3: Aprobación del usuario (no seguir sin ella)**

El usuario aprueba color de acento, tipografía y logo provisional.

- [ ] **Step 4: Anotar lo decidido y confirmar**

En `docs/superpowers/specs/2026-12-25-05-experiencia-usuario-design.md`, reemplazar la sección «10. Por definir» con los valores aprobados.

```bash
git add docs
git commit -m "docs: agregar prototipo aprobado de acceso y panel" -m "Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>"
```


---

### Task 8: Base de la web

**Files:**
- Create: `web/src/{sesion,api,tema,componentes,pruebas}/`, `web/.env.example`
- Modify: `web/package.json`, `web/vite.config.ts`, `web/src/index.css`

**Interfaces:**
- Consumes: Contrato de la API (tarea 6) y tokens (tarea 7).
- Produces: Interfaz `Auth`, `ProveedorSesion`, `useSesion()`, `useRecurso<T>(ruta)`, `ErrorApi`, `Cargando`, `Aviso`, `AvisoError`, `AvisoSinConexion`, `ControlTema`, clases `boton`, `boton-principal`, `campo`.

- [ ] **Step 1: Dependencias y configuración**

```bash
cd web
npm install firebase@13 react-router@8 lucide-react@1
```

`web/vite.config.ts`:

```ts
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  plugins: [react(), tailwindcss()],
  server: { proxy: { '/v1': 'http://localhost:8080' } },
  test: { environment: 'jsdom', setupFiles: './src/pruebas/preparar.ts' },
});
```

`web/src/pruebas/preparar.ts`:

```ts
import { cleanup } from '@testing-library/react';
import { afterEach, vi } from 'vitest';

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  localStorage.clear();
  delete document.documentElement.dataset.tema;
});
```

`web/.env.example`:

```dotenv
# Configuración pública de la app web en Firebase (no son secretos).
VITE_FIREBASE_API_KEY=
VITE_FIREBASE_AUTH_DOMAIN=
VITE_FIREBASE_PROJECT_ID=
VITE_FIREBASE_APP_ID=
```

- [ ] **Step 2: Prueba que falla**

`web/src/tema/ControlTema.test.tsx`:

```tsx
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ControlTema } from './ControlTema';

test('sigue al sistema por defecto y recuerda la elección', () => {
  render(<ControlTema />);
  expect(screen.getByRole('button', { name: 'Sistema' }).getAttribute('aria-pressed')).toBe('true');

  fireEvent.click(screen.getByRole('button', { name: 'Oscuro' }));

  expect(document.documentElement.dataset.tema).toBe('oscuro');
  expect(localStorage.getItem('tema')).toBe('oscuro');
});
```

- [ ] **Step 3: Comprobar que falla**

Run: `npm test`
Expected: no se puede resolver `./ControlTema`.

- [ ] **Step 4: Implementar tema y estilos**

En `index.css`, usar los valores y la tipografía aprobados en la tarea 7; los de abajo son los provisionales.

`web/src/index.css`:

```css
@import 'tailwindcss';

/* Valores provisionales: el prototipo aprobado fija los definitivos. */
:root {
  color-scheme: light;
  --fondo: #fafafa;
  --superficie: #ffffff;
  --texto: #171717;
  --suave: #525252;
  --borde: #d4d4d4;
  --acento: #1d4ed8;
  --sobre-acento: #ffffff;
  --bien: #166534;
  --alerta: #92400e;
  --peligro: #b91c1c;
}

:root[data-tema='oscuro'] {
  color-scheme: dark;
  --fondo: #0a0a0a;
  --superficie: #171717;
  --texto: #f5f5f5;
  --suave: #a3a3a3;
  --borde: #404040;
  --acento: #93c5fd;
  --sobre-acento: #0a0a0a;
  --bien: #86efac;
  --alerta: #fcd34d;
  --peligro: #fca5a5;
}

@theme inline {
  --color-fondo: var(--fondo);
  --color-superficie: var(--superficie);
  --color-texto: var(--texto);
  --color-suave: var(--suave);
  --color-borde: var(--borde);
  --color-acento: var(--acento);
  --color-sobre-acento: var(--sobre-acento);
  --color-bien: var(--bien);
  --color-alerta: var(--alerta);
  --color-peligro: var(--peligro);
}

body {
  background: var(--fondo);
  color: var(--texto);
}

@utility boton {
  @apply inline-flex min-h-11 items-center justify-center gap-2 rounded-lg border border-borde bg-superficie px-4 font-medium disabled:opacity-60;
}

@utility boton-principal {
  @apply boton border-acento bg-acento text-sobre-acento;
}

@utility campo {
  @apply min-h-11 w-full rounded-lg border border-borde bg-superficie px-3;
}
```

`web/src/tema/tema.ts`:

```ts
export type Tema = 'sistema' | 'claro' | 'oscuro';

const CLAVE = 'tema';

export function leerTema(): Tema {
  const guardado = localStorage.getItem(CLAVE);
  return guardado === 'claro' || guardado === 'oscuro' ? guardado : 'sistema';
}

export function guardarTema(tema: Tema): void {
  localStorage.setItem(CLAVE, tema);
  aplicarTema(tema);
}

export function aplicarTema(tema: Tema): void {
  const prefiereOscuro = window.matchMedia?.('(prefers-color-scheme: dark)').matches ?? false;
  const oscuro = tema === 'oscuro' || (tema === 'sistema' && prefiereOscuro);
  document.documentElement.dataset.tema = oscuro ? 'oscuro' : 'claro';
}
```

`web/src/tema/ControlTema.tsx`:

```tsx
import { Monitor, Moon, Sun } from 'lucide-react';
import { useEffect, useState } from 'react';
import { aplicarTema, guardarTema, leerTema, type Tema } from './tema';

const OPCIONES = [
  { tema: 'claro', nombre: 'Claro', Icono: Sun },
  { tema: 'oscuro', nombre: 'Oscuro', Icono: Moon },
  { tema: 'sistema', nombre: 'Sistema', Icono: Monitor },
] as const;

export function ControlTema() {
  const [elegido, setElegido] = useState<Tema>(leerTema);

  useEffect(() => {
    aplicarTema(elegido);
    const consulta = window.matchMedia?.('(prefers-color-scheme: dark)');
    const seguir = () => aplicarTema(elegido);
    consulta?.addEventListener('change', seguir);
    return () => consulta?.removeEventListener('change', seguir);
  }, [elegido]);

  return (
    <div role="group" aria-label="Tema" className="flex gap-1">
      {OPCIONES.map(({ tema, nombre, Icono }) => (
        <button
          key={tema}
          type="button"
          aria-label={nombre}
          aria-pressed={elegido === tema}
          className="boton min-w-11 px-0 aria-pressed:border-acento aria-pressed:text-acento"
          onClick={() => {
            guardarTema(tema);
            setElegido(tema);
          }}
        >
          <Icono aria-hidden size={18} />
        </button>
      ))}
    </div>
  );
}
```

- [ ] **Step 5: Sesión, cliente de la API y estados comunes**

Estas piezas se prueban desde las pantallas de la tarea 9.

`web/src/sesion/auth.ts`:

```ts
/** Puerto de identidad. La web no depende de Firebase fuera de `firebase.ts`. */
export interface UsuarioSesion {
  correo: string;
  verificado: boolean;
}

export interface Auth {
  observar(alCambiar: (usuario: UsuarioSesion | null) => void): () => void;
  entrarConGoogle(): Promise<void>;
  entrarConCorreo(correo: string, clave: string): Promise<void>;
  crearCuenta(correo: string, clave: string): Promise<void>;
  recuperarClave(correo: string): Promise<void>;
  reenviarVerificacion(): Promise<void>;
  /** Vuelve a leer la cuenta para saber si ya se verificó el correo. */
  actualizar(): Promise<void>;
  token(): Promise<string>;
  salir(): Promise<void>;
}
```

`web/src/sesion/firebase.ts`:

```ts
import { initializeApp } from 'firebase/app';
import {
  createUserWithEmailAndPassword,
  getAuth,
  GoogleAuthProvider,
  onAuthStateChanged,
  sendEmailVerification,
  sendPasswordResetEmail,
  signInWithEmailAndPassword,
  signInWithPopup,
  signOut,
} from 'firebase/auth';
import type { Auth, UsuarioSesion } from './auth';

export function crearAuthFirebase(): Auth {
  const auth = getAuth(
    initializeApp({
      apiKey: import.meta.env.VITE_FIREBASE_API_KEY,
      authDomain: import.meta.env.VITE_FIREBASE_AUTH_DOMAIN,
      projectId: import.meta.env.VITE_FIREBASE_PROJECT_ID,
      appId: import.meta.env.VITE_FIREBASE_APP_ID,
    }),
  );
  auth.languageCode = 'es';
  const oyentes = new Set<(usuario: UsuarioSesion | null) => void>();
  const actual = (): UsuarioSesion | null =>
    auth.currentUser && {
      correo: auth.currentUser.email ?? '',
      verificado: auth.currentUser.emailVerified,
    };
  const avisar = () => oyentes.forEach((oyente) => oyente(actual()));
  const conUsuario = () => {
    if (!auth.currentUser) throw new Error('sin sesión');
    return auth.currentUser;
  };

  return {
    observar(alCambiar) {
      oyentes.add(alCambiar);
      const dejar = onAuthStateChanged(auth, () => alCambiar(actual()));
      return () => {
        oyentes.delete(alCambiar);
        dejar();
      };
    },
    async entrarConGoogle() {
      await signInWithPopup(auth, new GoogleAuthProvider());
    },
    async entrarConCorreo(correo, clave) {
      await signInWithEmailAndPassword(auth, correo, clave);
    },
    async crearCuenta(correo, clave) {
      const { user } = await createUserWithEmailAndPassword(auth, correo, clave);
      await sendEmailVerification(user);
    },
    async recuperarClave(correo) {
      await sendPasswordResetEmail(auth, correo);
    },
    async reenviarVerificacion() {
      await sendEmailVerification(conUsuario());
    },
    async actualizar() {
      await conUsuario().reload();
      // El token anterior todavía dice que el correo no está verificado.
      await conUsuario().getIdToken(true);
      avisar();
    },
    token: () => conUsuario().getIdToken(),
    salir: () => signOut(auth),
  };
}
```

`web/src/sesion/contexto.tsx`:

```tsx
import { createContext, useContext, useEffect, useState, type ReactNode } from 'react';
import type { Auth, UsuarioSesion } from './auth';

interface Sesion {
  auth: Auth;
  /** `undefined` mientras se comprueba; `null` sin sesión. */
  usuario: UsuarioSesion | null | undefined;
}

const Contexto = createContext<Sesion | null>(null);

export function ProveedorSesion({ auth, children }: { auth: Auth; children: ReactNode }) {
  const [usuario, setUsuario] = useState<UsuarioSesion | null>();
  useEffect(() => auth.observar(setUsuario), [auth]);
  return <Contexto value={{ auth, usuario }}>{children}</Contexto>;
}

export function useSesion(): Sesion {
  const sesion = useContext(Contexto);
  if (!sesion) throw new Error('falta ProveedorSesion');
  return sesion;
}
```

`web/src/api/tipos.ts`:

```ts
export type Rol = 'dueno' | 'barbero';
export type Estado = 'al_dia' | 'en_gracia' | 'vencida' | 'suspendida';

export interface BarberiaResumen {
  id: string;
  slug: string;
  nombre: string;
  rol: Rol;
}

export interface Yo {
  correo: string;
  es_superadmin: boolean;
  barberias: BarberiaResumen[];
}

export interface PanelBarberia extends BarberiaResumen {
  estado: Estado;
}
```

`web/src/api/cliente.ts`:

```ts
export class ErrorApi extends Error {
  readonly codigo: string;

  constructor(codigo: string) {
    super(codigo);
    this.codigo = codigo;
  }
}

export async function pedir<T>(ruta: string, token: string): Promise<T> {
  const respuesta = await fetch(`/v1${ruta}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!respuesta.ok) {
    const problema = (await respuesta.json().catch(() => ({}))) as { codigo?: string };
    throw new ErrorApi(problema.codigo ?? 'no_disponible');
  }
  return (await respuesta.json()) as T;
}
```

`web/src/api/useRecurso.ts`:

```ts
import { useCallback, useEffect, useState } from 'react';
import { useSesion } from '../sesion/contexto';
import { ErrorApi, pedir } from './cliente';

export type Recurso<T> =
  | { estado: 'cargando' }
  | { estado: 'error'; codigo: string }
  | { estado: 'listo'; datos: T };

export function useRecurso<T>(ruta: string): [Recurso<T>, () => void] {
  const { auth } = useSesion();
  const [recurso, setRecurso] = useState<Recurso<T>>({ estado: 'cargando' });
  const [intento, setIntento] = useState(0);

  useEffect(() => {
    let vigente = true;
    auth
      .token()
      .then((token) => pedir<T>(ruta, token))
      .then(
        (datos) => vigente && setRecurso({ estado: 'listo', datos }),
        (error: unknown) =>
          vigente &&
          setRecurso({
            estado: 'error',
            codigo: error instanceof ErrorApi ? error.codigo : 'sin_conexion',
          }),
      );
    return () => {
      vigente = false;
    };
  }, [auth, ruta, intento]);

  const reintentar = useCallback(() => {
    setRecurso({ estado: 'cargando' });
    setIntento((n) => n + 1);
  }, []);

  return [recurso, reintentar];
}
```

`web/src/componentes/Estados.tsx`:

```tsx
import { CircleAlert, Lock, WifiOff } from 'lucide-react';
import { useSyncExternalStore, type ReactNode } from 'react';

export function Cargando() {
  return (
    <div role="status" aria-label="Cargando" className="animate-pulse space-y-3">
      <div className="h-6 w-2/3 rounded bg-borde" />
      <div className="h-16 rounded-lg bg-borde" />
      <div className="h-16 rounded-lg bg-borde" />
    </div>
  );
}

export function Aviso({
  titulo,
  children,
  bloqueado = false,
}: {
  titulo: string;
  children: ReactNode;
  bloqueado?: boolean;
}) {
  const Icono = bloqueado ? Lock : CircleAlert;
  return (
    <section className="space-y-3 rounded-lg border border-borde bg-superficie p-4">
      <h1 className="flex items-center gap-2 text-lg font-semibold">
        <Icono aria-hidden size={20} />
        {titulo}
      </h1>
      {children}
    </section>
  );
}

const MENSAJES: Record<string, [string, string]> = {
  barberia_suspendida: [
    'Barbería suspendida',
    'El acceso está bloqueado. Escribe a parce-flow para reactivarla.',
  ],
  no_encontrada: ['Sin permiso', 'No tienes acceso a esta barbería. Pide una invitación al dueño.'],
  sin_conexion: ['Sin conexión', 'Revisa tu internet y vuelve a intentarlo.'],
};

export function AvisoError({ codigo, reintentar }: { codigo: string; reintentar: () => void }) {
  const [titulo, detalle] = MENSAJES[codigo] ?? [
    'Algo falló',
    'El servicio no está disponible. Intenta de nuevo en un momento.',
  ];
  const bloqueado = codigo === 'barberia_suspendida' || codigo === 'no_encontrada';
  return (
    <Aviso titulo={titulo} bloqueado={bloqueado}>
      <p>{detalle}</p>
      {!bloqueado && (
        <button type="button" className="boton" onClick={reintentar}>
          Reintentar
        </button>
      )}
    </Aviso>
  );
}

function suscribir(alCambiar: () => void) {
  window.addEventListener('online', alCambiar);
  window.addEventListener('offline', alCambiar);
  return () => {
    window.removeEventListener('online', alCambiar);
    window.removeEventListener('offline', alCambiar);
  };
}

export function AvisoSinConexion() {
  const conectado = useSyncExternalStore(suscribir, () => navigator.onLine);
  if (conectado) return null;
  return (
    <p role="status" className="flex items-center gap-2 bg-superficie p-3 text-alerta">
      <WifiOff aria-hidden size={18} />
      Sin conexión. Lo que escribiste se conserva.
    </p>
  );
}
```

- [ ] **Step 6: Verificar y confirmar**

Run: `npm test && npm run lint && npm run build`
Expected: 2 pruebas pasan (la nueva y la de `App`), lint limpio y `dist/` creada.

```bash
git add web
git commit -m "feat: agregar tema, sesion y cliente de la API en la web" -m "Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>"
```


---

### Task 9: Pantallas de acceso y panel

**Files:**
- Create: `web/src/features/{acceso,panel}/`
- Modify: `web/src/App.tsx`, `web/src/main.tsx`
- Delete: `web/src/App.test.tsx`

**Interfaces:**
- Consumes: Todo lo de la tarea 8.
- Produces: Rutas `/entrar`, `/`, `/b/:slug/panel`, `/admin` (aviso provisional).

- [ ] **Step 1: Ayudas de prueba y pruebas que fallan**

Borrar `web/src/App.test.tsx`.

`web/src/pruebas/montar.tsx`:

```tsx
import { render } from '@testing-library/react';
import { MemoryRouter } from 'react-router';
import { vi } from 'vitest';
import { Rutas } from '../App';
import type { Auth, UsuarioSesion } from '../sesion/auth';
import { ProveedorSesion } from '../sesion/contexto';

export const ANA: UsuarioSesion = { correo: 'ana@correo.com', verificado: true };

export function authFalsa(usuario: UsuarioSesion | null): Auth {
  return {
    observar: (alCambiar) => {
      alCambiar(usuario);
      return () => {};
    },
    entrarConGoogle: vi.fn(async () => {}),
    entrarConCorreo: vi.fn(async () => {}),
    crearCuenta: vi.fn(async () => {}),
    recuperarClave: vi.fn(async () => {}),
    reenviarVerificacion: vi.fn(async () => {}),
    actualizar: vi.fn(async () => {}),
    token: vi.fn(async () => 'token'),
    salir: vi.fn(async () => {}),
  };
}

export function montar(ruta: string, auth: Auth) {
  return render(
    <ProveedorSesion auth={auth}>
      <MemoryRouter initialEntries={[ruta]}>
        <Rutas />
      </MemoryRouter>
    </ProveedorSesion>,
  );
}

/** Responde cada ruta de la API con un cuerpo y un código HTTP. */
export function apiFalsa(respuestas: Record<string, [number, unknown]>) {
  const fetchFalso = vi.fn(async (url: string) => {
    const [estado, cuerpo] = respuestas[url] ?? [404, { codigo: 'no_encontrada' }];
    return new Response(JSON.stringify(cuerpo), { status: estado });
  });
  vi.stubGlobal('fetch', fetchFalso);
  return fetchFalso;
}
```

`web/src/features/acceso/Entrar.test.tsx`:

```tsx
import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import { authFalsa, montar } from '../../pruebas/montar';

function escribir(etiqueta: string, valor: string) {
  fireEvent.change(screen.getByLabelText(etiqueta), { target: { value: valor } });
}

test('entra con correo y explica una contraseña errada', async () => {
  const auth = authFalsa(null);
  auth.entrarConCorreo = vi.fn(async () => {
    throw { code: 'auth/invalid-credential' };
  });
  montar('/entrar', auth);

  escribir('Correo', 'ana@correo.com');
  escribir('Contraseña', 'secreta1');
  fireEvent.click(screen.getByRole('button', { name: 'Entrar' }));

  await screen.findByText('Correo o contraseña incorrectos.');
  expect(auth.entrarConCorreo).toHaveBeenCalledWith('ana@correo.com', 'secreta1');
});

test('crea la cuenta y recupera la contraseña', async () => {
  const auth = authFalsa(null);
  montar('/entrar', auth);

  fireEvent.click(screen.getByRole('button', { name: 'Crear cuenta' }));
  escribir('Correo', 'ana@correo.com');
  escribir('Contraseña', 'secreta1');
  fireEvent.click(screen.getByRole('button', { name: 'Crear cuenta' }));
  await waitFor(() => expect(auth.crearCuenta).toHaveBeenCalled());

  fireEvent.click(screen.getByRole('button', { name: 'Recuperar contraseña' }));
  fireEvent.click(screen.getByRole('button', { name: 'Enviar enlace' }));
  await screen.findByText('Si el correo tiene cuenta, te llegará un enlace.');
  expect(auth.recuperarClave).toHaveBeenCalledWith('ana@correo.com');
});

test('pide verificar el correo antes de seguir', () => {
  montar('/', authFalsa({ correo: 'ana@correo.com', verificado: false }));

  expect(screen.getByRole('heading', { name: 'Verifica tu correo' })).toBeTruthy();
});
```

`web/src/features/panel/Panel.test.tsx`:

```tsx
import { fireEvent, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const CORTE = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const OTRA = { id: '2', slug: 'la-45', nombre: 'La 45', rol: 'barbero' };

function yo(barberias: unknown[], es_superadmin = false): [number, unknown] {
  return [200, { correo: ANA.correo, es_superadmin, barberias }];
}

test('con una barbería entra directo a su panel y muestra el estado', async () => {
  apiFalsa({
    '/v1/yo': yo([CORTE]),
    '/v1/barberias/1': [200, { ...CORTE, estado: 'en_gracia' }],
  });
  montar('/', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'El Corte' });
  expect(screen.getByText('En gracia')).toBeTruthy();
});

test('con varias barberías deja elegir', async () => {
  apiFalsa({ '/v1/yo': yo([CORTE, OTRA]) });
  montar('/', authFalsa(ANA));

  await screen.findByRole('link', { name: 'La 45' });
});

test('sin barberías muestra sin permiso y el superadmin va a administración', async () => {
  apiFalsa({ '/v1/yo': yo([]) });
  const vista = montar('/', authFalsa(ANA));
  await screen.findByRole('heading', { name: 'Sin permiso' });
  vista.unmount();

  apiFalsa({ '/v1/yo': yo([], true) });
  montar('/', authFalsa(ANA));
  await screen.findByRole('heading', { name: 'Administración' });
});

test('una barbería suspendida no ofrece reintentar', async () => {
  apiFalsa({
    '/v1/yo': yo([CORTE]),
    '/v1/barberias/1': [403, { codigo: 'barberia_suspendida' }],
  });
  montar('/b/el-corte/panel', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Barbería suspendida' });
  expect(screen.queryByRole('button', { name: 'Reintentar' })).toBeNull();
});

test('si el servicio falla permite reintentar', async () => {
  apiFalsa({ '/v1/yo': [503, { codigo: 'no_disponible' }] });
  montar('/', authFalsa(ANA));
  await screen.findByRole('heading', { name: 'Algo falló' });

  apiFalsa({ '/v1/yo': yo([CORTE, OTRA]) });
  fireEvent.click(screen.getByRole('button', { name: 'Reintentar' }));

  await screen.findByRole('link', { name: 'El Corte' });
});

test('sin sesión manda a entrar', () => {
  montar('/b/el-corte/panel', authFalsa(null));

  expect(screen.getByRole('heading', { name: 'Entrar' })).toBeTruthy();
});
```

- [ ] **Step 2: Comprobar que fallan**

Run: `npm test`
Expected: no se puede importar `Rutas` de `../App`.

- [ ] **Step 3: Implementar las pantallas**

Aplicar la disposición aprobada en la tarea 7 sin cambiar textos, roles ni etiquetas, que las pruebas usan.

`web/src/features/acceso/Entrar.tsx`:

```tsx
import { LogIn, MailCheck } from 'lucide-react';
import { useState, type FormEvent } from 'react';
import { Navigate } from 'react-router';
import { Aviso, Cargando } from '../../componentes/Estados';
import { useSesion } from '../../sesion/contexto';

type Modo = 'entrar' | 'crear' | 'recuperar';

const TITULOS: Record<Modo, string> = {
  entrar: 'Entrar',
  crear: 'Crear cuenta',
  recuperar: 'Recuperar contraseña',
};

const ERRORES: Record<string, string> = {
  'auth/invalid-credential': 'Correo o contraseña incorrectos.',
  'auth/email-already-in-use': 'Ese correo ya tiene cuenta. Entra o recupera la contraseña.',
  'auth/weak-password': 'La contraseña debe tener al menos 6 caracteres.',
  'auth/invalid-email': 'Ese correo no es válido.',
  'auth/too-many-requests': 'Demasiados intentos. Espera un momento.',
  'auth/network-request-failed': 'Sin conexión. Vuelve a intentarlo.',
};

function mensajeDe(error: unknown): string {
  const codigo = (error as { code?: string }).code ?? '';
  return ERRORES[codigo] ?? 'No se pudo completar. Intenta de nuevo.';
}

export function Entrar() {
  const { auth, usuario } = useSesion();
  const [modo, setModo] = useState<Modo>('entrar');
  const [correo, setCorreo] = useState('');
  const [clave, setClave] = useState('');
  const [mensaje, setMensaje] = useState('');
  const [ocupado, setOcupado] = useState(false);

  async function intentar(accion: () => Promise<void>, exito = '') {
    setOcupado(true);
    setMensaje('');
    try {
      await accion();
      setMensaje(exito);
    } catch (error) {
      setMensaje(mensajeDe(error));
    } finally {
      setOcupado(false);
    }
  }

  function enviar(evento: FormEvent) {
    evento.preventDefault();
    if (modo === 'recuperar') {
      void intentar(
        () => auth.recuperarClave(correo),
        'Si el correo tiene cuenta, te llegará un enlace.',
      );
    } else if (modo === 'crear') {
      void intentar(() => auth.crearCuenta(correo, clave));
    } else {
      void intentar(() => auth.entrarConCorreo(correo, clave));
    }
  }

  if (usuario === undefined) return <Cargando />;
  if (usuario?.verificado) return <Navigate to="/" replace />;
  if (usuario) {
    return (
      <Aviso titulo="Verifica tu correo">
        <p className="flex gap-2">
          <MailCheck aria-hidden size={20} />
          Te enviamos un enlace a {usuario.correo}.
        </p>
        <div className="flex flex-wrap gap-2">
          <button
            type="button"
            className="boton-principal"
            disabled={ocupado}
            onClick={() =>
              void intentar(() => auth.actualizar(), 'Todavía no aparece verificado.')
            }
          >
            Ya lo verifiqué
          </button>
          <button
            type="button"
            className="boton"
            disabled={ocupado}
            onClick={() => void intentar(() => auth.reenviarVerificacion(), 'Enlace enviado.')}
          >
            Reenviar
          </button>
          <button type="button" className="boton" onClick={() => void auth.salir()}>
            Usar otro correo
          </button>
        </div>
        <p role="alert">{mensaje}</p>
      </Aviso>
    );
  }

  return (
    <section className="space-y-4">
      <h1 className="text-2xl font-semibold">{TITULOS[modo]}</h1>
      {modo !== 'recuperar' && (
        <button
          type="button"
          className="boton w-full"
          disabled={ocupado}
          onClick={() => void intentar(() => auth.entrarConGoogle())}
        >
          <LogIn aria-hidden size={18} />
          Continuar con Google
        </button>
      )}
      <form className="space-y-3" onSubmit={enviar}>
        <label className="block space-y-1">
          <span>Correo</span>
          <input
            className="campo"
            type="email"
            autoComplete="email"
            required
            value={correo}
            onChange={(e) => setCorreo(e.target.value)}
          />
        </label>
        {modo !== 'recuperar' && (
          <label className="block space-y-1">
            <span>Contraseña</span>
            <input
              className="campo"
              type="password"
              autoComplete={modo === 'crear' ? 'new-password' : 'current-password'}
              required
              minLength={6}
              value={clave}
              onChange={(e) => setClave(e.target.value)}
            />
          </label>
        )}
        <button type="submit" className="boton-principal w-full" disabled={ocupado}>
          {modo === 'recuperar' ? 'Enviar enlace' : TITULOS[modo]}
        </button>
      </form>
      <p role="alert">{mensaje}</p>
      <div className="flex flex-wrap gap-2">
        {(Object.keys(TITULOS) as Modo[])
          .filter((otro) => otro !== modo)
          .map((otro) => (
            <button
              key={otro}
              type="button"
              className="min-h-11 text-acento underline"
              onClick={() => {
                setModo(otro);
                setMensaje('');
              }}
            >
              {otro === 'entrar' ? 'Ya tengo cuenta' : TITULOS[otro]}
            </button>
          ))}
      </div>
    </section>
  );
}
```

`web/src/features/panel/Protegida.tsx`:

```tsx
import { LogOut } from 'lucide-react';
import type { ReactNode } from 'react';
import { Navigate } from 'react-router';
import { Cargando } from '../../componentes/Estados';
import { useSesion } from '../../sesion/contexto';

export function Protegida({ children }: { children: ReactNode }) {
  const { auth, usuario } = useSesion();
  if (usuario === undefined) return <Cargando />;
  if (!usuario?.verificado) return <Navigate to="/entrar" replace />;
  return (
    <>
      {children}
      <button type="button" className="boton mt-6" onClick={() => void auth.salir()}>
        <LogOut aria-hidden size={18} />
        Salir
      </button>
    </>
  );
}
```

`web/src/features/panel/Inicio.tsx`:

```tsx
import { Link, Navigate } from 'react-router';
import type { Yo } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { Aviso, AvisoError, Cargando } from '../../componentes/Estados';

/** Decide a dónde va cada persona después de entrar. */
export function Inicio() {
  const [yo, reintentar] = useRecurso<Yo>('/yo');
  if (yo.estado === 'cargando') return <Cargando />;
  if (yo.estado === 'error') return <AvisoError codigo={yo.codigo} reintentar={reintentar} />;

  const { es_superadmin, barberias, correo } = yo.datos;
  if (es_superadmin) return <Navigate to="/admin" replace />;
  if (barberias.length === 0) {
    return (
      <Aviso titulo="Sin permiso" bloqueado>
        <p>
          {correo} no tiene acceso a ninguna barbería. Pide una invitación al dueño o entra con
          otro correo.
        </p>
      </Aviso>
    );
  }
  if (barberias.length === 1) {
    return <Navigate to={`/b/${barberias[0].slug}/panel`} replace />;
  }
  return (
    <section className="space-y-3">
      <h1 className="text-2xl font-semibold">Elige una barbería</h1>
      {barberias.map((b) => (
        <Link key={b.id} className="boton w-full" to={`/b/${b.slug}/panel`}>
          {b.nombre}
        </Link>
      ))}
    </section>
  );
}
```

`web/src/features/panel/Panel.tsx`:

```tsx
import { CircleCheck, CircleX, Clock, TriangleAlert } from 'lucide-react';
import { useParams } from 'react-router';
import type { Estado, PanelBarberia, Yo } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';

const ESTADOS = {
  al_dia: { texto: 'Al día', Icono: CircleCheck, color: 'text-bien' },
  en_gracia: { texto: 'En gracia', Icono: Clock, color: 'text-alerta' },
  vencida: { texto: 'Vencida', Icono: TriangleAlert, color: 'text-peligro' },
  suspendida: { texto: 'Suspendida', Icono: CircleX, color: 'text-peligro' },
};

function Insignia({ estado }: { estado: Estado }) {
  const { texto, Icono, color } = ESTADOS[estado];
  return (
    <span
      className={`inline-flex items-center gap-1 rounded-full border border-borde px-3 py-1 text-sm ${color}`}
    >
      <Icono aria-hidden size={16} />
      {texto}
    </span>
  );
}

export function Panel() {
  const { slug } = useParams();
  const [yo, reintentar] = useRecurso<Yo>('/yo');
  if (yo.estado === 'cargando') return <Cargando />;
  if (yo.estado === 'error') return <AvisoError codigo={yo.codigo} reintentar={reintentar} />;
  const barberia = yo.datos.barberias.find((b) => b.slug === slug);
  if (!barberia) return <AvisoError codigo="no_encontrada" reintentar={reintentar} />;
  return <Detalle key={barberia.id} id={barberia.id} />;
}

function Detalle({ id }: { id: string }) {
  const [panel, reintentar] = useRecurso<PanelBarberia>(`/barberias/${id}`);
  if (panel.estado === 'cargando') return <Cargando />;
  if (panel.estado === 'error') {
    return <AvisoError codigo={panel.codigo} reintentar={reintentar} />;
  }
  const { nombre, rol, estado } = panel.datos;
  return (
    <section className="space-y-3">
      <h1 className="text-2xl font-semibold">{nombre}</h1>
      <p className="text-suave">{rol === 'dueno' ? 'Dueño' : 'Barbero'}</p>
      <Insignia estado={estado} />
      <p>La agenda llega pronto.</p>
    </section>
  );
}
```

`web/src/App.tsx`:

```tsx
import { BrowserRouter, Navigate, Route, Routes } from 'react-router';
import { Aviso, AvisoSinConexion } from './componentes/Estados';
import { Entrar } from './features/acceso/Entrar';
import { Inicio } from './features/panel/Inicio';
import { Panel } from './features/panel/Panel';
import { Protegida } from './features/panel/Protegida';
import type { Auth } from './sesion/auth';
import { ProveedorSesion } from './sesion/contexto';
import { ControlTema } from './tema/ControlTema';

export function Rutas() {
  return (
    <>
      <AvisoSinConexion />
      <header className="mx-auto flex max-w-md items-center justify-between p-4">
        <span className="font-semibold">parce-flow</span>
        <ControlTema />
      </header>
      <main className="mx-auto max-w-md px-4 pb-8">
        <Routes>
          <Route path="/entrar" element={<Entrar />} />
          <Route
            path="/"
            element={
              <Protegida>
                <Inicio />
              </Protegida>
            }
          />
          <Route
            path="/b/:slug/panel"
            element={
              <Protegida>
                <Panel />
              </Protegida>
            }
          />
          <Route
            path="/admin"
            element={
              <Protegida>
                <Aviso titulo="Administración">
                  <p>El alta de barberías llega en la siguiente entrega.</p>
                </Aviso>
              </Protegida>
            }
          />
          <Route path="*" element={<Navigate to="/" replace />} />
        </Routes>
      </main>
    </>
  );
}

export function App({ auth }: { auth: Auth }) {
  return (
    <ProveedorSesion auth={auth}>
      <BrowserRouter>
        <Rutas />
      </BrowserRouter>
    </ProveedorSesion>
  );
}
```

`web/src/main.tsx`:

```tsx
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './App';
import './index.css';
import { crearAuthFirebase } from './sesion/firebase';

createRoot(document.getElementById('raiz')!).render(
  <StrictMode>
    <App auth={crearAuthFirebase()} />
  </StrictMode>,
);
```

- [ ] **Step 4: Verificar**

Run: `npm test && npm run lint && npm run build && npm audit --audit-level=high`
Expected: 10 pruebas pasan, lint limpio, `dist/` creada y 0 vulnerabilidades.

- [ ] **Step 5: Confirmar**

```bash
git add web
git commit -m "feat: agregar inicio de sesion y panel por rol" -m "Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>"
```


---

### Task 10: Recorrido completo y entrega

**Files:**
- Modify: `README.md`

**Interfaces:**
- Consumes: Todo lo anterior.
- Produces: La historia 2 lista para pull request.

- [ ] **Step 1: Crear una barbería de prueba**

El alta por pantalla llega en la historia 3. Guardar como `$env:TEMP\barberia.sql`, con un correo propio distinto del superadministrador, y ejecutar con `psql -U parce_owner -d parce_dev -f`:

```sql
INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
VALUES ('el-corte', 'El Corte', 'America/Bogota', 'COP', current_date + 7);
INSERT INTO membresia (barberia_id, correo, rol)
SELECT id, 'tu-segundo-correo@ejemplo.com', 'dueno' FROM barberia WHERE slug = 'el-corte';
```

- [ ] **Step 2: Recorrido a mano con Firebase real**

Con `web/.env.local` completo, `cargo run -p api` y `npm run dev`, comprobar:

1. Entrar con Google como superadministrador lleva a `/admin`.
2. Crear cuenta con el correo del dueño pide verificarlo; tras verificar, «Ya lo verifiqué» lleva a `/b/el-corte/panel` con «Al día».
3. Un correo sin invitación ve «Sin permiso».
4. Con `UPDATE barberia SET paga_hasta = current_date - 9` el panel muestra «Vencida»; con `SET suspendida_en = now()`, «Barbería suspendida».
5. El tema elegido se conserva al recargar, y todo se ve bien a 360 px y navegando con teclado.

Expected: los cinco puntos se cumplen.

- [ ] **Step 3: Documentar**

En `README.md`, reemplazar la sección «Cómo ejecutar» por:

````markdown
## Cómo ejecutar

Requisitos: Rust (rustup), Node 24, PostgreSQL 18, `sqlx-cli` y un proyecto de Firebase de desarrollo.

1. Copiar `backend/.env.example` a `backend/.env` y `web/.env.example` a `web/.env.local`, y completar los datos de Firebase.
2. En `backend/`: `psql -U postgres -f scripts/crear_base.sql` y `sqlx migrate run`.
3. `cargo run -p api --bin parce -- admin agregar tu@correo.com`
4. `cargo run -p api` en `backend/` y `npm ci && npm run dev` en `web/`: la web queda en http://localhost:5173.
````

- [ ] **Step 4: Subir y comprobar el CI**

```bash
git add README.md
git commit -m "docs: explicar como ejecutar con base de datos y Firebase" -m "Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>"
```
```bash
git push -u origin feature/identidad-roles
```

Expected: `backend`, `web` y `secretos` en verde en la pestaña Actions.

- [ ] **Step 5: Entregar**

Dar al usuario el enlace: `https://github.com/Medina07P/parce-flow-app/compare/develop...feature/identidad-roles`

