# Historia 5, primera tanda: reservar en línea, Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: use superpowers:executing-plans. Los pasos usan casillas (`- [ ]`).

**Goal:** que un cliente reserve una cita en `/b/{slug}` desde el celular, y que el dueño fije la anticipación mínima y comparta el enlace y el QR.

**Architecture:** reglas puras en `domain::reserva`; caso de uso nuevo `Reservas` con sus puertos; adaptador `RepositorioPublico` que se conecta con el rol `parce_publico` (pool propio, RLS y permisos por columna); Turnstile detrás de `VerificadorHumano`; límite por IP en `api`; pantallas en `web/src/features/reserva`.

**Tech Stack:** Rust, Axum 0.8, SQLx, PostgreSQL 18 (`btree_gist`), utoipa, reqwest, React, Vite, Tailwind, Vitest, Playwright.

**Spec:** [07c](../specs/2026-12-26-07c-reservas-design.md) (RF-10 a RF-15, RF-27, RF-28, RF-32). **Pantallas aprobadas:** `docs/prototipos/07c/reservar.html`; sus textos se copian tal cual.

**Fuera de este plan:** enlace de la cita (tanda 2, spec 07f); agenda del equipo (07d); varios servicios por cita; push.

## Global Constraints

- TDD en dominio y casos de uso: primero la prueba que falla.
- `domain` sin dependencias; las capas apuntan hacia adentro.
- Las horas son las de la zona de la barbería; en la base, UTC.
- Ninguna ruta pública entrega datos de otra barbería, ni permite saber si un cliente existe.
- Celular, nombre, apellido y nota no van a registros ni a `auditoria` (RS-03).
- Precio y duración salen del catálogo, nunca del navegador.
- Anticipación de 0 a 1440 minutos, 30 por defecto; hasta 45 días adelante; máximo 3 citas futuras no canceladas por celular y barbería.
- Límite por IP: 10 reservas cada 10 minutos y 60 consultas por minuto.
- Interfaz a 360 px, controles de 44 px o más, temas claro y oscuro, iconos SVG o badges, sin emojis; horas en formato de 12 horas.
- `.env` no se sube. Las claves de prueba de Turnstile que publica Cloudflare son solo para desarrollo y CI.
- Antes de cada commit: `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings` y `cargo test`; en web, `npm run lint`, `npm test` y `npm run build`. Prettier: `--single-quote --print-width 100`.
- Base local en el puerto 5433; API local en el 8081. Si el `api.exe` del usuario bloquea la compilación, usar `CARGO_TARGET_DIR=target/aparte` y borrarlo al terminar.

## Decisiones de este plan

1. La anticipación no cambia `franjas_libres`: el reloj entrega «ahora + anticipación» en la zona de la barbería. El tope de 45 días se mide con el día real.
2. La conversión entre hora local y UTC la hace PostgreSQL (`AT TIME ZONE`).
3. `parce_publico` no lee nombres, así que la respuesta de una cita no trae nombre, apellido ni nota; el tiquete usa lo que el cliente escribió.
4. Las políticas RLS que ya existen pasan a ser `TO parce_app`: algunas consultan `membresia`, que el rol público no puede leer.
5. `GET` de una barbería que no recibe reservas responde 200 con `recibe_reservas: false` (la página muestra su nombre); disponibilidad y reserva responden 409.
6. La IP sale del encabezado nombrado en `CABECERA_IP`; sin esa variable, de la conexión.
7. La política de tratamiento no existe: `/privacidad` lo dice. Bloquea el piloto, no el desarrollo.

## Review & dependencies

- Dependencias nuevas: `qrcode-generator` (web, sin dependencias, MIT) y `@playwright/test` (desarrollo). En Rust, ninguna.
- **Paso del usuario antes de la tarea 1:** el rol nuevo lo crea un superusuario de PostgreSQL.

---

### Task 1: Esquema `0005` y rol público

**Files:**
- Create: `backend/migrations/0005_reservas.sql`, `backend/crates/infrastructure/tests/esquema_reservas.rs`
- Modify: `backend/scripts/crear_base.sql`, `backend/.env.example`, `backend/.env` (sin commit), `README.md`

**Produces:** rol `parce_publico`; tablas `cliente` y `cita`; `barberia.anticipacion_min`; contexto `app.slug`.

- [x] **Paso 1 (usuario):** crear el rol local.

```bash
psql -h localhost -p 5433 -U postgres -c "CREATE ROLE parce_publico LOGIN PASSWORD 'parce_publico_local'"
```

Agregar a `crear_base.sql`, antes de `CREATE DATABASE`:

```sql
CREATE ROLE parce_publico LOGIN PASSWORD 'parce_publico_local';
```

y a `.env.example` (y al `.env` local, con el puerto 5433):

```bash
# Rol de las rutas públicas de reserva: solo las columnas que necesita.
PUBLICO_DATABASE_URL=postgres://parce_publico:parce_publico_local@localhost:5432/parce_dev
# Claves de prueba de Cloudflare: siempre aprueban. En producción van las reales.
TURNSTILE_SECRET=1x0000000000000000000000000000000AA
# Encabezado con la IP real, puesto por el proxy de confianza. Vacío: la de la conexión.
CABECERA_IP=
```

