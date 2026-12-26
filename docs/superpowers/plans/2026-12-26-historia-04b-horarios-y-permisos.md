# Historia 4, segunda tanda: horarios, permisos y horas libres, Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: use superpowers:executing-plans. Los pasos usan casillas (`- [ ]`).

**Goal:** que el dueño ponga el horario de cada barbero y administre días libres y permisos, que el barbero los consulte y los pida, y que el dominio calcule las horas libres.

**Architecture:** igual que la primera tanda. Reglas puras en `domain` (`horario`, `permiso`, `disponibilidad`), casos de uso en `Catalogo` (horario) y en `Permisos` (nuevo), PostgreSQL con RLS, rutas `/v1/barberias/{id}/…` y pantallas en `web/src/features/{horario,permisos}`.

**Tech Stack:** Rust, Axum, SQLx, PostgreSQL 18, utoipa, React, Vite, Tailwind, Vitest.

**Spec:** [07b](../specs/2026-12-26-07b-catalogo-horarios-design.md) (RF-29 y RF-30). **Pantallas aprobadas:** `docs/prototipos/07b/horarios.html`.

**Fuera de este plan:** reservar (07c); citas afectadas y su reasignación (07d, RF-31); avisos push (spec 12).

## Global Constraints

- TDD en dominio y casos de uso: primero la prueba que falla.
- `domain` sin dependencias; las capas apuntan hacia adentro.
- Cada caso de uso comprueba el permiso y niega por defecto.
- Cada tabla nueva lleva `barberia_id` y Row Level Security.
- Cada cambio queda en `auditoria` dentro de la misma transacción, sin datos personales (RS-03): ni motivo ni respuesta.
- Nada de permisos se borra. Motivo y respuesta: hasta 200 caracteres. El campo del motivo advierte que no se escriban datos de salud.
- Horario: salida después de entrada; descanso dentro del horario; un descanso por día.
- Interfaz a 360 px, controles de 44 px o más, temas claro y oscuro, iconos SVG o badges, sin emojis; horas en formato de 12 horas.
- Antes de cada commit: `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings` y `cargo test`; en web, `npm run lint`, `npm test` y `npm run build`.
- La base local escucha en el puerto 5433 y la API local corre en el 8081.

## Decisiones de este plan

1. Las horas son minutos desde medianoche en el dominio y en la base; en la API, texto `HH:MM`. No hay turnos que crucen medianoche.
2. El día de la semana va de 0 (lunes) a 6 (domingo). Un día sin jornada es libre.
3. El horario viaja dentro de cada barbero (`GET /barberos`); `PUT /barberos/{bid}/horario` reemplaza la semana entera.
4. El historial muestra «El dueño» o el nombre del barbero, no la cuenta que actuó (el prototipo ponía un nombre): así no hay que abrir la tabla de usuarios. La cuenta queda en la base y en `auditoria`.
5. Aprobar y anular se guardan por separado, para no perder quién aprobó.
6. «Desde hoy» se mide con la fecha en la zona de la barbería.
7. Las horas libres se calculan en el dominio; no tienen ruta hasta 07c.

---

### Task 1: Esquema `0004`

**Files:** Create `backend/migrations/0004_horarios.sql`, `backend/crates/infrastructure/tests/esquema_horarios.rs`.

**Produces:**

```sql
CREATE TABLE jornada (
  barberia_id    uuid NOT NULL,
  barbero_id     uuid NOT NULL,
  dia            smallint NOT NULL CHECK (dia BETWEEN 0 AND 6),
  entrada        smallint NOT NULL CHECK (entrada BETWEEN 0 AND 1439),
  salida         smallint NOT NULL CHECK (salida BETWEEN 0 AND 1439),
  descanso_desde smallint,
  descanso_hasta smallint,
  PRIMARY KEY (barbero_id, dia),
  FOREIGN KEY (barbero_id, barberia_id) REFERENCES barbero (id, barberia_id),
  CHECK (salida > entrada),
  CHECK ((descanso_desde IS NULL) = (descanso_hasta IS NULL)),
  CHECK (descanso_desde >= entrada AND descanso_hasta <= salida AND descanso_hasta > descanso_desde)
);

CREATE TABLE permiso (
  id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  barberia_id    uuid NOT NULL REFERENCES barberia (id),
  barbero_id     uuid,            -- nulo: toda la barbería
  desde          date NOT NULL,
  hasta          date NOT NULL,
  hora_desde     smallint,
  hora_hasta     smallint,
  motivo         text NOT NULL DEFAULT '' CHECK (char_length(motivo) <= 200),
  estado         text NOT NULL CHECK (estado IN ('pendiente','aprobado','rechazado','anulado')),
  respuesta      text NOT NULL DEFAULT '' CHECK (char_length(respuesta) <= 200),
  solicitado_por uuid NOT NULL REFERENCES usuario (id),
  solicitado_en  timestamptz NOT NULL DEFAULT now(),
  respondido_por uuid REFERENCES usuario (id),
  respondido_en  timestamptz,
  anulado_por    uuid REFERENCES usuario (id),
  anulado_en     timestamptz,
  FOREIGN KEY (barbero_id, barberia_id) REFERENCES barbero (id, barberia_id),
  CHECK (hasta >= desde),
  CHECK ((hora_desde IS NULL) = (hora_hasta IS NULL)),
  CHECK (hora_desde IS NULL OR (desde = hasta AND hora_hasta > hora_desde
         AND hora_desde >= 0 AND hora_hasta <= 1439))
);
CREATE INDEX permiso_barberia ON permiso (barberia_id, desde);
```

