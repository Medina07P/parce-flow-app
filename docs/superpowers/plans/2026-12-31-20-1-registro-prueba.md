# Registro, prueba y «Pedir premium» (tanda 1): Plan de implementación

> **Para quien ejecute:** sub-skill requerida: superpowers:executing-plans (en la sesión) o
> superpowers:subagent-driven-development. Los pasos usan casillas `- [ ]`.

**Objetivo:** un dueño crea su barbería sin invitación, la prueba 7 días y desde el panel pide el
plan pago.

**Arquitectura:** la base crea la barbería con funciones `SECURITY DEFINER` (no se abren las
políticas de inserción). Un caso de uso `Registro` valida y llama esas funciones. `en_prueba` entra
en el cálculo del estado, que sigue en el dominio. La web suma `/crear` y un aviso de prueba en el
panel.

**Tecnologías:** Rust (axum, sqlx, utoipa), PostgreSQL con RLS, React, Vitest.

**Spec:** `docs/superpowers/specs/2026-12-31-20-registro-prueba-design.md`, §3 a §5 y §7 a §10.
La tanda 2 (§6 y §11) tiene su propio plan.

## Reglas para todas las tareas

- La prueba dura 7 días contando el del registro (`paga_hasta` = hoy + 6) y **no tiene gracia**.
- Los 5 días de gracia siguen para quien ya pagó. Las barberías existentes quedan `en_prueba = false`.
- Zona `America/Bogota` y moneda `COP` al registrarse.
- Celular del dueño: 10 dígitos que empiezan por 3.
- Versión de términos y política: `2026-12-31.2`.
- WhatsApp de parce-flow: `573014518350`.
- Interfaz en español, de tú; iconos `lucide-react`, sin emojis; controles de 44 px.
- Usar las skills `frontend-design` e `impeccable` en las tareas 6 y 7.
- Commits locales; **sin push ni PR**. Cada commit termina con
  `Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>`.
- No incluir `.gitignore` ni `backend/.sqlx/`. Sin Prettier.
- Compilar Rust con `CARGO_TARGET_DIR=target/otra`. Base local en el puerto 5433. Las consultas
  `sqlx::query!` se comprueban contra esa base: después de una migración, `sqlx migrate run`.

---

### Task 1: Base de datos

**Files:**
- Create: `backend/migrations/0020_registro.sql`
- Test: `backend/crates/infrastructure/tests/esquema_registro.rs`

**Produces:** columnas `barberia.en_prueba`, `pidio_premium_en`, `celular_contacto`; tabla
`aceptacion`; funciones `enlace_libre(text) → boolean`,
`registrar_barberia(uid, persona, slug, nombre, celular, barbero, version, hasta) →
(resultado text, barberia uuid)` con resultado `creada` | `enlace_ocupado` | `prueba_usada`, y
`pedir_premium(uuid) → boolean`.

- [ ] **Step 1: prueba que falla.**

```rust
//! Registro propio (spec 20): solo a nombre del correo del contexto y una vez.

use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{Connection, PgConnection};

const REGISTRAR: &str = "SELECT resultado FROM registrar_barberia(
    'uid', 'Ana', $1, 'El Corte', $2, $3, '2026-12-31.2', current_date + 6)";

async fn registrar(api: &mut PgConnection, correo: &str, slug: &str, celular: &str) -> String {
    let mut tx = api.begin().await.unwrap();
    sqlx::query("SELECT set_config('app.correo', $1, true)")
        .bind(correo)
        .execute(&mut *tx)
        .await
        .unwrap();
    let resultado: String = sqlx::query_scalar(REGISTRAR)
        .bind(slug)
        .bind(celular)
        .bind(Some("Ana"))
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    if resultado == "creada" {
        tx.commit().await.unwrap();
    }
    resultado
}

async fn api(opciones: PgConnectOptions) -> PgConnection {
    PgConnection::connect_with(&opciones.username("parce_app").password("parce_app_local"))
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn crea_una_sola_vez_por_correo_celular_y_enlace(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let mut api = api(opciones).await;

    assert_eq!(registrar(&mut api, "a@b.co", "el-corte", "3001112233").await, "creada");
    assert_eq!(registrar(&mut api, "a@b.co", "otro", "3001112244").await, "prueba_usada");
    assert_eq!(registrar(&mut api, "c@b.co", "otro", "3001112233").await, "prueba_usada");
    assert_eq!(registrar(&mut api, "c@b.co", "el-corte", "3001112244").await, "enlace_ocupado");

    let (en_prueba, duenos, barberos, aceptadas): (bool, i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT en_prueba FROM barberia),
                (SELECT count(*) FROM membresia WHERE rol = 'dueno' AND usuario_id IS NOT NULL),
                (SELECT count(*) FROM barbero WHERE membresia_id IS NOT NULL),
                (SELECT count(*) FROM aceptacion)",
    )
    .fetch_one(&admin)
    .await
    .unwrap();
    assert_eq!((en_prueba, duenos, barberos, aceptadas), (true, 1, 1, 1));
}

#[sqlx::test(migrations = "../../migrations")]
async fn sin_correo_no_crea_y_premium_es_solo_del_dueno(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let mut api = api(opciones).await;
    let sin = sqlx::query(REGISTRAR)
        .bind("el-corte")
        .bind("3001112233")
        .bind(None::<&str>)
        .fetch_all(&mut api)
        .await;
    assert!(sin.is_err());

    registrar(&mut api, "a@b.co", "el-corte", "3001112233").await;
    let (barberia, usuario): (uuid::Uuid, uuid::Uuid) =
        sqlx::query_as("SELECT barberia_id, usuario_id FROM membresia")
            .fetch_one(&admin)
            .await
            .unwrap();
    for (quien, esperado) in [(uuid::Uuid::nil(), false), (usuario, true), (usuario, false)] {
        let mut tx = api.begin().await.unwrap();
        sqlx::query("SELECT set_config('app.usuario_id', $1, true)")
            .bind(quien.to_string())
            .execute(&mut *tx)
            .await
            .unwrap();
        let pedido: bool = sqlx::query_scalar("SELECT pedir_premium($1)")
            .bind(barberia)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        assert_eq!(pedido, esperado);
        tx.commit().await.unwrap();
    }
}
```

- [ ] **Step 2:** `cargo test -p infrastructure --test esquema_registro`. Esperado: falla,
  no existe la función `registrar_barberia`.
- [ ] **Step 3: migración.**