- [x] **Paso 2: pruebas que fallan.** `esquema_reservas.rs`, con la forma de `esquema_catalogo.rs` (una función `como_publico` que conecta con `parce_publico`, fija el contexto y descarta la transacción). Sembrar dos barberías con barbero, servicio, permiso con motivo, cliente y cita. Casos:

| Prueba | Espera |
|---|---|
| Sin contexto, `SELECT id FROM barberia`, `servicio`, `cita` | 0 filas |
| Con `app.slug` de A | 1 barbería |
| Con `app.barberia_id` de A | ve servicios, barberos, jornadas y citas de A; 0 de B |
| `SELECT motivo FROM permiso`, `SELECT respuesta FROM permiso` | error de permisos |
| `SELECT correo FROM membresia`, `SELECT * FROM usuario`, `SELECT * FROM pago` | error de permisos |
| `SELECT nombre FROM cliente`, `SELECT apellido FROM cita`, `SELECT nota FROM cita` | error de permisos |
| `UPDATE cita`, `DELETE FROM cita`, `UPDATE cliente`, `UPDATE barberia` | error de permisos |
| `INSERT INTO cliente` o `cita` con `barberia_id` de B y contexto A | error de RLS |
| Con el dueño de las tablas: dos citas solapadas del mismo barbero | falla `cita_sin_cruce` |
| La segunda con `estado = 'cancelada'` | entra |
| `parce_app` sigue viendo el catálogo como antes | las pruebas existentes pasan |

Correr: `cargo test -p infrastructure --test esquema_reservas`. Espera: falla porque no existen las tablas.

- [x] **Paso 3: migración.**

```sql
CREATE EXTENSION IF NOT EXISTS btree_gist;

-- Las políticas anteriores eran para todos los roles y algunas consultan `membresia`.
DO $$
DECLARE p record;
BEGIN
  FOR p IN SELECT tablename, policyname FROM pg_policies WHERE schemaname = 'public' LOOP
    EXECUTE format('ALTER POLICY %I ON %I TO parce_app', p.policyname, p.tablename);
  END LOOP;
END $$;

ALTER TABLE barberia ADD COLUMN anticipacion_min smallint NOT NULL DEFAULT 30
  CHECK (anticipacion_min BETWEEN 0 AND 1440);
GRANT UPDATE (anticipacion_min) ON barberia TO parce_app;

CREATE TABLE cliente (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  barberia_id uuid NOT NULL REFERENCES barberia (id),
  nombre      text NOT NULL CHECK (char_length(nombre) BETWEEN 1 AND 80),
  apellido    text NOT NULL CHECK (char_length(apellido) BETWEEN 1 AND 80),
  celular     text NOT NULL CHECK (celular ~ '^\+[1-9][0-9]{7,14}$'),
  creado_en   timestamptz NOT NULL DEFAULT now(),
  UNIQUE (barberia_id, celular),
  UNIQUE (id, barberia_id)
);

CREATE TABLE cita (
  id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  barberia_id   uuid NOT NULL REFERENCES barberia (id),
  barbero_id    uuid NOT NULL,
  servicio_id   uuid NOT NULL,
  cliente_id    uuid NOT NULL,
  periodo       tstzrange NOT NULL CHECK (NOT isempty(periodo)),
  estado        text NOT NULL
    CHECK (estado IN ('reservada', 'confirmada', 'completada', 'no_asistio', 'cancelada')),
  precio        bigint NOT NULL CHECK (precio >= 0),
  duracion_min  smallint NOT NULL CHECK (duracion_min BETWEEN 5 AND 480),
  nombre        text NOT NULL CHECK (char_length(nombre) BETWEEN 1 AND 80),
  apellido      text NOT NULL CHECK (char_length(apellido) BETWEEN 1 AND 80),
  nota          text NOT NULL DEFAULT '' CHECK (char_length(nota) <= 200),
  clave         uuid NOT NULL,
  autorizada_en timestamptz NOT NULL DEFAULT now(),
  autorizacion_version text NOT NULL,
  creada_en     timestamptz NOT NULL DEFAULT now(),
  UNIQUE (barberia_id, clave),
  FOREIGN KEY (barbero_id, barberia_id) REFERENCES barbero (id, barberia_id),
  FOREIGN KEY (servicio_id, barberia_id) REFERENCES servicio (id, barberia_id),
  FOREIGN KEY (cliente_id, barberia_id) REFERENCES cliente (id, barberia_id),
  CONSTRAINT cita_sin_cruce EXCLUDE USING gist (barbero_id WITH =, periodo WITH &&)
    WHERE (estado <> 'cancelada')
);
CREATE INDEX cita_dia ON cita USING gist (barberia_id, periodo);
CREATE INDEX cita_cliente ON cita (cliente_id);

ALTER TABLE cliente ENABLE ROW LEVEL SECURITY;
ALTER TABLE cita ENABLE ROW LEVEL SECURITY;

GRANT USAGE ON SCHEMA public TO parce_publico;
GRANT SELECT (id, slug, nombre, zona_horaria, moneda, paga_hasta, suspendida_en, whatsapp,
              intervalo_min, confirma_sola, anticipacion_min) ON barberia TO parce_publico;
GRANT SELECT (id, barberia_id, nombre, duracion_min, precio, visible, activo, creado_en)
  ON servicio TO parce_publico;
GRANT SELECT (id, barberia_id, nombre, color, descripcion, foto, activo, creado_en)
  ON barbero TO parce_publico;
GRANT SELECT ON barbero_servicio, jornada TO parce_publico;
GRANT SELECT (barberia_id, barbero_id, desde, hasta, hora_desde, hora_hasta, estado)
  ON permiso TO parce_publico;
GRANT SELECT (id, barberia_id, celular), INSERT ON cliente TO parce_publico;
GRANT SELECT (id, barberia_id, barbero_id, servicio_id, cliente_id, periodo, estado, precio,
              duracion_min, clave, creada_en), INSERT ON cita TO parce_publico;
GRANT INSERT ON auditoria TO parce_publico;

CREATE POLICY publico_ver ON barberia FOR SELECT TO parce_publico
  USING (slug = current_setting('app.slug', true) OR id = ctx_barberia());
CREATE POLICY publico_ver ON servicio FOR SELECT TO parce_publico
  USING (barberia_id = ctx_barberia());
CREATE POLICY publico_ver ON barbero FOR SELECT TO parce_publico
  USING (barberia_id = ctx_barberia());
CREATE POLICY publico_ver ON barbero_servicio FOR SELECT TO parce_publico
  USING (barberia_id = ctx_barberia());
CREATE POLICY publico_ver ON jornada FOR SELECT TO parce_publico
  USING (barberia_id = ctx_barberia());
CREATE POLICY publico_ver ON permiso FOR SELECT TO parce_publico
  USING (barberia_id = ctx_barberia() AND estado = 'aprobado');
CREATE POLICY publico_ver ON cliente FOR SELECT TO parce_publico
  USING (barberia_id = ctx_barberia());
CREATE POLICY publico_crear ON cliente FOR INSERT TO parce_publico
  WITH CHECK (barberia_id = ctx_barberia());
CREATE POLICY publico_ver ON cita FOR SELECT TO parce_publico
  USING (barberia_id = ctx_barberia());
CREATE POLICY publico_crear ON cita FOR INSERT TO parce_publico
  WITH CHECK (barberia_id = ctx_barberia() AND estado IN ('reservada', 'confirmada'));
CREATE POLICY publico_auditar ON auditoria FOR INSERT TO parce_publico
  WITH CHECK (barberia_id = ctx_barberia() AND usuario_id IS NULL AND accion = 'cita_creada');
```