RLS: `jornada` se ve con la barbería y la escribe el dueño (`ctx_dueno()`). `permiso`: el dueño ve y escribe todos; el barbero ve los suyos y los de toda la barbería, crea solo los suyos en `pendiente` a su nombre, y solo cambia uno suyo que esté `pendiente` para dejarlo `anulado`. Permisos de `parce_app`: `SELECT, INSERT, DELETE` en `jornada`; `SELECT, INSERT` en `permiso` y `UPDATE (estado, respuesta, respondido_por, respondido_en, anulado_por, anulado_en)`.

- [x] Prueba con `parce_app` y dos barberías: sin contexto no se ve nada; A no ve B; sin `app.dueno` no se escribe `jornada`; un barbero no crea un permiso aprobado, ni de otro, ni de toda la barbería; no aprueba el suyo; sí retira el pendiente; no ve el de otro barbero y sí el de toda la barbería; no hay `DELETE` sobre `permiso`.
- [x] Falla, se escribe la migración, pasa; `sqlx migrate run`.
- [x] Commit `feat: agregar esquema de horarios y permisos`.

### Task 2: Dominio

**Files:** Create `backend/crates/domain/src/{horario,permiso,disponibilidad}.rs`; modify `domain/src/{fecha,lib}.rs`.

**Produces:**

```rust
pub struct Jornada { pub dia: u8, pub entrada: u16, pub salida: u16, pub descanso: Option<(u16, u16)> }
pub fn leer_hora(texto: &str) -> Option<u16>;          // "09:30" -> 570
pub fn texto_hora(minutos: u16) -> String;
pub fn semana_valida(jornadas: &[Jornada]) -> bool;    // cada una válida y sin días repetidos
impl Fecha { pub fn dia_semana(self) -> u8; }          // 0 = lunes

pub struct Periodo { pub desde: Fecha, pub hasta: Fecha, pub horas: Option<(u16, u16)> }
impl Periodo { pub fn valido(&self) -> bool; }
pub enum EstadoPermiso { Pendiente, Aprobado, Rechazado, Anulado }   // codigo(), desde_codigo()
pub enum AccionPermiso { Aprobar, Rechazar, Anular, Retirar }
/// `None` si la acción no aplica en ese estado.
pub fn tras(estado: EstadoPermiso, accion: AccionPermiso) -> Option<EstadoPermiso>;

pub struct Consulta<'a> {
    pub fecha: Fecha, pub jornadas: &'a [Jornada], pub permisos: &'a [Periodo], // solo aprobados
    pub ocupados: &'a [(u16, u16)], pub duracion: u16, pub intervalo: u16,
    pub ahora: (Fecha, u16),
}
pub fn franjas_libres(c: &Consulta) -> Vec<u16>;
```

`tras`: `Pendiente` + `Aprobar`/`Rechazar`/`Retirar`; `Aprobado` + `Anular`; lo demás, `None`.

- [x] Pruebas, primero:
  - `leer_hora`: `00:00`, `23:59`; rechaza `24:00`, `9:00`, `09:60`, vacío;
  - semana: salida igual o antes de la entrada, descanso fuera o invertido y día repetido son inválidos;
  - `dia_semana`: 1970-01-01 es 3 y 2026-12-28 es 0;
  - periodo: horas solo en un día y en orden;
  - `tras`: la tabla completa de 4 estados por 4 acciones;
  - franjas: se cuentan desde la entrada y desde el fin del descanso; el servicio cabe justo al final; no toca el descanso, un permiso por horas ni un ocupado; un permiso de días cierra el día; día sin jornada, vacío; hoy no ofrece horas pasadas y un día pasado, ninguna; con `intervalo` 0 o `duracion` 0 no se cuelga y devuelve vacío.
- [x] Fallan, se implementa, pasan; `cargo llvm-cov -p domain --fail-under-lines 90`.
- [x] Commit `feat: agregar reglas de horarios, permisos y horas libres`.