```sql
-- Registro propio, prueba y «Pedir premium» (spec 20).
ALTER TABLE barberia
  ADD COLUMN en_prueba boolean NOT NULL DEFAULT false,
  ADD COLUMN pidio_premium_en timestamptz,
  ADD COLUMN celular_contacto text CHECK (celular_contacto ~ '^3[0-9]{9}$');
CREATE UNIQUE INDEX barberia_celular_contacto ON barberia (celular_contacto)
  WHERE celular_contacto IS NOT NULL;
GRANT SELECT (en_prueba) ON barberia TO parce_publico;
GRANT UPDATE (en_prueba, pidio_premium_en) ON barberia TO parce_app;

-- Prueba de quién aceptó qué versión. Solo la escribe la función de registro.
CREATE TABLE aceptacion (
  id          bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  usuario_id  uuid NOT NULL REFERENCES usuario (id),
  barberia_id uuid NOT NULL REFERENCES barberia (id),
  version     text NOT NULL,
  creada_en   timestamptz NOT NULL DEFAULT now()
);
ALTER TABLE aceptacion ENABLE ROW LEVEL SECURITY;
CREATE POLICY admin_ve ON aceptacion FOR SELECT USING (ctx_superadmin());
GRANT SELECT ON aceptacion TO parce_app;

CREATE FUNCTION enlace_libre(p_slug text) RETURNS boolean
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT NOT EXISTS (SELECT 1 FROM barberia WHERE slug = p_slug)
$$;

-- Quien se registra aún no tiene usuario ni membresía: el correo verificado llega en el
-- contexto. Si no devuelve «creada», quien llama deshace la transacción.
CREATE FUNCTION registrar_barberia(
  p_uid text, p_persona text, p_slug text, p_nombre text, p_celular text,
  p_barbero text, p_version text, p_hasta date
) RETURNS TABLE (resultado text, barberia uuid)
LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE
  v_correo text := ctx_correo();
  v_usuario uuid;
  v_barberia uuid;
  v_sede uuid;
  v_membresia uuid;
  v_regla text;
BEGIN
  IF v_correo IS NULL THEN
    RAISE EXCEPTION 'sin correo en el contexto';
  END IF;
  INSERT INTO usuario AS u (correo, firebase_uid, nombre) VALUES (v_correo, p_uid, p_persona)
    ON CONFLICT (correo) DO UPDATE SET firebase_uid = EXCLUDED.firebase_uid
    RETURNING u.id INTO v_usuario;
  IF EXISTS (SELECT 1 FROM membresia m WHERE m.correo = v_correo)
     OR EXISTS (SELECT 1 FROM aceptacion a WHERE a.usuario_id = v_usuario) THEN
    RETURN QUERY SELECT 'prueba_usada'::text, NULL::uuid;
    RETURN;
  END IF;
  BEGIN
    INSERT INTO barberia AS b
      (slug, nombre, zona_horaria, moneda, paga_hasta, en_prueba, celular_contacto)
    VALUES (p_slug, p_nombre, 'America/Bogota', 'COP', p_hasta, true, p_celular)
    RETURNING b.id INTO v_barberia;
  EXCEPTION WHEN unique_violation THEN
    GET STACKED DIAGNOSTICS v_regla = CONSTRAINT_NAME;
    RETURN QUERY SELECT
      CASE WHEN v_regla = 'barberia_celular_contacto' THEN 'prueba_usada'
           ELSE 'enlace_ocupado' END, NULL::uuid;
    RETURN;
  END;
  INSERT INTO sede AS s (barberia_id, nombre) VALUES (v_barberia, 'Principal')
    RETURNING s.id INTO v_sede;
  INSERT INTO membresia AS m (barberia_id, correo, usuario_id, rol)
    VALUES (v_barberia, v_correo, v_usuario, 'dueno') RETURNING m.id INTO v_membresia;
  IF p_barbero IS NOT NULL THEN
    INSERT INTO barbero (barberia_id, sede_id, membresia_id, nombre, color)
      VALUES (v_barberia, v_sede, v_membresia, p_barbero, 0);
  END IF;
  INSERT INTO aceptacion (usuario_id, barberia_id, version)
    VALUES (v_usuario, v_barberia, p_version);
  INSERT INTO auditoria (barberia_id, usuario_id, accion)
    VALUES (v_barberia, v_usuario, 'barberia_registrada');
  RETURN QUERY SELECT 'creada'::text, v_barberia;
END $$;

-- `false` si no es el dueño o ya la pidió en el último día.
CREATE FUNCTION pedir_premium(p_barberia uuid) RETURNS boolean
LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  UPDATE barberia b SET pidio_premium_en = now()
  WHERE b.id = p_barberia
    AND EXISTS (SELECT 1 FROM membresia m WHERE m.barberia_id = b.id
                AND m.usuario_id = ctx_usuario() AND m.rol = 'dueno')
    AND (b.pidio_premium_en IS NULL OR b.pidio_premium_en < now() - interval '1 day');
  RETURN FOUND;
END $$;

REVOKE ALL ON FUNCTION enlace_libre(text), pedir_premium(uuid),
  registrar_barberia(text, text, text, text, text, text, text, date) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION enlace_libre(text), pedir_premium(uuid),
  registrar_barberia(text, text, text, text, text, text, text, date) TO parce_app;
```

- [ ] **Step 4:** correr la prueba (esperado: 2 pasan) y `sqlx migrate run`.
- [ ] **Step 5:** commit `feat: la base registra barberías sin invitación`.

---

### Task 2: La prueba no tiene gracia

**Files:**
- Modify: `backend/crates/domain/src/estado.rs`, `admin.rs`, `slug.rs`, `catalogo.rs`, `lib.rs`
- Modify: `backend/crates/application/src/puertos.rs`, `puertos_reservas.rs`, `enlace.rs`,
  `identidad.rs`, `admin.rs`, `reservas.rs`
- Modify: `backend/crates/infrastructure/src/postgres.rs`, `postgres/admin.rs`,
  `postgres/publico.rs`, `postgres/enlace.rs`
- Test: los módulos `tests` del dominio y `backend/crates/infrastructure/tests/admin.rs`

**Produces:** `EstadoBarberia::calcular(hoy, paga_hasta, suspendida, en_prueba)`;
`domain::fin_de_prueba(hoy) -> Fecha`; `domain::celular_colombiano(&str) -> Option<String>`;
campo `en_prueba: bool` en `DatosBarberia`, `BarberiaDeUsuario`, `Local` y la cita del enlace.

- [ ] **Step 1: pruebas que fallan.** En `estado.rs`, el ayudante `estado` pasa `false` como
  cuarto argumento y se agrega:

```rust
    #[test]
    fn la_prueba_no_tiene_gracia() {
        let fin = Fecha::desde_dias(20_000);
        let en = |d| EstadoBarberia::calcular(Fecha::desde_dias(20_000 + d), fin, false, true);
        assert_eq!(en(0), EstadoBarberia::AlDia);
        assert_eq!(en(1), EstadoBarberia::Vencida);
    }
```

En `admin.rs`:

```rust
    #[test]
    fn la_prueba_cuenta_el_dia_del_registro() {
        let f = |t| Fecha::desde_iso(t).unwrap();
        assert_eq!(fin_de_prueba(f("2027-01-01")), f("2027-01-07"));
    }
```

En `catalogo.rs`:

```rust
    #[test]
    fn el_celular_del_dueno_es_colombiano() {
        assert_eq!(celular_colombiano(" 300 111-2233 "), Some("3001112233".into()));
        assert_eq!(celular_colombiano("+57 300 111 2233"), Some("3001112233".into()));
        for malo in ["6011112233", "300111223", "30011122334", "abc"] {
            assert_eq!(celular_colombiano(malo), None, "{malo}");
        }
    }
```

En `slug.rs`, sumar `"crear"`, `"privacidad"` y `"terminos"` a la lista de
`rechaza_palabras_reservadas`.

- [ ] **Step 2:** `cargo test -p domain`. Esperado: no compila.
- [ ] **Step 3: dominio.**