- [x] **Paso 4:** `sqlx migrate run`; `cargo test -p infrastructure`. Espera: todo pasa.
- [x] **Paso 5:** nota en `README.md` sobre el rol nuevo. Commit `feat: agregar esquema de reservas y rol público`.

### Task 2: Dominio de la reserva

**Files:** Create `backend/crates/domain/src/reserva.rs`; modify `domain/src/lib.rs`.

**Produces:**

```rust
pub const DIAS_ADELANTE: i32 = 45;
pub const MAX_CITAS_FUTURAS: i64 = 3;
pub fn anticipacion_valida(minutos: i32) -> bool;          // 0..=1440
pub fn leer_celular(texto: &str) -> Option<String>;        // E.164
pub fn fecha_reservable(hoy: Fecha, fecha: Fecha) -> bool; // hoy..=hoy+45
pub struct Libre { pub horas: Vec<u16>, pub citas: u32 } // un barbero
pub fn union_de_horas(libres: &[Libre]) -> Vec<u16>;       // ordenada, sin repetidos
pub fn candidatos(inicio: u16, libres: &[Libre]) -> Vec<usize>; // índices: menos citas primero
```

`domain` no tiene `Uuid`: `Libre` va sin identificador y `candidatos` devuelve índices.

- [x] **Paso 1: pruebas que fallan**, en `reserva.rs`:

```rust
#[test]
fn el_celular_colombiano_se_completa_y_otro_pais_va_con_mas() {
    for escrito in ["300 123 4567", "300-123-4567", "(300) 1234567", "+57 300 123 4567"] {
        assert_eq!(leer_celular(escrito).as_deref(), Some("+573001234567"), "{escrito}");
    }
    assert_eq!(leer_celular("+1 415 555 2671").as_deref(), Some("+14155552671"));
    for malo in ["", "123", "6012345678", "30012345678", "+0123456789", "300123456a", "57+3001234567"] {
        assert_eq!(leer_celular(malo), None, "{malo}");
    }
}

#[test]
fn se_reserva_desde_hoy_hasta_45_dias() {
    let hoy = Fecha::desde_iso("2026-12-26").unwrap();
    assert!(fecha_reservable(hoy, hoy));
    assert!(fecha_reservable(hoy, hoy.mas_dias(45)));
    assert!(!fecha_reservable(hoy, hoy.mas_dias(46)));
    assert!(!fecha_reservable(hoy, hoy.mas_dias(-1)));
}

#[test]
fn con_cualquiera_se_unen_las_horas_y_va_primero_el_de_menos_citas() {
    let libres = [
        Libre { horas: vec![540, 600], citas: 2 },
        Libre { horas: vec![600, 660], citas: 0 },
        Libre { horas: vec![600], citas: 2 },
    ];
    assert_eq!(union_de_horas(&libres), [540, 600, 660]);
    assert_eq!(candidatos(600, &libres), [1, 0, 2]);
    assert_eq!(candidatos(540, &libres), [0]);
    assert!(candidatos(700, &libres).is_empty());
}

#[test]
fn la_anticipacion_va_de_cero_a_un_dia() {
    assert!(anticipacion_valida(0) && anticipacion_valida(1440));
    assert!(!anticipacion_valida(-1) && !anticipacion_valida(1441));
}
```