### Task 3: Casos de uso

**Files:** Create `application/src/{permisos,puertos_permisos}.rs`, `application/tests/permisos.rs`; modify `application/src/{catalogo,puertos_catalogo,identidad,lib}.rs`, `application/tests/catalogo.rs`.

**Consumes:** Task 2.

**Produces:**

```rust
// Miembro suma `pub hoy: Fecha`, calculado con Reloj en la zona de la barbería.
// Barbero suma `pub horario: Vec<Jornada>`.
impl Catalogo {
    pub async fn cambiar_horario(&self, token: &str, barberia: Uuid, id: Uuid, semana: Vec<Jornada>)
        -> Result<Barbero, ErrorAcceso>;               // solo dueño; DatoNoValido("horario")
}
// RepositorioCatalogo suma:
async fn cambiar_horario(&self, m: &Miembro, id: Uuid, semana: &[Jornada]) -> Result<bool, ErrorRepositorio>;

pub struct Permiso {
    pub id: Uuid, pub barbero: Option<(Uuid, String)>, pub periodo: Periodo, pub motivo: String,
    pub estado: EstadoPermiso, pub respuesta: String, pub es_mio: bool,
    pub pedido_por_dueno: bool,
    pub solicitado_en: String, pub respondido_en: Option<String>, pub anulado_en: Option<String>, // RFC 3339
}
pub struct DatosPermiso { pub barbero: Option<Uuid>, pub periodo: Periodo, pub motivo: String }
#[async_trait]
pub trait RepositorioPermisos: Send + Sync {
    async fn permisos(&self, m: &Miembro) -> Result<Vec<Permiso>, ErrorRepositorio>;
    async fn ficha_propia(&self, m: &Miembro) -> Result<Option<Uuid>, ErrorRepositorio>;
    /// `None` si el barbero no es de la barbería.
    async fn crear_permiso(&self, m: &Miembro, d: &DatosPermiso, estado: EstadoPermiso)
        -> Result<Option<Uuid>, ErrorRepositorio>;
    /// Cambia solo si sigue en `desde`; `false` si otro se adelantó.
    async fn responder_permiso(&self, m: &Miembro, id: Uuid, desde: EstadoPermiso, hacia: EstadoPermiso,
        respuesta: &str) -> Result<bool, ErrorRepositorio>;
}
impl Permisos {
    pub async fn listar(&self, token, barberia) -> Result<Vec<Permiso>, ErrorAcceso>;
    pub async fn crear(&self, token, barberia, datos: DatosPermiso) -> Result<Permiso, ErrorAcceso>;
    pub async fn responder(&self, token, barberia, id, accion: AccionPermiso, respuesta: &str)
        -> Result<Permiso, ErrorAcceso>;
}
// ErrorAcceso suma PermisoYaRespondido.
```

Reglas: el dueño crea `Aprobado`, para cualquiera o para toda la barbería, con fechas pasadas si quiere. El barbero crea `Pendiente` y solo para su ficha (`barbero` distinto o vacío: `SinPermiso`; sin ficha: `SinPermiso`), con `desde >= hoy` (`DatoNoValido("fechas")`). `Aprobar`, `Rechazar` y `Anular` son del dueño; `Retirar`, solo del barbero sobre el suyo. Un permiso que no está en la lista del miembro es `NoEncontrada`. Si `tras` da `None` o `responder` da `false`: `PermisoYaRespondido`.

- [x] Pruebas con puertos simulados: cada regla anterior; motivo o respuesta de 201 caracteres; horas en varios días (`horas`); dos respuestas seguidas; el barbero no cambia horarios.
- [x] Fallan, se implementa, pasan.
- [x] Commit `feat: agregar casos de uso de horarios y permisos`.

### Task 4: PostgreSQL

**Files:** Create `infrastructure/src/postgres/permisos.rs`, `infrastructure/tests/permisos.rs`; modify `infrastructure/src/postgres{,/catalogo,/admin}.rs`, `infrastructure/tests/catalogo.rs`, `backend/.sqlx/`.

**Consumes:** puertos de la Task 3. Las fechas viajan como días desde 1970, como `paga_hasta` en `postgres/admin.rs`.

- [x] Pruebas: la semana se reemplaza completa y llega en `barberos`; ficha inexistente da `false`; crear y listar un permiso de un barbero y de toda la barbería; un barbero ajeno da `None`; dos `responder` simultáneos: solo uno gana; anular conserva `respondido_en`; el barbero retira el suyo; cada escritura audita sin motivo ni respuesta.
- [x] Fallan, se implementa, pasan.
- [x] Commit `feat: agregar repositorio de horarios y permisos`.

### Task 5: API, OpenAPI y tipos