```rust
// estado.rs
    pub fn calcular(hoy: Fecha, paga_hasta: Fecha, suspendida: bool, en_prueba: bool) -> Self {
        let atraso = hoy.dias() - paga_hasta.dias();
        if suspendida {
            Self::Suspendida
        } else if atraso <= 0 {
            Self::AlDia
        } else if !en_prueba && atraso <= DIAS_DE_GRACIA {
            Self::EnGracia
        } else {
            Self::Vencida
        }
    }
```

```rust
// admin.rs
/// El día del registro es el primero de la prueba.
pub fn fin_de_prueba(hoy: Fecha) -> Fecha {
    hoy.mas_dias(DIAS_DE_PRUEBA - 1)
}
```

```rust
// catalogo.rs
/// Celular de Colombia: 10 dígitos que empiezan por 3, con o sin +57.
pub fn celular_colombiano(texto: &str) -> Option<String> {
    let digitos: String = texto
        .trim()
        .chars()
        .filter(|c| !matches!(c, ' ' | '-' | '+'))
        .collect();
    let digitos = match digitos.strip_prefix("57") {
        Some(resto) if resto.len() == 10 => resto,
        _ => &digitos,
    };
    (digitos.len() == 10 && digitos.starts_with('3') && digitos.bytes().all(|b| b.is_ascii_digit()))
        .then(|| digitos.to_owned())
}
```

En `slug.rs`, `RESERVADOS` pasa a `[&str; 11]` con `"crear"`, `"privacidad"` y `"terminos"`.
Exportar `fin_de_prueba` y `celular_colombiano` en `lib.rs`.

- [ ] **Step 4: llevar `en_prueba` a quienes calculan el estado.**
  - `DatosBarberia`, `BarberiaDeUsuario`, `Local` y la cita de `enlace.rs`: campo
    `pub en_prueba: bool,` después de `suspendida`.
  - Las cuatro llamadas a `calcular` (`identidad.rs`, `admin.rs`, `reservas.rs`, `enlace.rs`)
    pasan `…, x.en_prueba`.
  - SQL: en `postgres.rs` (`barberia_de`) `b.en_prueba`; en `postgres/admin.rs` (`listar` y
    `ver`) `en_prueba`; en `postgres/publico.rs` (`local`) `en_prueba`; en `postgres/enlace.rs`
    `n.en_prueba`. Cada uno llena el campo con `f.en_prueba`.
  - El superadministrador también crea en prueba y el pago la termina. En `postgres/admin.rs`,
    el `INSERT` de `crear` suma la columna `en_prueba` con `true`, y el `UPDATE` de
    `registrar_pago` queda:

```sql
UPDATE barberia
SET paga_hasta = DATE '1970-01-01' + $2::int, en_prueba = false, pidio_premium_en = NULL
WHERE id = $1
```

  - En `application/src/admin.rs`, el valor por defecto de `paga_hasta` es
    `fin_de_prueba(self.reloj.hoy(&s.zona_horaria))`.
  - Los dobles de `application/tests/*.rs` que construyen esas estructuras suman
    `en_prueba: false`.
- [ ] **Step 5:** en `infrastructure/tests/admin.rs`, después del primer pago de la prueba
  existente, comprobar `assert!(!expediente.barberia.en_prueba)`; antes del pago,
  `assert!(expediente.barberia.en_prueba)`.
- [ ] **Step 6:** `cargo test` completo. Esperado: todo pasa.
- [ ] **Step 7:** commit `feat: la prueba de 7 días no tiene días de gracia`.

---

### Task 3: Registro por la API

**Files:**
- Create: `backend/crates/application/src/registro.rs`, `puertos_registro.rs`
- Create: `backend/crates/infrastructure/src/postgres/registro.rs`, `backend/crates/api/src/registro.rs`
- Modify: `application/src/lib.rs`, `identidad.rs` (error `PruebaUsada`), `api/src/errores.rs`,
  `lib.rs`, `openapi.rs`, `main.rs`, `infrastructure/src/postgres.rs` (`mod registro;`)
- Test: `backend/crates/api/tests/registro.rs`

**Consumes:** tareas 1 y 2.

**Produces:** `GET /v1/registro/enlace/{slug}` → `{ "libre": bool }`; `POST /v1/registro` con
`{ nombre, slug, celular, barbero, acepta, turnstile }` → 201 `{ "slug": string }`;
`Registro::new(identidades, verificador, humano, repositorio, reloj)`;
`api::registro(Arc<Registro>, cabecera_ip)`.

- [ ] **Step 1: prueba que falla** (`api/tests/registro.rs`): el verificador es el de
  `api/tests/admin.rs` (el token es el correo) y el humano aprueba solo `"ok"`.

```rust
//! Registro propio de punta a punta, con PostgreSQL real y el rol de la API.

use std::sync::Arc;

use application::{IdentidadExterna, Registro, TokenInvalido, VerificadorHumano, VerificadorIdentidad};
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use infrastructure::postgres::RepositorioPostgres;
use infrastructure::reloj::RelojSistema;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use tower::ServiceExt;

struct Verificador;

#[async_trait]
impl VerificadorIdentidad for Verificador {
    async fn verificar(&self, token: &str) -> Result<IdentidadExterna, TokenInvalido> {
        Ok(IdentidadExterna {
            uid: token.into(),
            correo: token.into(),
            nombre: "Ana".into(),
            correo_verificado: !token.starts_with("sin"),
        })
    }
}

struct Humano;

#[async_trait]
impl VerificadorHumano for Humano {
    async fn verificar(&self, comprobante: &str, _: &str) -> bool {
        comprobante == "ok"
    }
}

async fn aplicacion(opciones: PgConnectOptions) -> Router {
    let base = PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
        .await
        .unwrap();
    let identidades = Arc::new(application::Identidades::new(
        Arc::new(Verificador),
        Arc::new(RepositorioPostgres::new(base.clone())),
        Arc::new(RelojSistema),
    ));
    let registro = Registro::new(
        identidades,
        Arc::new(Verificador),
        Arc::new(Humano),
        Arc::new(RepositorioPostgres::new(base)),
        Arc::new(RelojSistema),
    );
    api::registro(Arc::new(registro), None)
}

async fn pedir(app: &Router, metodo: Method, ruta: &str, token: &str, cuerpo: Value) -> (StatusCode, Value) {
    let peticion = Request::builder()
        .method(metodo)
        .uri(ruta)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .extension(axum::extract::ConnectInfo(std::net::SocketAddr::from(([1, 1, 1, 1], 1))))
        .body(Body::from(cuerpo.to_string()))
        .unwrap();
    let respuesta = app.clone().oneshot(peticion).await.unwrap();
    let estado = respuesta.status();
    let bytes = respuesta.into_body().collect().await.unwrap().to_bytes();
    (estado, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

fn alta() -> Value {
    json!({ "nombre": "El Corte", "slug": "el-corte", "celular": "300 111 2233",
            "barbero": "Ana", "acepta": true, "turnstile": "ok" })
}

#[sqlx::test(migrations = "../../migrations")]
async fn crea_la_barberia_y_no_dos(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let app = aplicacion(opciones).await;
    let ruta = "/v1/registro/enlace/el-corte";
    assert_eq!(pedir(&app, Method::GET, ruta, "a@b.co", json!(null)).await.1["libre"], true);

    let (estado, cuerpo) = pedir(&app, Method::POST, "/v1/registro", "a@b.co", alta()).await;
    assert_eq!((estado, &cuerpo["slug"]), (StatusCode::CREATED, &json!("el-corte")));
    assert_eq!(pedir(&app, Method::GET, ruta, "a@b.co", json!(null)).await.1["libre"], false);

    let (estado, cuerpo) = pedir(&app, Method::POST, "/v1/registro", "a@b.co", alta()).await;
    assert_eq!((estado, &cuerpo["codigo"]), (StatusCode::CONFLICT, &json!("prueba_usada")));
}

#[sqlx::test(migrations = "../../migrations")]
async fn rechaza_lo_que_no_sirve(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let app = aplicacion(opciones).await;
    for (campo, valor, codigo) in [
        ("acepta", json!(false), "dato_no_valido"),
        ("celular", json!("123"), "dato_no_valido"),
        ("slug", json!("crear"), "dato_no_valido"),
        ("turnstile", json!("robot"), "verificacion_fallida"),
    ] {
        let mut cuerpo = alta();
        cuerpo[campo] = valor;
        let respuesta = pedir(&app, Method::POST, "/v1/registro", "a@b.co", cuerpo).await;
        assert_eq!(respuesta.1["codigo"], codigo, "{campo}");
    }
    let respuesta = pedir(&app, Method::POST, "/v1/registro", "sin@b.co", alta()).await;
    assert_eq!(respuesta.1["codigo"], "correo_sin_verificar");
}
```