- [x] **Paso 2:** `cargo test -p domain reserva`. Espera: no compila.
- [x] **Paso 3:** implementar. `leer_celular`: quitar espacios, `-`, `(`, `)`; con `+`: 8 a 15 dígitos, el primero distinto de 0; sin `+`: exactamente 10 dígitos que empiezan por `3`, con `+57` delante. `candidatos`: índices con la hora, `sort_by_key(citas)` (estable).
- [x] **Paso 4:** pasan; `cargo llvm-cov -p domain --fail-under-lines 90` si la herramienta está. Commit `feat: agregar reglas de reserva en el dominio`.

### Task 3: Anticipación mínima en Ajustes

**Files:** Modify `application/src/{puertos_catalogo,catalogo}.rs`, `application/tests/catalogo.rs`, `infrastructure/src/postgres/catalogo.rs`, `api/src/catalogo.rs`, `api/tests/catalogo.rs`, `backend/openapi.json`, `web/src/api/esquema.d.ts`, `web/src/features/ajustes/{Ajustes.tsx,*.test.tsx}`, `web/src/componentes/Mensaje.tsx`.

**Produces:** `Ajustes.anticipacion_min: i32`; en la API, `anticipacion_min`; campo de error `anticipacion`.

- [x] Pruebas: caso de uso rechaza -1 y 1441 con `DatoNoValido("anticipacion")`; la API guarda 60 y lo devuelve; la web muestra el selector con 30 y envía el valor elegido.
- [x] Fallan; se implementa. En `cambiar_ajustes`: `exigir(anticipacion_valida(a.anticipacion_min), "anticipacion")?;` y la columna en `SELECT` y `UPDATE`.
- [x] Web, bajo el selector del plazo (opciones `0, 15, 30, 60, 120, 240, 720, 1440` más la guardada):

```tsx
<label className="block font-bold">
  Anticipación mínima para reservar
  <select
    className="campo mt-1"
    value={datos.anticipacion_min}
    onChange={(e) => cambiar({ anticipacion_min: Number(e.target.value) })}
  >
    {conLaGuardada(ANTICIPACIONES, inicial.anticipacion_min).map((minutos) => (
      <option key={minutos} value={minutos}>
        {anticipacion(minutos)}
      </option>
    ))}
  </select>
  <span className="mt-1 block text-sm font-normal text-suave">
    Un cliente no puede reservar más cerca de la hora que esto. Tú sí puedes.
  </span>
</label>
```

`anticipacion`: `0` → «Sin mínimo»; menos de 60 → «N minutos»; `60` → «1 hora»; `1440` → «1 día»; el resto → «N horas» (o «N minutos» si no es exacto). Mensaje: «La anticipación va de 0 minutos a 1 día.»

- [x] `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato`; `npm run api:tipos`; todo pasa. Commit `feat: agregar anticipación mínima a los ajustes`.

### Task 4: Caso de uso `Reservas`

**Files:**
- Create: `application/src/{reservas,puertos_reservas}.rs`, `application/tests/reservas.rs`
- Modify: `application/src/{lib,puertos,identidad}.rs`, los `Reloj` falsos de `application/tests/*.rs`, `infrastructure/src/reloj.rs`, `api/src/errores.rs`

**Produces:**