**Files:** Create `api/src/permisos.rs`, `api/tests/permisos.rs`; modify `api/src/{catalogo,lib,openapi,main,errores}.rs`, `api/tests/{rutas,aislamiento,admin,catalogo}.rs`, `backend/openapi.json`, `web/src/api/{esquema.d.ts,tipos.ts}`.

| Ruta | Cuerpo | Respuesta |
|---|---|---|
| `PUT /barberos/{bid}/horario` | `{jornadas: [{dia, entrada, salida, descanso_desde?, descanso_hasta?}]}` | barbero |
| `GET /permisos` | | lista |
| `POST /permisos` | `{barbero_id?, desde, hasta, hora_desde?, hora_hasta?, motivo}` | 201, permiso |
| `PATCH /permisos/{pid}` | `{accion: "aprobar"\|"rechazar"\|"anular"\|"retirar", respuesta?}` | permiso |

`BarberoRespuesta` suma `horario: JornadaDato[]`. `PermisoRespuesta`: `{id, barbero_id?, barbero?, desde, hasta, hora_desde?, hora_hasta?, motivo, estado, respuesta, es_mio, pedido_por_dueno, solicitado_en, respondido_en?, anulado_en?}`. Errores: `permiso_ya_respondido` (409); campos `horario`, `fechas`, `horas`, `motivo`, `respuesta`, `barbero_id`.

- [x] Pruebas de punta a punta: el dueño pone horario y registra un permiso; el barbero pide, el dueño aprueba y la segunda respuesta da 409; el barbero no aprueba ni cambia horarios (403); sin token, 401; en cada ruta nueva, el dueño de otra barbería recibe 404 sin datos; hora o fecha mal escrita da 422 con su campo.
- [x] Fallan, se implementa, pasan; `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato` y `npm run api:tipos`.
- [x] Commit `feat: agregar rutas de horarios y permisos`.

### Task 6: Pantallas de horario

**Files:** Create `web/src/features/horario/{Horario,Dia,Semana}.tsx`, `horario/{horas.ts,horas.test.ts,Horario.test.tsx}`; modify `App.tsx`, `features/equipo/{Ficha,Barberos,Insignias}.tsx`, `features/panel/Panel.tsx`, `componentes/Mensaje.tsx`, `index.css`.

**Produces:** `hora12("19:00") -> "7:00 p. m."`; `<Semana jornadas color alTocar? />`; rutas `/b/:slug/barberos/:bid/horario`, `…/horario/:dia` y `/b/:slug/horario` (mi horario, solo lectura).

- [x] Pruebas: `hora12` a medianoche, mediodía y tarde; la semana muestra «Libre»; el botón de carga rápida envía seis días 09:00 a 19:00; guardar un día conserva los demás y copia a los marcados; apagar «Trabaja este día» lo quita; el error muestra su mensaje sin perder lo escrito; el barbero no puede editar; la lista marca «Sin horario»; el primer uso pide los horarios que faltan.
- [x] Fallan, se implementa como el prototipo, pasan.
- [x] Commit `feat: agregar pantallas de horario`.

### Task 7: Pantallas de permisos

**Files:** Create `web/src/features/permisos/{Permisos,Permiso,FormPermiso}.tsx`, `permisos/{textos.ts,textos.test.ts,Permisos.test.tsx}`; modify `App.tsx`, `features/panel/Panel.tsx`, `componentes/Mensaje.tsx`, `README.md` si cambia cómo se ejecuta.

**Produces:** `cuando(permiso) -> "Viernes 8 de enero" | "Del 18 al 22 de enero" | "…, 2:00 p. m. a 4:00 p. m."`; `agrupar(permisos, hoy) -> {porResponder, proximos, anteriores}`; rutas `/b/:slug/permisos`, `…/nuevo`, `…/:pid`, que sirven a ambos roles.

- [x] Pruebas: `cuando` en los tres casos; `agrupar` con uno que termina hoy (sigue en próximos); el dueño ve la badge «N por responder»; registrar para toda la barbería por días y por horas envía lo correcto; aprobar y rechazar envían la respuesta; el 409 muestra «ya fue respondido»; anular y retirar piden confirmación; el barbero no ve «¿Para quién?» ni Aprobar; los estados vacíos.
- [x] Fallan, se implementa como el prototipo, pasan. Revisión en el navegador a 360 px en claro y oscuro.
- [x] Commit `feat: agregar pantallas de permisos`.

### Cierre

- [ ] `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo llvm-cov -p domain --fail-under-lines 90`, `cargo deny check`; en web, `npm run lint`, `npm test`, `npm run build`.
- [ ] Revisión de la rama.
- [ ] Subir `feature/horarios-permisos`; el usuario abre el pull request.
