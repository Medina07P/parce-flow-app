# Calificaciones: plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax. Cada tarea va con pruebas primero (superpowers:test-driven-development).

**Goal:** El cliente califica su cita atendida desde el enlace; el promedio y los comentarios se ven en público y el dueño los modera.

**Architecture:** Tabla `calificacion` (una fila por cita) protegida con RLS. Las reglas del plazo van en `domain`; el enlace de la cita gana una acción; un caso de uso nuevo sirve al panel. La web añade un componente de estrellas reutilizado en las cinco pantallas.

**Tech Stack:** Rust (axum, sqlx, PostgreSQL), React, Vite, Tailwind 4, Vitest, Playwright.

Spec: [12b](../specs/2026-12-30-12b-calificaciones-design.md). Pantallas: [prototipo](../../prototipos/12b/calificaciones.html). Rama: `feature/apariencia-cliente`.

## Global Constraints

- Estrellas 1 a 5; comentario hasta 280 caracteres; plazo 30 días desde la fecha de la cita; páginas de 10 en público y 20 en el panel.
- Las estrellas siempre cuentan; solo cuentan las de citas en `completada`.
- Nada público lleva apellido, celular ni comentarios ocultos.
- Texto de interfaz en español, de tú; iconos SVG; controles de 44 px.
- Sin Prettier en `web/`. `.gitignore` y `backend/.sqlx/` no van en los commits.
- `CARGO_TARGET_DIR=target/otra` si hay una API corriendo. Base local en el puerto 5433.
- Los commits terminan con `Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>`. Sin pull request.
- Contrato: `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato` y `npm run api:tipos`.

---

### Task 1: Reglas y tabla

**Files:**
- Create: `backend/crates/domain/src/calificacion.rs`, `backend/migrations/0014_calificaciones.sql`, `backend/crates/infrastructure/tests/esquema_calificaciones.rs`
- Modify: `backend/crates/domain/src/lib.rs`

**Interfaces (Produces):**
```rust
pub const PLAZO_CALIFICAR_DIAS: i32 = 30;
pub const MAX_COMENTARIO: usize = 280;
pub const POR_PAGINA_PUBLICA: i64 = 10;
pub const POR_PAGINA_PANEL: i64 = 20;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Calificable { Disponible, Hecha, Vencida, No }
/// `dias` son los que van desde la fecha de la cita hasta hoy, en la zona de la barbería.
pub fn calificable(estado: EstadoCita, dias: i32, ya: bool, recibe: bool) -> Calificable;
pub fn estrellas_validas(n: i64) -> bool;
/// Recortado; `None` si pasa de 280 o trae controles distintos del salto de línea.
pub fn leer_comentario(texto: &str) -> Option<String>;
```
Orden de `calificable`: no `Completada` → `No`; `ya` → `Hecha`; `!recibe` → `No`; `dias > 30` → `Vencida`; si no, `Disponible`.

- [ ] Pruebas de `calificable` (cada estado; días 0, 30 y 31; ya hecha aunque haya vencido o no reciba), `estrellas_validas` (0, 1, 5, 6) y `leer_comentario` (vacío, 280 «ñ», 281, con `\u{7}`). Ver que fallan y luego implementar.
- [ ] Migración:

```sql
-- Calificaciones (spec 12b): una por cita.
CREATE TABLE calificacion (
  cita_id     uuid PRIMARY KEY REFERENCES cita (id),
  barberia_id uuid NOT NULL REFERENCES barberia (id),
  barbero_id  uuid NOT NULL,
  estrellas   smallint NOT NULL CHECK (estrellas BETWEEN 1 AND 5),
  -- Primer nombre; vacío si se anonimizó al cliente.
  nombre      text NOT NULL CHECK (char_length(nombre) <= 60),
  comentario  text NOT NULL DEFAULT '' CHECK (char_length(comentario) <= 280),
  creada_en   timestamptz NOT NULL DEFAULT now(),
  oculta_en   timestamptz,
  oculta_por  uuid REFERENCES usuario (id),
  FOREIGN KEY (barbero_id, barberia_id) REFERENCES barbero (id, barberia_id)
);
CREATE INDEX calificacion_barbero ON calificacion (barberia_id, barbero_id, creada_en DESC);
ALTER TABLE calificacion ENABLE ROW LEVEL SECURITY;

GRANT SELECT, INSERT (cita_id, barberia_id, barbero_id, estrellas, nombre, comentario)
  ON calificacion TO parce_publico;
GRANT SELECT, UPDATE (oculta_en, oculta_por) ON calificacion TO parce_app;

CREATE POLICY publico_ver ON calificacion FOR SELECT TO parce_publico
  USING (barberia_id = ctx_barberia());
-- Solo la cita cuyo código se presentó, atendida y con su mismo barbero.
CREATE POLICY publico_crear ON calificacion FOR INSERT TO parce_publico
  WITH CHECK (barberia_id = ctx_barberia()
    AND cita_id::text = current_setting('app.cita', true)
    AND EXISTS (SELECT 1 FROM cita c WHERE c.id = cita_id
      AND c.barbero_id = calificacion.barbero_id
      AND c.estado = 'completada' AND c.anonimizada_en IS NULL));
CREATE POLICY equipo_ver ON calificacion FOR SELECT TO parce_app
  USING (barberia_id = ctx_barberia() AND ctx_atiende(barbero_id));
CREATE POLICY dueno_ocultar ON calificacion FOR UPDATE TO parce_app
  USING (barberia_id = ctx_barberia() AND ctx_dueno())
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno());

CREATE FUNCTION calificacion_olvida_cliente() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  UPDATE calificacion SET nombre = '', comentario = '' WHERE cita_id = NEW.id;
  RETURN NEW;
END $$;
CREATE TRIGGER cita_olvida_calificacion AFTER UPDATE OF anonimizada_en ON cita
  FOR EACH ROW WHEN (NEW.anonimizada_en IS NOT NULL)
  EXECUTE FUNCTION calificacion_olvida_cliente();

CREATE POLICY publico_auditar_calificacion ON auditoria FOR INSERT TO parce_publico
  WITH CHECK (barberia_id = ctx_barberia() AND usuario_id IS NULL AND accion = 'cita_calificada');
```

- [ ] Pruebas de esquema (con los ayudantes de `esquema_pagina.rs`): el público no califica una cita sin atender, ni otra distinta de `app.cita`, ni con otro barbero; no puede `UPDATE`; el barbero ve solo las suyas y no oculta; el dueño de otra barbería no ve ninguna; anonimizar vacía nombre y comentario y conserva las estrellas.
- [ ] `sqlx migrate run && cargo test -p domain -p infrastructure`. Commit `feat: reglas y tabla de las calificaciones`.

### Task 2: Calificar desde el enlace

**Files:** Modify `application/src/{enlace.rs,lib.rs}` y el error en `ErrorAcceso`, `infrastructure/src/postgres/enlace.rs`, `api/src/{enlace.rs,publico.rs,errores.rs}`; tests `application/tests/enlace.rs`, `api/tests/publico.rs`.

**Interfaces (Produces):**
```rust
pub struct CalificacionHecha { pub estrellas: u8, pub comentario: String }
// CitaEnlace suma: calificacion: Option<CalificacionHecha>, recibe: bool
// RepositorioEnlace suma:
async fn calificar(&self, barberia: Uuid, cita: Uuid, estrellas: u8, comentario: &str)
    -> Result<bool, ErrorRepositorio>; // false: ya no se puede o ya existía
// Enlaces suma:
pub async fn calificar(&self, codigo: &str, estrellas: i64, comentario: &str)
    -> Result<VistaEnlace, ErrorAcceso>;
// VistaEnlace suma: calificable: Calificable
```
Errores nuevos: `ErrorAcceso::CitaNoCalificable` → 409 `cita_no_calificable`; `PlazoVencido` ya existe; `DatoNoValido("estrellas" | "comentario")`.
API: `POST /v1/publico/cita/calificacion {estrellas, comentario}` con `X-Codigo-Cita` y `contar_accion`; `EnlaceRespuesta` suma `calificable: "disponible"|"hecha"|"vencida"|"no"` y `calificacion: {estrellas, comentario} | null`.