- [ ] **Step 2:** `cargo test -p api --test registro`. Esperado: no compila, falta `Registro`.
- [ ] **Step 3: puerto** (`puertos_registro.rs`).

```rust
use async_trait::async_trait;
use domain::{Fecha, Slug};
use uuid::Uuid;

use crate::ErrorRepositorio;

#[derive(Debug, Clone)]
pub struct NuevoRegistro {
    pub uid: String,
    pub correo: String,
    pub persona: String,
    pub slug: Slug,
    pub nombre: String,
    pub celular: String,
    /// El nombre con el que el dueño sale en la reserva, si también corta.
    pub barbero: Option<String>,
    pub version: &'static str,
    pub paga_hasta: Fecha,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultadoRegistro {
    Creada,
    EnlaceOcupado,
    PruebaUsada,
}

#[async_trait]
pub trait RepositorioRegistro: Send + Sync {
    async fn enlace_libre(&self, slug: &str) -> Result<bool, ErrorRepositorio>;
    async fn registrar(&self, nuevo: &NuevoRegistro) -> Result<ResultadoRegistro, ErrorRepositorio>;
    /// `false` si no es el dueño o ya la había pedido hoy.
    async fn pedir_premium(&self, usuario: Uuid, barberia: Uuid) -> Result<bool, ErrorRepositorio>;
}
```

- [ ] **Step 4: caso de uso** (`registro.rs`).

```rust
use std::sync::Arc;

use domain::{Rol, Slug, celular_colombiano, fin_de_prueba, nombre_valido};
use uuid::Uuid;

use crate::*;

/// Versión de los términos y la política que se aceptan al registrarse.
pub const TERMINOS_VERSION: &str = "2026-12-31.2";
const ZONA: &str = "America/Bogota";

pub struct SolicitudRegistro {
    pub nombre: String,
    pub slug: String,
    pub celular: String,
    pub barbero: Option<String>,
    pub acepta: bool,
    pub comprobante: String,
}

pub struct Registro {
    identidades: Arc<Identidades>,
    verificador: Arc<dyn VerificadorIdentidad>,
    humano: Arc<dyn VerificadorHumano>,
    repositorio: Arc<dyn RepositorioRegistro>,
    reloj: Arc<dyn Reloj>,
}

impl Registro {
    pub fn new(
        identidades: Arc<Identidades>,
        verificador: Arc<dyn VerificadorIdentidad>,
        humano: Arc<dyn VerificadorHumano>,
        repositorio: Arc<dyn RepositorioRegistro>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self { identidades, verificador, humano, repositorio, reloj }
    }

    /// Quien se registra todavía no es usuario: basta el token con el correo verificado.
    async fn identidad(&self, token: &str) -> Result<IdentidadExterna, ErrorAcceso> {
        let mut identidad = self
            .verificador
            .verificar(token)
            .await
            .map_err(|_| ErrorAcceso::SinSesion)?;
        if !identidad.correo_verificado {
            return Err(ErrorAcceso::CorreoSinVerificar);
        }
        identidad.correo = identidad.correo.trim().to_lowercase();
        Ok(identidad)
    }

    pub async fn enlace_libre(&self, token: &str, slug: &str) -> Result<bool, ErrorAcceso> {
        self.identidad(token).await?;
        let slug = Slug::new(slug).map_err(|_| ErrorAcceso::DatoNoValido("enlace"))?;
        Ok(self.repositorio.enlace_libre(slug.as_str()).await?)
    }

    pub async fn crear(
        &self,
        token: &str,
        s: SolicitudRegistro,
        ip: &str,
    ) -> Result<String, ErrorAcceso> {
        let identidad = self.identidad(token).await?;
        let nombre = nombre_valido(&s.nombre).ok_or(ErrorAcceso::DatoNoValido("nombre"))?;
        let slug = Slug::new(&s.slug).map_err(|_| ErrorAcceso::DatoNoValido("enlace"))?;
        let celular =
            celular_colombiano(&s.celular).ok_or(ErrorAcceso::DatoNoValido("celular_dueno"))?;
        let barbero = s
            .barbero
            .as_deref()
            .map(|b| nombre_valido(b).ok_or(ErrorAcceso::DatoNoValido("nombre_barbero")))
            .transpose()?
            .map(str::to_owned);
        if !s.acepta {
            return Err(ErrorAcceso::DatoNoValido("terminos"));
        }
        if !self.humano.verificar(&s.comprobante, ip).await {
            return Err(ErrorAcceso::VerificacionFallida);
        }
        let nuevo = NuevoRegistro {
            uid: identidad.uid,
            correo: identidad.correo,
            persona: identidad.nombre,
            slug,
            nombre: nombre.to_owned(),
            celular,
            barbero,
            version: TERMINOS_VERSION,
            paga_hasta: fin_de_prueba(self.reloj.hoy(ZONA)),
        };
        match self.repositorio.registrar(&nuevo).await? {
            ResultadoRegistro::Creada => Ok(nuevo.slug.to_string()),
            ResultadoRegistro::EnlaceOcupado => Err(ErrorAcceso::EnlaceOcupado),
            ResultadoRegistro::PruebaUsada => Err(ErrorAcceso::PruebaUsada),
        }
    }

    pub async fn pedir_premium(&self, token: &str, barberia: Uuid) -> Result<(), ErrorAcceso> {
        let miembro = self.identidades.miembro(token, barberia).await?;
        if miembro.rol != Rol::Dueno {
            return Err(ErrorAcceso::SinPermiso);
        }
        self.repositorio
            .pedir_premium(miembro.usuario_id, miembro.barberia_id)
            .await?;
        Ok(())
    }
}
```

  En `identidad.rs`, variante nueva junto a `EnlaceOcupado`:

```rust
    #[error("ese correo o ese celular ya usaron la prueba")]
    PruebaUsada,
```

  En `errores.rs`: `PruebaUsada => (StatusCode::CONFLICT, "prueba_usada"),`.

- [ ] **Step 5: repositorio** (`postgres/registro.rs`).

```rust
use application::{ErrorRepositorio, NuevoRegistro, RepositorioRegistro, ResultadoRegistro};
use async_trait::async_trait;
use uuid::Uuid;

use super::{RepositorioPostgres, fallo, fijar};

#[async_trait]
impl RepositorioRegistro for RepositorioPostgres {
    async fn enlace_libre(&self, slug: &str) -> Result<bool, ErrorRepositorio> {
        let fila = sqlx::query!(r#"SELECT enlace_libre($1) AS "libre!""#, slug)
            .fetch_one(&self.0)
            .await
            .map_err(fallo)?;
        Ok(fila.libre)
    }

    async fn registrar(&self, n: &NuevoRegistro) -> Result<ResultadoRegistro, ErrorRepositorio> {
        let mut tx = self.0.begin().await.map_err(fallo)?;
        fijar(&mut tx, "app.correo", &n.correo).await?;
        let fila = sqlx::query!(
            r#"SELECT resultado AS "resultado!" FROM registrar_barberia(
                 $1, $2, $3, $4, $5, $6, $7, DATE '1970-01-01' + $8::int)"#,
            n.uid,
            n.persona,
            n.slug.as_str(),
            n.nombre,
            n.celular,
            n.barbero.as_deref() as Option<&str>,
            n.version,
            n.paga_hasta.dias()
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fallo)?;
        match fila.resultado.as_str() {
            "creada" => {
                tx.commit().await.map_err(fallo)?;
                Ok(ResultadoRegistro::Creada)
            }
            "enlace_ocupado" => Ok(ResultadoRegistro::EnlaceOcupado),
            "prueba_usada" => Ok(ResultadoRegistro::PruebaUsada),
            otro => Err(ErrorRepositorio(format!("resultado desconocido: {otro}"))),
        }
    }

    async fn pedir_premium(&self, usuario: Uuid, barberia: Uuid) -> Result<bool, ErrorRepositorio> {
        let mut tx = self.0.begin().await.map_err(fallo)?;
        fijar(&mut tx, "app.usuario_id", &usuario.to_string()).await?;
        let fila = sqlx::query!(r#"SELECT pedir_premium($1) AS "nueva!""#, barberia)
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
        tx.commit().await.map_err(fallo)?;
        Ok(fila.nueva)
    }
}
```

- [ ] **Step 6: rutas** (`api/src/registro.rs`), incluida la de premium.

```rust
//! Registro propio y «Pedir premium» (spec 20).

use std::sync::Arc;
use std::time::{Duration, Instant};

use application::{ErrorAcceso, Registro, SolicitudRegistro};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{Extensions, HeaderMap, StatusCode},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::admin::Cuerpo;
use crate::errores::ErrorApi;
use crate::identidad::Token;
use crate::limite::Limitador;
use crate::publico::ip_de;

pub struct Rutas {
    casos: Arc<Registro>,
    cabecera_ip: Option<String>,
    consultas: Limitador,
    altas: Limitador,
}

type Estado = State<Arc<Rutas>>;

#[derive(Serialize, ToSchema)]
pub struct EnlaceLibre {
    libre: bool,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RegistroPeticion {
    nombre: String,
    slug: String,
    celular: String,
    barbero: Option<String>,
    acepta: bool,
    turnstile: String,
}

#[derive(Serialize, ToSchema)]
pub struct RegistroRespuesta {
    slug: String,
}

impl Rutas {
    fn contar(
        &self,
        limite: &Limitador,
        cabeceras: &HeaderMap,
        extensiones: &Extensions,
    ) -> Result<String, ErrorApi> {
        let ip = ip_de(self.cabecera_ip.as_deref(), cabeceras, extensiones);
        if limite.permitir(&ip, Instant::now()) {
            Ok(ip)
        } else {
            Err(ErrorAcceso::DemasiadasPeticiones.into())
        }
    }
}

pub fn registro(casos: Arc<Registro>, cabecera_ip: Option<String>) -> Router {
    Router::new()
        .route("/v1/registro", post(crear))
        .route("/v1/registro/enlace/{slug}", get(enlace))
        .route("/v1/barberias/{id}/premium", post(premium))
        .with_state(Arc::new(Rutas {
            casos,
            cabecera_ip,
            consultas: Limitador::new(60, Duration::from_secs(60)),
            altas: Limitador::new(10, Duration::from_secs(3600)),
        }))
}

#[utoipa::path(get, path = "/v1/registro/enlace/{slug}", params(("slug" = String, Path)),
    responses((status = 200, body = EnlaceLibre)))]
pub async fn enlace(
    State(rutas): Estado,
    Token(token): Token,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Path(slug): Path<String>,
) -> Result<Json<EnlaceLibre>, ErrorApi> {
    rutas.contar(&rutas.consultas, &cabeceras, &extensiones)?;
    let libre = rutas.casos.enlace_libre(&token, &slug).await?;
    Ok(Json(EnlaceLibre { libre }))
}

#[utoipa::path(post, path = "/v1/registro", request_body = RegistroPeticion,
    responses((status = 201, body = RegistroRespuesta)))]
pub async fn crear(
    State(rutas): Estado,
    Token(token): Token,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Cuerpo(p): Cuerpo<RegistroPeticion>,
) -> Result<(StatusCode, Json<RegistroRespuesta>), ErrorApi> {
    let ip = rutas.contar(&rutas.altas, &cabeceras, &extensiones)?;
    let solicitud = SolicitudRegistro {
        nombre: p.nombre,
        slug: p.slug,
        celular: p.celular,
        barbero: p.barbero,
        acepta: p.acepta,
        comprobante: p.turnstile,
    };
    let slug = rutas.casos.crear(&token, solicitud, &ip).await?;
    Ok((StatusCode::CREATED, Json(RegistroRespuesta { slug })))
}

#[utoipa::path(post, path = "/v1/barberias/{id}/premium", params(("id" = Uuid, Path)),
    responses((status = 204)))]
pub async fn premium(
    State(rutas): Estado,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ErrorApi> {
    rutas.casos.pedir_premium(&token, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
```

- [ ] **Step 7: conexiones.** `application/src/lib.rs`: `mod registro; mod puertos_registro;` y
  `pub use registro::{Registro, SolicitudRegistro, TERMINOS_VERSION};`,
  `pub use puertos_registro::{NuevoRegistro, RepositorioRegistro, ResultadoRegistro};`.
  `api/src/lib.rs`: `mod registro;` y `pub use registro::registro;`. En `openapi.rs`, sumar
  `registro::enlace`, `registro::crear`, `registro::premium`. En `main.rs`, antes de
  `avisos_equipo` (que consume `base`):

```rust
    let registro = Registro::new(
        identidades.clone(),
        sesiones.clone(),
        Arc::new(Turnstile::new(variable("TURNSTILE_SECRET")?)),
        Arc::new(RepositorioPostgres::new(base.clone())),
        Arc::new(RelojSistema),
    );
```

  `sesiones` se pasa a `Cuentas::new` después: clonarlo en `Registro`. Y en la cadena de `merge`:
  `.merge(api::registro(Arc::new(registro), variable("CABECERA_IP").ok()))`.