```rust
// puertos.rs, en `Reloj`
/// Fecha y minuto del día, `adelanto_min` después de ahora, en la zona indicada.
fn ahora(&self, zona_horaria: &str, adelanto_min: i32) -> (Fecha, u16);

// puertos_reservas.rs
pub struct Local { pub id: Uuid, pub nombre: String, pub whatsapp: Option<String>,
    pub zona_horaria: String, pub moneda: String, pub paga_hasta: Fecha, pub suspendida: bool,
    pub intervalo_min: i32, pub confirma_sola: bool, pub anticipacion_min: i32 }
pub struct ServicioPublico { pub id: Uuid, pub nombre: String, pub duracion_min: i32, pub precio: i64 }
pub struct BarberoPublico { pub id: Uuid, pub nombre: String, pub color: i32,
    pub descripcion: String, pub foto: Option<String>, pub servicios: Vec<Uuid>,
    pub jornadas: Vec<Jornada> }
/// Solo lo visible y activo.
pub struct Oferta { pub servicios: Vec<ServicioPublico>, pub barberos: Vec<BarberoPublico> }
/// Lo que ocupa a un barbero en una fecha, en minutos locales.
pub struct Ocupacion { pub permisos: Vec<Periodo>, pub ocupados: Vec<(u16, u16)>, pub citas: u32 }
pub struct NuevaCita { pub clave: Uuid, pub barbero: Uuid, pub servicio: Uuid, pub fecha: Fecha,
    pub inicio: u16, pub duracion_min: i32, pub precio: i64, pub confirmada: bool,
    pub nombre: String, pub apellido: String, pub celular: String, pub nota: String,
    pub autorizacion: &'static str }
pub struct Cita { pub barbero: String, pub servicio: String, pub fecha: Fecha, pub inicio: u16,
    pub inicio_utc: String, pub duracion_min: i32, pub precio: i64, pub confirmada: bool }
pub enum AltaDeCita { Creada(Cita), FranjaOcupada, Limite }

#[async_trait]
pub trait RepositorioReservas: Send + Sync {
    async fn local(&self, slug: &str) -> Result<Option<Local>, ErrorRepositorio>;
    async fn oferta(&self, local: Uuid) -> Result<Oferta, ErrorRepositorio>;
    async fn ocupacion(&self, local: Uuid, barbero: Uuid, fecha: Fecha, zona: &str)
        -> Result<Ocupacion, ErrorRepositorio>;
    async fn por_clave(&self, local: Uuid, clave: Uuid) -> Result<Option<Cita>, ErrorRepositorio>;
    async fn crear(&self, local: &Local, nueva: &NuevaCita) -> Result<AltaDeCita, ErrorRepositorio>;
}

#[async_trait]
pub trait VerificadorHumano: Send + Sync {
    /// `false` si el comprobante no sirve o el servicio no responde.
    async fn verificar(&self, comprobante: &str, ip: &str) -> bool;
}

// reservas.rs
pub const AUTORIZACION_VERSION: &str = "2026-12-26-borrador";
pub struct Portada { pub local: Local, pub recibe_reservas: bool, pub hoy: Fecha, pub oferta: Oferta }
pub struct SolicitudCita { pub clave: Uuid, pub servicio: Uuid, pub barbero: Option<Uuid>,
    pub fecha: String, pub hora: String, pub nombre: String, pub apellido: String,
    pub celular: String, pub nota: String, pub autoriza: bool, pub comprobante: String }
impl Reservas {
    pub fn new(repositorio: Arc<dyn RepositorioReservas>, humano: Arc<dyn VerificadorHumano>,
        reloj: Arc<dyn Reloj>) -> Self;
    pub async fn portada(&self, slug: &str) -> Result<Portada, ErrorAcceso>;
    pub async fn horas(&self, slug: &str, servicio: Uuid, barbero: Option<Uuid>, fecha: &str)
        -> Result<Vec<u16>, ErrorAcceso>;
    pub async fn reservar(&self, slug: &str, ip: &str, s: SolicitudCita) -> Result<Cita, ErrorAcceso>;
}
```

Variantes nuevas de `ErrorAcceso` (y su línea en `errores.rs`): `FranjaOcupada` (409 `franja_ocupada`), `NoRecibeReservas` (409 `no_recibe_reservas`), `FueraDeHorario` (422 `fuera_de_horario`), `LimiteDeCitas` (429 `limite_de_citas`), `DemasiadasPeticiones` (429 `demasiadas_peticiones`), `VerificacionFallida` (403 `verificacion_fallida`).

- [x] **Paso 1: pruebas que fallan** con un repositorio, un verificador y un reloj falsos. Lunes 2026-12-28, jornada 9:00–12:00, intervalo 30, servicio de 30:

| Prueba | Espera |
|---|---|
| Slug que no existe (o mal formado) | `NoEncontrada` |
| Barbería suspendida o vencida hace 6 días | portada con `recibe_reservas: false` y oferta vacía; `horas` y `reservar` dan `NoRecibeReservas` |
| Vencida hace 5 días | recibe |
| Barbero inactivo, sin jornadas o sin ese servicio | no está en la portada; pedirlo da `DatoNoValido("barbero")` |
| Servicio oculto o de otra barbería | `DatoNoValido("servicio")` |
| Ahora 9:00, anticipación 60 | primera hora 10:30 (10:00 no es posterior) |
| Fecha a 46 días o pasada | `horas` vacía; `reservar` da `FueraDeHorario` |
| Sin `barbero`, dos con horas distintas | unión |
| `reservar` una hora ocupada | `FranjaOcupada` |
| `reservar` 9:15 o dentro del descanso o de un permiso | `FueraDeHorario` |
| `autoriza: false` | `DatoNoValido("autorizacion")` y no se llama al verificador |
| Celular «123», nombre vacío, nota de 201 | `DatoNoValido` con `celular`, `nombre`, `nota` |
| Verificador dice no | `VerificacionFallida` y nada creado |
| Clave ya usada | la misma cita, sin llamar al verificador |
| «Cualquiera» y el primero devuelve `FranjaOcupada` | se crea con el siguiente |
| Repositorio devuelve `Limite` | `LimiteDeCitas` |
| Barbería que no confirma sola | `confirmada: false` |
| Precio y duración | los del catálogo |

- [x] **Paso 2:** `cargo test -p application --test reservas`. Espera: no compila.
- [x] **Paso 3:** implementar. Orden de `reservar`: barbería por slug → `por_clave` (si está, devolverla) → recibe reservas → validar datos → verificar humano → calcular libres por barbero → `candidatos` → `crear` uno a uno hasta que no sea `FranjaOcupada`. Las libres de un barbero:

```rust
franjas_libres(&Consulta {
    fecha,
    jornadas: &barbero.jornadas,
    permisos: &ocupacion.permisos,
    ocupados: &ocupacion.ocupados,
    duracion,
    intervalo,
    ahora: self.reloj.ahora(&local.zona_horaria, local.anticipacion_min),
})
```

Si `candidatos` queda vacío: recalcular sin `ocupados`; si la hora aparece, `FranjaOcupada`; si no, `FueraDeHorario`. En `RelojSistema::ahora`, sumar `adelanto_min` al instante antes de pasarlo a la zona, con prueba: `2026-12-26T04:30:00Z` + 60 en Bogotá es (2026-12-26, 30).

- [x] **Paso 4:** pasan. Commit `feat: agregar caso de uso de reservas`.

### Task 5: Adaptadores: PostgreSQL público y Turnstile

**Files:** Create `infrastructure/src/postgres/publico.rs`, `infrastructure/src/turnstile.rs`, `infrastructure/tests/{reservas,turnstile}.rs`; modify `infrastructure/src/{postgres,lib}.rs`, `infrastructure/Cargo.toml` (dev: `tokio` con `net`, `io-util`).

**Produces:** `RepositorioPublico::new(PgPool)` (tipo aparte de `RepositorioPostgres`, para no mezclar pools); `Turnstile::new(secreto: String)` y `Turnstile::en(url: String, secreto: String)`.

- [ ] **Paso 1: pruebas que fallan** (`#[sqlx::test(migrations = "../../migrations")]`, conectando con `parce_publico` como en `tests/catalogo.rs` con `parce_app`):
  - `local` por slug; `None` si no existe.
  - `oferta` no trae ocultos ni inactivos.
  - `ocupacion` devuelve en minutos de Bogotá una cita guardada en UTC, los permisos aprobados del barbero y de toda la barbería, y ninguno pendiente.
  - `crear` guarda cliente, cita y auditoría sin datos personales; otra reserva del mismo celular con otro nombre no cambia la ficha.
  - Dos `crear` simultáneas (`tokio::join!`) a la misma hora: una `Creada`, otra `FranjaOcupada` (RNF-01).
  - Cuatro simultáneas del mismo celular, horas distintas: tres `Creada`, una `Limite`.
  - Dos simultáneas con la misma clave: la misma cita.
  - `por_clave` de otra barbería: `None`.
  - Turnstile: con un `TcpListener` local que responde `{"success":true}` → `true`; `{"success":false}`, 500 o puerto cerrado → `false`.

- [ ] **Paso 2:** fallan por no compilar.
- [ ] **Paso 3:** implementar. Cada método abre una transacción y fija `app.barberia_id` (`local` fija `app.slug`). `crear`, en este orden:

```sql
-- 1. Serializa las reservas de un celular en esta barbería.
SELECT pg_advisory_xact_lock(hashtextextended($1, 0))   -- $1 = "{barberia}:{celular}"
-- 2. ¿Ya está esta clave? Si sí, devolver esa cita.
-- 3. Citas futuras del celular (>= 3 → Limite).
SELECT count(*) AS "total!" FROM cita c JOIN cliente k ON k.id = c.cliente_id
WHERE c.barberia_id = $1 AND k.celular = $2 AND lower(c.periodo) > now()
  AND c.estado IN ('reservada', 'confirmada')
-- 4. La ficha se crea solo si no existe; nunca se cambia.
INSERT INTO cliente (barberia_id, nombre, apellido, celular) VALUES ($1, $2, $3, $4)
ON CONFLICT (barberia_id, celular) DO NOTHING
SELECT id FROM cliente WHERE barberia_id = $1 AND celular = $2
-- 5. La cita. $5 fecha (texto), $6 minuto, $7 duración, $8 zona.
INSERT INTO cita (..., periodo, ...) VALUES (...,
  tstzrange(
    ($5::text::date + make_interval(mins => $6)) AT TIME ZONE $8,
    ($5::text::date + make_interval(mins => $6 + $7)) AT TIME ZONE $8), ...)
```

El error `23P01` (exclusión) es `FranjaOcupada`; `23505` sobre `(barberia_id, clave)` devuelve `por_clave`. Auditoría `cita_creada` con `{"id": …}`. `inicio_utc`: `to_char(lower(periodo) AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"')`.

`Turnstile::verificar`: `POST` JSON `{secret, response, remoteip}` a `https://challenges.cloudflare.com/turnstile/v0/siteverify`, 5 s de tope; solo `success: true` es `true`. El error se anota sin el comprobante ni la IP.

- [ ] **Paso 4:** pasan. Commit `feat: agregar adaptadores de reservas y Turnstile`.

### Task 6: Rutas públicas y límite por IP

**Files:** Create `api/src/{publico,limite}.rs`, `api/tests/publico.rs`; modify `api/src/{lib,main,openapi}.rs`, los `api::app(...)` de `api/tests/*.rs`, `backend/openapi.json`, `web/src/api/{esquema.d.ts,tipos.ts}`.

**Produces:** `api::app(identidades, administracion, catalogo, permisos, reservas: Arc<Reservas>, cabecera_ip: Option<String>)`; tipos web `PortadaPublica`, `HorasLibres`, `CitaCreada`.