- [ ] Pruebas de caso de uso: califica una atendida; repetir devuelve la primera sin error y no inserta; no atendida → `CitaNoCalificable`; día 31 → `PlazoVencido`; barbería que no recibe → `CitaNoCalificable`; 0 y 6 estrellas y comentario largo → `DatoNoValido`; código malo → `CitaNoEncontrada`.
- [ ] Pruebas de API: recorrido completo con la cita marcada `completada`, fila en auditoría y código alterado → 404.
- [ ] `recibe` sale de `paga_hasta` y `suspendida_en` con la misma función que usa `Reservas::recibe`. En `calificar` del repositorio: fijar `app.cita`, `INSERT ... SELECT c.id, c.barberia_id, c.barbero_id, $3, split_part(c.nombre, ' ', 1), $4 FROM cita c WHERE ... AND c.estado = 'completada' ON CONFLICT DO NOTHING`, auditar `cita_calificada`.
- [ ] Actualizar contrato y tipos. `cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt`. Commit `feat: calificar desde el enlace de la cita`.

### Task 3: Promedio y comentarios en público

**Files:** Modify `application/src/{puertos_reservas.rs,reservas.rs}`, `infrastructure/src/postgres/publico.rs`, `api/src/publico.rs`; tests `application/tests/reservas.rs`, `api/tests/publico.rs`.

**Interfaces (Produces):**
```rust
// BarberoPublico suma: promedio: Option<f64>, calificaciones: u32
pub struct Opinion { pub estrellas: u8, pub nombre: String, pub comentario: String, pub mes: String /* AAAA-MM */ }
pub struct Opiniones { pub promedio: Option<f64>, pub total: u32, pub lista: Vec<Opinion>, pub hay_mas: bool }
```
`GET /v1/publico/barberias/{slug}/barberos/{barbero}/calificaciones?pagina=0`, con las mismas respuestas «no disponible» y el mismo límite que la página del barbero.

Consulta: `JOIN cita c ON c.id = k.cita_id AND c.estado = 'completada'`; promedio `round(avg(k.estrellas), 1)::float8`; comentario `CASE WHEN k.oculta_en IS NULL THEN k.comentario ELSE '' END`; orden `k.creada_en DESC, k.cita_id`.

- [ ] Pruebas de API: sin calificaciones (`promedio: null`, `total: 0`); 5, 4 y 4 → 4.3; la oculta conserva las estrellas y va sin comentario; una cita que volvió a `confirmada` no cuenta; 11 → 10 y `hay_mas`; la respuesta no contiene apellido ni celular.
- [ ] Implementar, contrato, tipos, pruebas y commit `feat: promedio y comentarios públicos`.

### Task 4: Panel: listar, ocultar y estrellas en la agenda

**Files:** Create `application/src/{calificaciones.rs,puertos_calificaciones.rs}`, `infrastructure/src/postgres/calificaciones.rs`, `api/src/calificaciones.rs`, `application/tests/calificaciones.rs`, `api/tests/calificaciones.rs`; modify los `lib.rs`, `postgres.rs`, `api/src/main.rs`, `puertos_agenda.rs`, `postgres/agenda.rs`, `api/src/agenda.rs`.

**Interfaces (Produces):**
`GET /v1/barberias/{id}/calificaciones?barbero=&pagina=` → `{promedio, total, hay_mas, lista: [{cita_id, barbero_id, barbero, estrellas, nombre, comentario, fecha, oculta}]}`; `PATCH /v1/barberias/{id}/calificaciones/{cita} {oculta: bool}` → 204. `CitaAgendaRespuesta` suma `estrellas?: number` (solo en citas atendidas).