- [ ] **Step 8:** `cargo test -p api --test registro` (esperado: 2 pasan);
  `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato`; `cargo test` completo y
  `cargo clippy --all-targets -- -D warnings`.
- [ ] **Step 9:** commit `feat: registro de la barbería por la API`.

---

### Task 4: El panel sabe de la prueba

**Files:**
- Modify: `application/src/puertos.rs`, `identidad.rs` (`Panel`), `infrastructure/src/postgres.rs`,
  `api/src/identidad.rs`
- Test: `backend/crates/application/tests/identidad.rs`

**Produces:** `PanelRespuesta` suma `en_prueba: boolean`, `dias_prueba: integer | null` (contando
hoy) y `pidio_premium: boolean`.

- [ ] **Step 1: prueba que falla.** El doble del repositorio de `tests/identidad.rs` construye
  `BarberiaDeUsuario`; se le suman `en_prueba` y `pidio_premium`. Prueba nueva, con una barbería
  `en_prueba: true` y `paga_hasta: Fecha::desde_dias(HOY + 2)`:

```rust
    assert!(panel.en_prueba);
    assert_eq!(panel.dias_prueba, Some(3));
```

  y con `paga_hasta: Fecha::desde_dias(HOY - 1)`: `assert_eq!(panel.dias_prueba, None)` y
  `assert_eq!(panel.estado, EstadoBarberia::Vencida)`.
- [ ] **Step 2:** `cargo test -p application --test identidad`. Esperado: no compila.
- [ ] **Step 3:** `BarberiaDeUsuario` suma `pub pidio_premium: bool`; en `barberia_de`,
  `(b.pidio_premium_en IS NOT NULL) AS "pidio_premium!"`. `Panel` suma los tres campos y
  `panel()` queda:

```rust
    pub async fn panel(&self, token: &str, barberia: Uuid) -> Result<Panel, ErrorAcceso> {
        let (_, b, estado) = self.entrar(token, barberia).await?;
        let dias = b.paga_hasta.dias() - self.reloj.hoy(&b.zona_horaria).dias() + 1;
        Ok(Panel {
            id: b.id,
            slug: b.slug,
            nombre: b.nombre,
            rol: b.rol,
            estado,
            moneda: b.moneda,
            en_prueba: b.en_prueba,
            dias_prueba: (b.en_prueba && dias > 0).then_some(dias),
            pidio_premium: b.pidio_premium,
        })
    }
```

  Sumar los campos a `PanelRespuesta` (`en_prueba: bool`, `dias_prueba: Option<i32>`,
  `pidio_premium: bool`).
- [ ] **Step 4:** `cargo test`; actualizar el contrato; en `web/`, `npm run api:tipos`.
- [ ] **Step 5:** commit `feat: el panel informa la prueba`.

---

### Task 5: Que quien corta solo quede reservable

Un servicio nuevo no queda marcado a ningún barbero. Sin esto, el dueño que marcó «Yo también
corto» no recibe reservas aunque tenga horario.

**Files:**
- Modify: `backend/crates/infrastructure/src/postgres/catalogo.rs` (`crear_servicio`),
  `web/src/features/panel/Panel.tsx`, `Pasos.tsx`
- Test: `backend/crates/infrastructure/tests/catalogo.rs`, `web/src/features/panel/Panel.test.tsx`

- [ ] **Step 1: prueba que falla** en `tests/catalogo.rs`, con sus ayudantes: con un solo barbero
  activo, `crear_servicio` deja su id en `barbero.servicios`; con dos barberos activos, ninguno
  lo recibe.
- [ ] **Step 2:** correrla. Esperado: falla la primera comprobación.
- [ ] **Step 3:** en `crear_servicio`, antes de `cerrar`:

```rust
        // Con un solo barbero no hay nada que elegir: queda reservable de una vez.
        sqlx::query!(
            "INSERT INTO barbero_servicio (barberia_id, barbero_id, servicio_id)
             SELECT $1, id, $2 FROM barbero
             WHERE barberia_id = $1 AND activo
               AND (SELECT count(*) FROM barbero WHERE barberia_id = $1 AND activo) = 1",
            m.barberia_id,
            fila.id
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
```

- [ ] **Step 4:** en la web, prueba nueva en `Panel.test.tsx`: un barbero activo con horario y
  `servicios: []` muestra «Falta marcar los servicios de Ana». Implementar en `Panel.tsx`:

```tsx
  const sinServicios = activos.filter((b) => b.servicios.length === 0).map((b) => b.nombre);
  const sinConfigurar =
    conServicio === 0 || activos.length === 0 || faltan.length > 0 || sinServicios.length > 0;
```

  y pasar `sinServicios` a `Pasos`, que suma, después del paso 3 y solo si
  `conServicio > 0 && sinServicios.length > 0`:

```tsx
        <Paso
          numero={4}
          a={`/b/${slug}/barberos`}
          titulo="Marca los servicios de cada barbero"
          detalle={`Falta marcar los servicios de ${new Intl.ListFormat('es').format(sinServicios)}`}
        />
```

- [ ] **Step 5:** `cargo test -p infrastructure --test catalogo`, `npm test` en `web/`.
- [ ] **Step 6:** commit `feat: el barbero único recibe cada servicio nuevo`.

---

### Task 6: Pantalla `/crear`

**Files:**
- Create: `web/src/features/registro/Crear.tsx`, `Crear.test.tsx`,
  `web/src/features/acceso/Verificar.tsx`
- Modify: `web/src/features/acceso/Entrar.tsx`, `web/src/App.tsx`,
  `web/src/features/presentacion/Presentacion.tsx` y su prueba,
  `web/src/features/panel/Inicio.tsx`, `web/src/componentes/Mensaje.tsx`

**Consumes:** las rutas de la tarea 3.

- [ ] **Step 1: prueba que falla** (`Crear.test.tsx`).

```tsx
import { fireEvent, screen } from '@testing-library/react';
import { useEffect } from 'react';
import { expect, test, vi } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

vi.mock('../reserva/Turnstile', () => ({
  Turnstile: ({ alTener }: { alTener: (comprobante: string) => void }) => {
    useEffect(() => alTener('ok'), [alTener]);
    return null;
  },
}));

const NADIE = { correo: ANA.correo, es_superadmin: false, barberias: [] };
const escribir = (etiqueta: RegExp, valor: string) =>
  fireEvent.change(screen.getByLabelText(etiqueta), { target: { value: valor } });

test('crea la barbería con el enlace sugerido', async () => {
  const api = apiFalsa({
    '/v1/yo': [200, NADIE],
    '/v1/registro/enlace/el-corte': [200, { libre: true }],
    'POST /v1/registro': [201, { slug: 'el-corte' }],
  });
  montar('/crear', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Crea tu barbería' });
  escribir(/Nombre de tu barbería/, 'El Corte');
  escribir(/Tu celular/, '3001112233');
  fireEvent.click(screen.getByRole('checkbox', { name: /Acepto los/ }));
  fireEvent.click(screen.getByRole('button', { name: 'Crear y empezar la prueba' }));

  await vi.waitFor(() => {
    const envio = api.mock.calls.find(([, o]) => o?.method === 'POST');
    expect(JSON.parse(envio?.[1]?.body as string)).toEqual({
      nombre: 'El Corte',
      slug: 'el-corte',
      celular: '3001112233',
      barbero: null,
      acepta: true,
      turnstile: 'ok',
    });
  });
});

test('sin sesión ofrece entrar o crear la cuenta', async () => {
  montar('/crear', authFalsa(null));
  await screen.findByText(/Crea tu cuenta para abrir tu barbería/);
});
```