| Método y ruta | Cuerpo / respuesta |
|---|---|
| `GET /v1/publico/barberias/{slug}` | `{nombre, whatsapp, moneda, hoy, recibe_reservas, servicios[], barberos[{id,nombre,color,descripcion,foto,servicios[]}]}` |
| `GET …/{slug}/disponibilidad?servicio&barbero&fecha` | `{horas: ["09:00"]}` |
| `POST …/{slug}/citas` + `Idempotency-Key` (UUID) | `{servicio, barbero?, fecha, hora, nombre, apellido, celular, nota, autoriza, turnstile}` → 201 `{barbero, servicio, fecha, hora, inicio_utc, duracion_min, precio, confirmada}` |

- [ ] **Paso 1: pruebas que fallan.** `limite.rs`:

```rust
#[test]
fn deja_pasar_hasta_el_tope_y_vuelve_a_abrir_al_salir_de_la_ventana() {
    let limite = Limitador::new(2, Duration::from_secs(60));
    let inicio = Instant::now();
    assert!(limite.permitir("a", inicio));
    assert!(limite.permitir("a", inicio));
    assert!(!limite.permitir("a", inicio + Duration::from_secs(59)));
    assert!(limite.permitir("b", inicio));
    assert!(limite.permitir("a", inicio + Duration::from_secs(61)));
}
```

`tests/publico.rs` (base real, verificador falso que acepta solo `"ok"`): recorrido completo (portada → horas → 201 → la hora ya no está); misma clave → 201 con lo mismo; sin clave → 422 `dato_no_valido` campo `clave`; comprobante malo → 403; slug inexistente → 404; suspendida → portada 200 y horas 409; servicio de otra barbería → 422; ninguna respuesta contiene nombres, celular ni motivo; el undécimo `POST` desde una IP → 429 `demasiadas_peticiones` y otra IP pasa; con `cabecera_ip = None` un `x-forwarded-for` inventado no cambia el conteo.

- [ ] **Paso 2:** fallan.
- [ ] **Paso 3:** implementar.

```rust
pub struct Limitador { tope: usize, ventana: Duration, marcas: Mutex<HashMap<String, VecDeque<Instant>>> }

impl Limitador {
    pub fn new(tope: usize, ventana: Duration) -> Self { /* … */ }

    pub fn permitir(&self, clave: &str, ahora: Instant) -> bool {
        let mut marcas = self.marcas.lock().unwrap_or_else(PoisonError::into_inner);
        let vigente = |t: &Instant| ahora.saturating_duration_since(*t) < self.ventana;
        // Para que las IP de paso no se acumulen sin fin.
        if marcas.len() >= 10_000 {
            marcas.retain(|_, m| m.back().is_some_and(vigente));
        }
        let cola = marcas.entry(clave.to_owned()).or_default();
        while cola.front().is_some_and(|t| !vigente(t)) {
            cola.pop_front();
        }
        let cabe = cola.len() < self.tope;
        if cabe {
            cola.push_back(ahora);
        }
        cabe
    }
}
```

La IP: si hay `cabecera_ip`, su valor; si no, `ConnectInfo<SocketAddr>` de `Extensions`; si tampoco, `"desconocida"`. `main.rs` sirve con `into_make_service_with_connect_info::<SocketAddr>()`, crea el pool con `PUBLICO_DATABASE_URL` y exige `TURNSTILE_SECRET`. Límites: `Limitador::new(10, 600 s)` para `POST`, `Limitador::new(60, 60 s)` para los dos `GET`.

- [ ] **Paso 4:** pasan; actualizar contrato y tipos. Commit `feat: exponer las rutas públicas de reserva`.

### Task 7: Página de reserva

**Files:**
- Create: `web/src/features/reserva/{Reservar,Opciones,Cuando,Datos,Tiquete,Bloqueo,Turnstile}.tsx`, `{textos,textos.test}.ts`, `Reservar.test.tsx`, `web/src/features/reserva/Privacidad.tsx`
- Modify: `web/src/App.tsx` (la ruta `/b/:slug` y `/privacidad` con su propio encabezado, sin la marca ni sesión), `web/src/api/cliente.ts` (`token: string | null`), `web/.env.example` (`VITE_TURNSTILE_SITE_KEY`)

**Produces:**

```ts
// textos.ts
export function pesos(valor: number, moneda: string): string;          // "$ 20.000"
export function diasDesde(hoy: string): { fecha: string; corto: string; numero: number; largo: string }[]; // 46
export function porJornada(horas: string[]): { titulo: 'Mañana' | 'Tarde'; horas: string[] }[];
export function enlaceWhatsapp(numero: string, texto: string): string; // 10 dígitos con 3 → 57
export function calendario(cita: CitaCreada, barberia: string): string; // texto .ics en UTC
```

Las horas se muestran con `hora12` de `features/horario/horas`. La clave de idempotencia es `crypto.randomUUID()`, una por intento: se renueva al cambiar servicio, barbero, día u hora, y se conserva al reintentar lo mismo.