- [ ] Pruebas: barbero ve solo las suyas y su `PATCH` da 403; el dueño de otra barbería recibe 404; ocultar no cambia el promedio y queda auditado (`calificacion_oculta` / `calificacion_mostrada`); la agenda trae las estrellas.
- [ ] Implementar (agenda: `LEFT JOIN calificacion k ON k.cita_id = c.id AND c.estado = 'completada'`), contrato, tipos, pruebas y commit `feat: calificaciones en el panel`.

### Task 5: Páginas del cliente

**Files:** Create `web/src/componentes/Estrellas.tsx`, `web/src/features/cita/Calificar.tsx`, `web/src/features/barbero/Opiniones.tsx`; modify `cita/Cita.tsx`, `barbero/PaginaBarbero.tsx`, `reserva/Opciones.tsx`, `componentes/Mensaje.tsx` y sus pruebas.

**Interfaces (Produces):**
`Estrellas({ valor, tamano }: { valor: number; tamano?: number })` con `role="img"` y `aria-label="4 de 5 estrellas"`; lucide `Star`, llena con `fill-acento text-acento`, vacía `text-suave`.
`Calificar` usa radios con `aria-label="4 de 5"`, palabra bajo las estrellas (Mala, Regular, Buena, Muy buena, Excelente), contador «0 de 280», aviso «Tu primer nombre y tu comentario se verán en la página de {barbero}.» y «Publicar calificación», deshabilitado sin estrellas.

- [ ] Pruebas: `disponible` muestra el formulario y envía `{estrellas: 4, comentario}`; `hecha` muestra lo guardado; `vencida` muestra «El plazo para calificar esta cita era de 30 días y ya pasó.»; `no` no muestra nada. La página del barbero pinta «4,8», «23 calificaciones», la lista y «Ver más»; sin ninguna, «Sin calificaciones todavía». La tarjeta de reserva dice «4,8 (23)».
- [ ] Implementar. El comentario va como texto de React con `whitespace-pre-line break-words`.
- [ ] `npm test && npm run typecheck && npm run lint`. Commit `feat: calificar y ver calificaciones`.

### Task 6: Pantallas del equipo y revisión

**Files:** Create `web/src/features/calificaciones/{Calificaciones.tsx,Calificaciones.test.tsx}`; modify `App.tsx` (ruta `/b/:slug/calificaciones`), `panel/Panel.tsx` (baldosa con icono `Star` para dueño «Calificaciones» y barbero «Mis calificaciones»), `agenda/{HojaCita.tsx,mensajes.ts,mensajes.test.ts}`, `web/e2e/{datos.ts,pantallas.spec.ts}`, `docs/superpowers/pendientes.md`.

**Interfaces (Produces):** `mensajeCalificacion(cita, barberia, barbero)` → `{ etiqueta: 'Pedir calificación', enlace }` o `null` sin celular o sin código. Texto: `Hola {nombre}, gracias por venir a {barberia}. ¿Cómo te fue con {barbero}? Califica aquí: {enlaceCita(codigo)}`.

- [ ] Pruebas: cita atendida sin estrellas muestra el botón (o `CopiarEnlace` sin celular pero con código); con estrellas muestra `Estrellas`; la pantalla del dueño filtra por barbero, oculta y muestra; la del barbero no tiene botón; la baldosa lleva a la ruta.
- [ ] Implementar. Añadir `/b/compadres/calificaciones` (dueño y barbero) a `pantallas.spec.ts` con datos al máximo en `e2e/datos.ts`.
- [ ] `npm test && npm run typecheck && npm run lint && npx playwright test pantallas`; detector de impeccable sobre lo cambiado; capturas a 360 px en claro, oscuro y color propio.
- [ ] Quitar «Calificaciones» de `pendientes.md`. Commit `feat: el equipo pide y modera calificaciones` y `git push`.