- [ ] **Step 2:** `npm test -- Crear`. Esperado: falla.
- [ ] **Step 3:** mover a `acceso/Verificar.tsx` el bloque «Verifica tu correo» de `Entrar.tsx`
  (con su estado `mensaje`/`ocupado` e `intentar`) como `export function Verificar()`, y usarlo
  desde `Entrar`.
- [ ] **Step 4:** `registro/Crear.tsx`.

```tsx
import { useState, type FormEvent } from 'react';
import { Link, Navigate, useNavigate } from 'react-router';
import type { Yo } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Mensaje } from '../../componentes/Mensaje';
import { useSesion } from '../../sesion/contexto';
import { Formulario } from '../acceso/Formulario';
import { Verificar } from '../acceso/Verificar';
import { enlaceDesde } from '../admin/formato';
import { Turnstile } from '../reserva/Turnstile';

/** El registro del dueño (spec 20). */
export function Crear() {
  const { usuario } = useSesion();
  if (usuario === undefined) return <Cargando />;
  if (!usuario) return <Formulario intro="Crea tu cuenta para abrir tu barbería." />;
  if (!usuario.verificado) return <Verificar />;
  return <SinBarberia />;
}

/** Quien ya tiene una barbería va a ella. */
function SinBarberia() {
  const [yo, reintentar] = useRecurso<Yo>('/yo');
  if (yo.estado === 'cargando') return <Cargando />;
  if (yo.estado === 'error') return <AvisoError codigo={yo.codigo} reintentar={reintentar} />;
  if (yo.datos.es_superadmin || yo.datos.barberias.length > 0) return <Navigate to="/" replace />;
  return <Datos />;
}

function Datos() {
  const ir = useNavigate();
  const { enviar, enviando, error } = useEnvio();
  const [nombre, setNombre] = useState('');
  const [enlace, setEnlace] = useState<string | null>(null);
  const [celular, setCelular] = useState('');
  const [corto, setCorto] = useState(false);
  const [barbero, setBarbero] = useState('');
  const [acepta, setAcepta] = useState(false);
  const [comprobante, setComprobante] = useState('');
  const [intento, setIntento] = useState(0);
  const slug = enlace ?? enlaceDesde(nombre);
  const malEnlace = error?.codigo === 'enlace_ocupado' || error?.campo === 'enlace';

  async function crear(evento: FormEvent) {
    evento.preventDefault();
    const creada = await enviar<{ slug: string }>(
      '/registro',
      {
        metodo: 'POST',
        cuerpo: {
          nombre,
          slug,
          celular,
          barbero: corto ? barbero : null,
          acepta,
          turnstile: comprobante,
        },
      },
      // El comprobante sirve una sola vez.
      () => setIntento((n) => n + 1),
    );
    if (creada) void ir(`/b/${creada.slug}/mas`);
  }

  return (
    <section className="space-y-4">
      <h1 className="text-3xl">Crea tu barbería</h1>
      <p className="text-suave">7 días gratis, sin pedir tarjeta.</p>
      <form className="space-y-4" onSubmit={(e) => void crear(e)}>
        <label className="block font-bold">
          Nombre de tu barbería
          <input
            className="campo mt-1"
            required
            maxLength={80}
            value={nombre}
            onChange={(e) => setNombre(e.target.value)}
          />
        </label>
        <div>
          <label className="block font-bold">
            Enlace de reservas
            <input
              className="campo mt-1 aria-invalid:border-peligro"
              required
              autoCapitalize="none"
              aria-invalid={malEnlace || undefined}
              aria-describedby="ayuda-enlace"
              value={slug}
              onChange={(e) => setEnlace(e.target.value)}
            />
          </label>
          <p id="ayuda-enlace" className="mt-1 text-sm break-all text-suave">
            parceflow.com/b/{slug || '…'}. Después no se puede cambiar.
          </p>
        </div>
        <label className="block font-bold">
          Tu celular
          <input
            className="campo mt-1"
            type="tel"
            inputMode="numeric"
            required
            value={celular}
            onChange={(e) => setCelular(e.target.value)}
          />
        </label>
        <label className="flex min-h-11 items-center gap-3 font-bold">
          <input type="checkbox" checked={corto} onChange={(e) => setCorto(e.target.checked)} />
          Yo también corto
        </label>
        {corto && (
          <label className="block font-bold">
            Nombre que verán tus clientes
            <input
              className="campo mt-1"
              required
              maxLength={80}
              value={barbero}
              onChange={(e) => setBarbero(e.target.value)}
            />
          </label>
        )}
        <label className="flex min-h-11 items-center gap-3">
          <input
            type="checkbox"
            required
            checked={acepta}
            onChange={(e) => setAcepta(e.target.checked)}
          />
          <span>
            Acepto los{' '}
            <Link className="font-bold text-acento underline" to="/terminos" target="_blank">
              términos del servicio
            </Link>{' '}
            y la{' '}
            <Link className="font-bold text-acento underline" to="/privacidad" target="_blank">
              política de datos
            </Link>
          </span>
        </label>
        <Turnstile key={intento} alTener={setComprobante} />
        <Mensaje error={error} />
        <button type="submit" className="boton-principal w-full" disabled={enviando || !comprobante}>
          Crear y empezar la prueba
        </button>
      </form>
    </section>
  );
}
```

- [ ] **Step 5: conexiones.**
  - `App.tsx`: `<Route path="/crear" element={<Crear />} />` dentro de `ConMarca`.
  - `Mensaje.tsx`: en `CAMPOS`, `celular_dueno: 'Revisa tu celular: 10 dígitos, empieza por 3.'`,
    `nombre_barbero: 'Escribe el nombre que verán tus clientes.'`,
    `terminos: 'Marca la casilla para continuar.'`; en `CODIGOS`,
    `prueba_usada: 'Ese correo o ese celular ya usaron la prueba. Escríbenos al 301 451 8350.'`.
  - `Presentacion.tsx`: borrar `PRUEBA` y `CORREO` si no quedan en uso; el botón principal pasa a
    `<Link className="boton-principal" to="/crear">Crea tu barbería gratis</Link>`. Su prueba
    comprueba ese enlace.
  - `Inicio.tsx`, sin barberías: título «Aún no tienes barbería», texto «{correo} no tiene ninguna.
    Créala o pide una invitación al dueño.», botón principal «Crear mi barbería» a `/crear` y el
    enlace al perfil de cliente. Ajustar la prueba que busca «Sin permiso».
- [ ] **Step 6:** `npm test`, `npm run typecheck`, `npm run lint`. Revisar en 360 px con
  `impeccable`.
- [ ] **Step 7:** commit `feat: crear la barbería desde la web`.

---

### Task 7: Aviso de prueba y «Pedir premium»