- [ ] **Paso 1: pruebas que fallan.** `textos.test.ts`: 46 días desde «2026-12-26» (el primero «Hoy», el último 2027-02-09); 11:40 es mañana y 14:00 tarde; `https://wa.me/573001234567?text=…`; el `.ics` de 30 min desde `2026-12-29T20:00:00Z` tiene `DTSTART:20261229T200000Z` y `DTEND:20261229T203000Z` y escapa comas. `Reservar.test.tsx` (con `fetch` simulado):
  - Cada paso aparece al completar el anterior.
  - Elegir todo, autorizar y confirmar envía el cuerpo y `Idempotency-Key` esperados y muestra «Tu cita quedó lista».
  - `confirmada: false` muestra «Solicitud enviada».
  - `franja_ocupada`: aviso, horas pedidas de nuevo y datos intactos.
  - Sin autorización: «Marca la autorización para poder reservar.» y no se envía.
  - Día sin horas, `recibe_reservas: false`, 404, `limite_de_citas` con botón de WhatsApp.
  - La página no pide sesión.

- [ ] **Paso 2:** fallan.
- [ ] **Paso 3:** implementar según el prototipo: encabezado con iniciales y nombre de la barbería y `ControlTema`; secciones numeradas; tarjetas como `radio`; tira de días; horas en tres columnas; resumen `sticky bottom-0`; tiquete con línea de corte; foto del barbero desde `/v1/fotos/{foto}` o iniciales con su color (la paleta de `features/equipo`). Al aparecer un paso, `scrollIntoView` (suave solo sin `prefers-reduced-motion`). `Turnstile.tsx` carga `https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit` una vez, pinta el widget y entrega el comprobante por `onToken`; tras cada envío fallido se reinicia, porque sirve una sola vez. Sin `VITE_TURNSTILE_SITE_KEY`, en desarrollo se usa `1x00000000000000000000AA`; en producción se avisa que no se puede reservar. `/privacidad`: «La política de tratamiento todavía no está publicada.»
- [ ] **Paso 4:** pasan; `npm run lint && npm run build`; capturas a 360 px en claro y oscuro comparadas con el prototipo. Commit `feat: agregar la página de reserva`.

### Task 8: Enlace y QR en Ajustes

**Files:** Create `web/src/features/ajustes/PaginaDeReservas.tsx` y su prueba; modify `Ajustes.tsx`, `web/package.json`.

- [ ] `npm install qrcode-generator`.
- [ ] Prueba: muestra `{origin}/b/el-corte`; «Copiar enlace» llama a `navigator.clipboard.writeText` y avisa «Enlace copiado»; hay un botón «Descargar QR» y una imagen con nombre «Código QR de la página de reservas».
- [ ] Implementar la sección «Tu página de reservas» del prototipo, debajo del formulario. El QR en pantalla es un SVG hecho con `qr.isDark(y, x)`; la descarga pinta los mismos módulos en un `canvas` de 1024 px, fondo blanco y margen de 4 módulos, y baja `qr-{slug}.png`. Sin portapapeles disponible, se avisa «Copia el enlace a mano».
- [ ] Pasa. Commit `feat: compartir el enlace y el QR de reservas`.

### Task 9: Prueba de extremo a extremo y CI

**Files:** Create `web/playwright.config.ts`, `web/e2e/reservar.spec.ts`, `web/e2e/sembrar.sql`; modify `web/package.json` (`"e2e": "playwright test"`), `web/vite.config.ts` (que Vitest ignore `e2e/**`), `.github/workflows/ci.yml`, `.gitignore` (`test-results/`, `playwright-report/`), `README.md`.

- [ ] `sembrar.sql`: barbería `e2e` al día, `intervalo_min 30`, `anticipacion_min 0`, sede, un barbero activo con jornada los siete días de 00:00 a 23:30 y un servicio visible. Idempotente (`ON CONFLICT DO NOTHING` con identificadores fijos).
- [ ] Prueba, con el dispositivo `Pixel 7`: abrir `/b/e2e` → servicio → «Cualquiera» → el día de mañana → primera hora → datos (celular aleatorio de 10 dígitos que empieza por 3) → autorizar → «Confirmar reserva» → se ve «Tu cita quedó lista».
- [ ] `playwright.config.ts`: `baseURL http://localhost:5173`, `webServer: { command: 'npm run dev', reuseExistingServer: true }`. La API la levanta quien corre la prueba.
- [ ] CI: trabajo `e2e` con PostgreSQL 18, `crear_base.sql`, `sqlx migrate run`, `psql -f web/e2e/sembrar.sql`, `cargo run -p api` en segundo plano (con `FIREBASE_PROJECT_ID=e2e`, `TURNSTILE_SECRET` de prueba, las tres URL y `PORT=8080`), `VITE_FIREBASE_*` de relleno, `npx playwright install --with-deps chromium` y `npm run e2e`.
- [ ] Correr en local contra la API en 8081. Commit `test: reservar de extremo a extremo en un celular`.

---

## Cierre

- [ ] Verificación completa: `cargo fmt --all -- --check`, `clippy`, `cargo test`, cobertura de `domain`, `cargo deny check`, `npm run lint`, `npm test`, `npm run build`, `npm audit --audit-level=high`, `npm run e2e`.
- [ ] Marcar el plan, subir `feature/reservas` y entregar el enlace del pull request. El usuario lo crea.