**Files:**
- Create: `web/src/features/panel/Prueba.tsx`, `Prueba.test.tsx`
- Modify: `web/src/features/panel/Panel.tsx`, `web/src/features/admin/Nueva.tsx`

**Consumes:** `PanelBarberia.en_prueba`, `dias_prueba`, `pidio_premium` (tarea 4) y
`POST /barberias/{id}/premium` (tarea 3).

- [ ] **Step 1: prueba que falla** (`Prueba.test.tsx`).

```tsx
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import type { PanelBarberia } from '../../api/tipos';
import { apiFalsa, authFalsa, ANA } from '../../pruebas/montar';
import { ProveedorSesion } from '../../sesion/contexto';
import { Prueba } from './Prueba';

const BASE: PanelBarberia = {
  id: '1',
  slug: 'el-corte',
  nombre: 'El Corte',
  rol: 'dueno',
  estado: 'al_dia',
  moneda: 'COP',
  en_prueba: true,
  dias_prueba: 3,
  pidio_premium: false,
};
const pintar = (cambios: Partial<PanelBarberia> = {}) =>
  render(
    <ProveedorSesion auth={authFalsa(ANA)}>
      <Prueba barberia={{ ...BASE, ...cambios }} />
    </ProveedorSesion>,
  );

test('dice cuántos días quedan y pide premium por WhatsApp', async () => {
  const api = apiFalsa({ 'POST /v1/barberias/1/premium': [204, null] });
  pintar();
  screen.getByText('Te quedan 3 días de prueba');
  const enlace = screen.getByRole('link', { name: 'Pedir premium' });
  expect(enlace.getAttribute('href')).toContain('wa.me/573014518350');
  fireEvent.click(enlace);
  await screen.findByText(/Recibimos tu solicitud/);
  expect(api).toHaveBeenCalled();
});

test('el último día y al terminar lo dice', () => {
  const { unmount } = pintar({ dias_prueba: 1 });
  screen.getByText('Hoy es tu último día de prueba');
  unmount();
  pintar({ estado: 'vencida', dias_prueba: null });
  screen.getByText('Tu prueba terminó: tus clientes no pueden reservar');
});

test('pagada y al día no muestra nada', () => {
  const { container } = pintar({ en_prueba: false, dias_prueba: null });
  expect(container.textContent).toBe('');
});
```

- [ ] **Step 2:** `npm test -- Prueba`. Esperado: falla.
- [ ] **Step 3:** `Prueba.tsx`.

```tsx
import { useState } from 'react';
import type { PanelBarberia } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { Mensaje } from '../../componentes/Mensaje';

const WHATSAPP = '573014518350';

function titulo({ en_prueba, estado, dias_prueba }: PanelBarberia) {
  if (estado === 'vencida') {
    const que = en_prueba ? 'Tu prueba terminó' : 'Tu plan venció';
    return `${que}: tus clientes no pueden reservar`;
  }
  if (estado === 'en_gracia') return 'Tu plan venció. Págalo para no perder las reservas';
  if (!en_prueba || !dias_prueba) return null;
  return dias_prueba === 1
    ? 'Hoy es tu último día de prueba'
    : `Te quedan ${dias_prueba} días de prueba`;
}

/** La prueba o el plan vencido, con la forma de pasar a premium (spec 20 §5). */
export function Prueba({ barberia }: { barberia: PanelBarberia }) {
  const { enviar, error } = useEnvio();
  const [pedido, setPedido] = useState(barberia.pidio_premium);
  const texto = titulo(barberia);
  if (!texto) return null;
  const mensaje = `Hola, quiero el plan premium para ${barberia.nombre} (parceflow.com/b/${barberia.slug}).`;

  return (
    <div className="tarjeta space-y-2 p-4">
      <p className="font-titulo text-lg font-extrabold">{texto}</p>
      <p className="text-sm text-suave">Premium: $ 40.000 al mes por barbería.</p>
      {pedido && <p role="status">Recibimos tu solicitud. Te escribimos para el pago.</p>}
      <a
        className="boton-principal w-full"
        href={`https://wa.me/${WHATSAPP}?text=${encodeURIComponent(mensaje)}`}
        target="_blank"
        rel="noopener noreferrer"
        onClick={() =>
          void enviar(`/barberias/${barberia.id}/premium`, { metodo: 'POST' }).then(
            (respuesta) => respuesta !== null && setPedido(true),
          )
        }
      >
        Pedir premium
      </a>
      <Mensaje error={error} />
    </div>
  );
}
```

  Con 204, `enviar` devuelve `undefined`, distinto de `null`.

- [ ] **Step 4:** en `Panel.tsx`, `DelDueno` pinta `<Prueba barberia={barberia} />` justo después
  de `<Cabecera …/>`. En las pruebas de `Panel.test.tsx` que arman la barbería, sumar
  `en_prueba: false, dias_prueba: null, pidio_premium: false`. En `Nueva.tsx`,
  `masDias(hoy(), 6)` y el texto «7 días de prueba, sin días de gracia.».
- [ ] **Step 5:** `npm test`, `npm run typecheck`, `npm run lint`. Revisar con `impeccable`.
- [ ] **Step 6:** commit `feat: el panel muestra la prueba y deja pedir premium`.

---

### Task 8: Textos legales y cierre

**Files:**
- Modify: `web/src/features/legal/Terminos.tsx`, `web/src/features/reserva/Privacidad.tsx`,
  `backend/crates/application/src/reservas.rs` (`AUTORIZACION_VERSION`), `docs/superpowers/pendientes.md`

- [ ] **Step 1:** Términos, versión `2026-12-31.2`. §2 empieza: «El dueño puede crear la cuenta de
  su barbería o recibir una invitación. Al crearla acepta con una casilla estos términos y su
  anexo, y parce-flow guarda la versión y la fecha. Cuando la crea parce-flow, el dueño los
  acepta por escrito, desde su correo o por mensaje.» Se conserva la frase sobre los accesos y la
  contraseña.
- [ ] **Step 2:** §3, segundo punto: «Los primeros 7 días, contando el del registro, son de
  prueba y sin costo. Al terminar no hay días de gracia.» §4, primer punto: «Después de un mes
  pagado hay 5 días de gracia, con el servicio completo.»
- [ ] **Step 3:** Política: versión `2026-12-31.2`, y en los datos del dueño sumar «su celular,
  para contactarlo sobre la cuenta, la prueba y los pagos». `AUTORIZACION_VERSION` pasa a
  `2026-12-31.2`. Actualizar las pruebas que comparan la versión.
- [ ] **Step 4:** en `pendientes.md`, sumar en «Antes de cobrar»: «Probar a mano el registro en
  celular con Google y con correo, y el fin de la prueba» y «Que el abogado confirme la
  aceptación con casilla (spec 20 §9) y el aviso de 30 días por cambio de términos».
- [ ] **Step 5:** verificación completa (superpowers:verification-before-completion):
  `cargo test`, `cargo clippy --all-targets -- -D warnings`, `npm test`, `npm run typecheck`,
  `npm run lint`, `npm run build`, y a mano en local: registrarse, ver primeros pasos, agregar un
  servicio y horario, reservar por el enlace y pedir premium.
- [ ] **Step 6:** commit `docs: textos legales con el registro propio`.
