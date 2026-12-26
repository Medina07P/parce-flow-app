# Historia 4, primera tanda: catálogo, barberos, perfil y ajustes, Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: use superpowers:executing-plans. Los pasos usan casillas (`- [x]`).

**Goal:** que el dueño administre servicios, barberos, su acceso y los ajustes de la barbería, y que cada barbero edite su foto y descripción.

**Architecture:** se extiende el monolito hexagonal: reglas en `domain`, casos de uso `Catalogo` y puertos `RepositorioCatalogo` y `AlmacenDeImagenes` en `application`, PostgreSQL con RLS y un almacén en disco en `infrastructure`, rutas `/v1/barberias/{id}/…` en `api` y pantallas en `web/src/features/{catalogo,equipo,ajustes}`.

**Tech Stack:** Rust, Axum, SQLx, PostgreSQL 18, utoipa, React, Vite, Tailwind, Vitest.

**Spec:** [07b](../specs/2026-12-26-07b-catalogo-horarios-design.md) y [07f](../specs/2026-12-26-07f-perfil-barbero-enlace-cita-design.md). **Pantallas aprobadas:** `docs/prototipos/07b/index.html`.

**Fuera de este plan (segunda tanda):** horarios, días libres, permisos y cálculo de horas libres. R2 va en la historia de despliegue.

## Global Constraints

- TDD en dominio y casos de uso: primero la prueba que falla.
- `domain` sin dependencias; las capas apuntan hacia adentro.
- Cada caso de uso comprueba el permiso y niega por defecto.
- Cada tabla nueva lleva `barberia_id` y Row Level Security.
- Cada cambio queda en `auditoria` dentro de la misma transacción, sin datos personales (RS-03).
- Nombre de servicio o barbero: 1 a 80 caracteres. Duración: 5 a 480 minutos, de 5 en 5. Precio: entero, 0 o más. Descripción: hasta 160 caracteres.
- Intervalo: 10 a 120 (30 inicial); la web ofrece 15, 20, 30, 45 y 60. Plazo para cancelar: 0 a 48 horas (2 inicial). Confirmación automática activada.
- Foto: JPEG, PNG o WebP comprobado por contenido, máximo 512 000 bytes; la web la entrega en JPEG cuadrado de 512 px.
- Interfaz a 360 px, controles de 44 px o más, temas claro y oscuro, iconos SVG o badges, sin emojis.
- Antes de cada commit: `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings` y `cargo test`; en web, `npm run lint`, `npm test` y `npm run build`.
- La base local escucha en el puerto 5433 y la API local corre en el 8081.

## Decisiones de este plan

1. Cada escritura responde el recurso completo, así la web no vuelve a pedirlo.
2. La foto se envía como cuerpo binario (`PUT`, sin `multipart`) y se sirve en `GET /v1/fotos/{nombre}`, sin sesión y con nombre aleatorio.
3. El WhatsApp se guarda solo con dígitos, de 10 a 15; vacío es válido.
4. El color del barbero es un número de 0 a 7 de la paleta del prototipo.
5. Dar acceso con un correo que ya es miembro liga esa membresía a la ficha. Si ya está ligada a otra ficha, `dato_no_valido` en `correo`.
6. Quitar el acceso desliga la ficha y borra la membresía solo si es de rol `barbero`.
7. Desactivar un barbero no le quita el acceso: se quita aparte.
8. Una barbería `vencida` sigue dejando administrar (spec 07a); `suspendida` no.

## Mapa de archivos

| Archivo | Responsabilidad |
|---|---|
| `backend/migrations/0003_catalogo.sql` | Tablas, RLS y permisos |
| `backend/crates/domain/src/catalogo.rs` | Límites de servicio, barbero y ajustes |
| `backend/crates/domain/src/imagen.rs` | Tipo real de la imagen |
| `backend/crates/application/src/{catalogo,puertos_catalogo}.rs` | Casos de uso y puertos |
| `backend/crates/infrastructure/src/postgres/catalogo.rs` | Repositorio |
| `backend/crates/infrastructure/src/disco.rs` | Fotos en carpeta local |
| `backend/crates/api/src/catalogo.rs` | Rutas y contrato |
| `web/src/features/catalogo/` | Servicios |
| `web/src/features/equipo/` | Barberos, ficha, acceso, perfil y recorte |
| `web/src/features/ajustes/` | Ajustes |

---

### Task 1: Esquema `0003`

**Files:** Create `backend/migrations/0003_catalogo.sql`, `backend/crates/infrastructure/tests/esquema_catalogo.rs`.

**Produces:** el esquema siguiente y el contexto `app.dueno`.

- [x] Prueba con el rol `parce_app`, dos barberías y `set_config` por transacción:
  - sin contexto, `SELECT` en `servicio`, `barbero` y `barbero_servicio` no devuelve filas;
  - con `app.barberia_id` de A no se ve nada de B;
  - sin `app.dueno = si` fallan `INSERT` en `servicio`, `barbero` y `membresia`;
  - con `app.dueno = si` no se puede crear ni borrar una membresía de rol `dueno`;
  - un barbero actualiza su ficha, no la de otro;
  - ligar un servicio de B a un barbero de A falla por la llave foránea;
  - el superadministrador que quita un dueño con ficha deja la ficha con `membresia_id` nulo.
- [x] `cargo test -p infrastructure --test esquema_catalogo` falla porque no existen las tablas.
- [x] Migración:

```sql
ALTER TABLE barberia
  ADD COLUMN whatsapp text CHECK (whatsapp ~ '^[0-9]{10,15}$'),
  ADD COLUMN intervalo_min smallint NOT NULL DEFAULT 30 CHECK (intervalo_min BETWEEN 10 AND 120),
  ADD COLUMN confirma_sola boolean NOT NULL DEFAULT true,
  ADD COLUMN plazo_cancelacion_h smallint NOT NULL DEFAULT 2
    CHECK (plazo_cancelacion_h BETWEEN 0 AND 48);

ALTER TABLE sede ADD UNIQUE (id, barberia_id);
ALTER TABLE membresia ADD UNIQUE (id, barberia_id);

CREATE TABLE servicio (
  id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  barberia_id  uuid NOT NULL REFERENCES barberia (id),
  nombre       text NOT NULL CHECK (char_length(nombre) BETWEEN 1 AND 80),
  duracion_min smallint NOT NULL CHECK (duracion_min BETWEEN 5 AND 480 AND duracion_min % 5 = 0),
  precio       bigint NOT NULL CHECK (precio >= 0),
  visible      boolean NOT NULL DEFAULT true,
  activo       boolean NOT NULL DEFAULT true,
  creado_en    timestamptz NOT NULL DEFAULT now(),
  UNIQUE (id, barberia_id)
);
CREATE INDEX servicio_barberia ON servicio (barberia_id);

CREATE TABLE barbero (
  id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  barberia_id  uuid NOT NULL REFERENCES barberia (id),
  sede_id      uuid NOT NULL,
  membresia_id uuid UNIQUE,
  nombre       text NOT NULL CHECK (char_length(nombre) BETWEEN 1 AND 80),
  color        smallint NOT NULL CHECK (color BETWEEN 0 AND 7),
  descripcion  text NOT NULL DEFAULT '' CHECK (char_length(descripcion) <= 160),
  foto         text,
  activo       boolean NOT NULL DEFAULT true,
  creado_en    timestamptz NOT NULL DEFAULT now(),
  UNIQUE (id, barberia_id),
  FOREIGN KEY (sede_id, barberia_id) REFERENCES sede (id, barberia_id),
  FOREIGN KEY (membresia_id, barberia_id) REFERENCES membresia (id, barberia_id)
    ON DELETE SET NULL (membresia_id)
);
CREATE INDEX barbero_barberia ON barbero (barberia_id);

CREATE TABLE barbero_servicio (
  barberia_id uuid NOT NULL,
  barbero_id  uuid NOT NULL,
  servicio_id uuid NOT NULL,
  PRIMARY KEY (barbero_id, servicio_id),
  FOREIGN KEY (barbero_id, barberia_id) REFERENCES barbero (id, barberia_id),
  FOREIGN KEY (servicio_id, barberia_id) REFERENCES servicio (id, barberia_id)
);

CREATE FUNCTION ctx_dueno() RETURNS boolean LANGUAGE sql STABLE
  RETURN coalesce(current_setting('app.dueno', true) = 'si', false);

ALTER TABLE servicio ENABLE ROW LEVEL SECURITY;
ALTER TABLE barbero ENABLE ROW LEVEL SECURITY;
ALTER TABLE barbero_servicio ENABLE ROW LEVEL SECURITY;

CREATE POLICY servicio_ver ON servicio FOR SELECT USING (barberia_id = ctx_barberia());
CREATE POLICY servicio_crear ON servicio FOR INSERT
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno());
CREATE POLICY servicio_cambiar ON servicio FOR UPDATE
  USING (barberia_id = ctx_barberia() AND ctx_dueno())
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno());

CREATE POLICY barbero_ver ON barbero FOR SELECT USING (barberia_id = ctx_barberia());
CREATE POLICY barbero_crear ON barbero FOR INSERT
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno());
CREATE POLICY barbero_cambiar ON barbero FOR UPDATE
  USING (barberia_id = ctx_barberia() AND (ctx_dueno() OR EXISTS (
    SELECT 1 FROM membresia m WHERE m.id = barbero.membresia_id AND m.usuario_id = ctx_usuario())))
  WITH CHECK (barberia_id = ctx_barberia());

CREATE POLICY barbero_servicio_ver ON barbero_servicio FOR SELECT
  USING (barberia_id = ctx_barberia());
CREATE POLICY barbero_servicio_dueno ON barbero_servicio
  USING (barberia_id = ctx_barberia() AND ctx_dueno())
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno());

CREATE POLICY sede_ver ON sede FOR SELECT USING (barberia_id = ctx_barberia());

CREATE POLICY membresia_dueno_ver ON membresia FOR SELECT
  USING (barberia_id = ctx_barberia() AND ctx_dueno());
CREATE POLICY membresia_dueno_crear ON membresia FOR INSERT
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno() AND rol = 'barbero');
CREATE POLICY membresia_dueno_quitar ON membresia FOR DELETE
  USING (barberia_id = ctx_barberia() AND ctx_dueno() AND rol = 'barbero');

CREATE POLICY barberia_ajustes ON barberia FOR UPDATE
  USING (id = ctx_barberia() AND ctx_dueno())
  WITH CHECK (id = ctx_barberia() AND ctx_dueno());

GRANT SELECT, INSERT, UPDATE ON servicio, barbero TO parce_app;
GRANT SELECT, INSERT, DELETE ON barbero_servicio TO parce_app;
GRANT UPDATE (nombre, whatsapp, intervalo_min, confirma_sola, plazo_cancelacion_h)
  ON barberia TO parce_app;
```

- [x] La prueba pasa, también `esquema_admin`; `sqlx migrate run` en la base local.
- [x] Commit `feat: agregar esquema de catalogo y barberos`.

### Task 2: Dominio

**Files:** Create `backend/crates/domain/src/{catalogo,imagen}.rs`; Modify `domain/src/lib.rs`.

**Produces:**
- `nombre_valido(&str) -> Option<&str>` (recortado, 1 a 80 caracteres)
- `duracion_valida(i32) -> bool`, `precio_valido(i64) -> bool`, `color_valido(i32) -> bool`
- `descripcion_valida(&str) -> Option<&str>` (recortada, hasta 160)
- `intervalo_valido(i32) -> bool`, `plazo_valido(i32) -> bool`
- `leer_whatsapp(&str) -> Result<Option<String>, WhatsappInvalido>`: quita espacios, `+` y guiones; vacío es `Ok(None)`
- `TipoImagen { Jpeg, Png, Webp }` con `detectar(&[u8]) -> Option<Self>`, `extension()` y `mime()`
- `MAX_FOTO: usize = 512_000`

- [x] Pruebas de bordes: nombre vacío, de 80 y de 81; duración 0, 5, 7, 480 y 485; precio -1 y 0; color -1, 7 y 8; intervalo 9, 10, 120 y 121; plazo -1, 0, 48 y 49; WhatsApp con espacios, con letras, de 9 y de 16 dígitos; las tres firmas de imagen (`FF D8 FF`, `89 50 4E 47 0D 0A 1A 0A`, `RIFF....WEBP`), un texto y un archivo vacío.
- [x] Fallan, se implementa, pasan. Cobertura de `domain` de 90 % o más.
- [x] Commit `feat: agregar reglas de catalogo al dominio`.

### Task 3: Casos de uso

**Files:** Create `application/src/{catalogo,puertos_catalogo}.rs`, `application/tests/catalogo.rs`; Modify `application/src/{identidad,lib}.rs`.

**Consumes:** Task 2.

**Produces:**
- `Identidades::miembro(token, barberia) -> Result<Miembro, ErrorAcceso>`, con `Miembro { usuario_id: Uuid, barberia_id: Uuid, rol: Rol }`. Ajena: `NoEncontrada`; suspendida: `BarberiaSuspendida`. `panel` pasa a usar la misma comprobación.
- `ErrorAcceso::ImagenNoValida`
- Tipos en `puertos_catalogo.rs`:

```rust
pub struct Servicio { pub id: Uuid, pub nombre: String, pub duracion_min: i32,
    pub precio: i64, pub visible: bool, pub activo: bool }
pub struct DatosServicio { pub nombre: String, pub duracion_min: i32,
    pub precio: i64, pub visible: bool, pub activo: bool }
pub struct Acceso { pub correo: String, pub activo: bool, pub es_dueno: bool }
pub struct Barbero { pub id: Uuid, pub nombre: String, pub color: i32,
    pub descripcion: String, pub foto: Option<String>, pub activo: bool,
    pub servicios: Vec<Uuid>, pub acceso: Option<Acceso>, pub es_mio: bool }
pub struct DatosBarbero { pub nombre: String, pub color: i32,
    pub servicios: Vec<Uuid>, pub activo: bool }
pub struct Ajustes { pub nombre: String, pub whatsapp: Option<String>,
    pub intervalo_min: i32, pub confirma_sola: bool, pub plazo_cancelacion_h: i32 }
pub enum Guardado { Hecho(Uuid), NoExiste, ServicioAjeno, YaTieneFicha }
pub enum Ligado { Hecho, NoExiste, CorreoOcupado, ConAcceso }

#[async_trait]
pub trait RepositorioCatalogo: Send + Sync {
    async fn servicios(&self, m: &Miembro) -> Result<Vec<Servicio>, ErrorRepositorio>;
    async fn crear_servicio(&self, m: &Miembro, d: &DatosServicio) -> Result<Uuid, ErrorRepositorio>;
    async fn cambiar_servicio(&self, m: &Miembro, id: Uuid, d: &DatosServicio) -> Result<bool, ErrorRepositorio>;
    async fn barberos(&self, m: &Miembro) -> Result<Vec<Barbero>, ErrorRepositorio>;
    /// `ligar_actor` crea la ficha propia.
    async fn crear_barbero(&self, m: &Miembro, d: &DatosBarbero, ligar_actor: bool)
        -> Result<Guardado, ErrorRepositorio>;
    async fn cambiar_barbero(&self, m: &Miembro, id: Uuid, d: &DatosBarbero)
        -> Result<Guardado, ErrorRepositorio>;
    async fn dar_acceso(&self, m: &Miembro, id: Uuid, correo: &str) -> Result<Ligado, ErrorRepositorio>;
    async fn quitar_acceso(&self, m: &Miembro, id: Uuid) -> Result<bool, ErrorRepositorio>;
    async fn cambiar_descripcion(&self, m: &Miembro, id: Uuid, texto: &str) -> Result<bool, ErrorRepositorio>;
    /// Devuelve la foto anterior para borrarla; `None` si el barbero no existe.
    async fn cambiar_foto(&self, m: &Miembro, id: Uuid, foto: Option<&str>)
        -> Result<Option<Option<String>>, ErrorRepositorio>;
    async fn ajustes(&self, m: &Miembro) -> Result<Ajustes, ErrorRepositorio>;
    async fn cambiar_ajustes(&self, m: &Miembro, a: &Ajustes) -> Result<(), ErrorRepositorio>;
}

#[async_trait]
pub trait AlmacenDeImagenes: Send + Sync {
    /// Guarda con un nombre aleatorio y lo devuelve.
    async fn guardar(&self, tipo: TipoImagen, bytes: &[u8]) -> Result<String, ErrorRepositorio>;
    async fn leer(&self, nombre: &str) -> Result<Option<(TipoImagen, Vec<u8>)>, ErrorRepositorio>;
    async fn borrar(&self, nombre: &str) -> Result<(), ErrorRepositorio>;
}
```

- `Catalogo::new(Arc<Identidades>, Arc<dyn RepositorioCatalogo>, Arc<dyn AlmacenDeImagenes>)` con `servicios`, `crear_servicio`, `cambiar_servicio`, `barberos`, `crear_barbero`, `cambiar_barbero`, `dar_acceso`, `quitar_acceso`, `cambiar_perfil`, `poner_foto`, `quitar_foto`, `foto`, `ajustes`, `cambiar_ajustes`. Todos reciben `(token, barberia, …)` salvo `foto(nombre)`.

- [x] Pruebas con puertos simulados:
  - un barbero recibe `SinPermiso` en toda escritura salvo su descripción y su foto, y en `ajustes`;
  - un barbero solo lista su ficha; sobre otra, perfil y foto dan `SinPermiso`;
  - un barbero lista los servicios activos, el dueño lista todos;
  - cada dato fuera de límite da `DatoNoValido` con su campo (`nombre`, `duracion`, `precio`, `color`, `servicios`, `descripcion`, `whatsapp`, `intervalo`, `plazo`, `correo`, `soy_yo`);
  - foto que no es imagen o pesa más de `MAX_FOTO` da `ImagenNoValida` y no se guarda;
  - al cambiar o quitar la foto se borra la anterior; si el repositorio falla, se borra la recién guardada;
  - barbería ajena `NoEncontrada`, suspendida `BarberiaSuspendida`.
- [x] Fallan, se implementa, pasan.
- [x] Commit `feat: agregar casos de uso de catalogo y barberos`.

### Task 4: PostgreSQL y disco

**Files:** Create `infrastructure/src/postgres/catalogo.rs`, `infrastructure/src/disco.rs`, `infrastructure/tests/{catalogo,disco}.rs`; Modify `infrastructure/src/{lib,postgres}.rs`.

**Consumes:** `RepositorioCatalogo` y `AlmacenDeImagenes` (Task 3), tablas (Task 1).

**Produces:** `impl RepositorioCatalogo for RepositorioPostgres`; `AlmacenEnDisco::new(carpeta: PathBuf)`.

Cada método abre una transacción, fija `app.usuario_id`, `app.barberia_id` y `app.dueno` (`si` solo si `m.rol == Rol::Dueno`), y audita en ella: `servicio_creado`, `servicio_cambiado`, `barbero_creado`, `barbero_cambiado`, `acceso_dado`, `acceso_quitado`, `perfil_cambiado`, `foto_cambiada`, `ajustes_cambiados`. El detalle lleva solo identificadores.

- [x] Pruebas del repositorio: crear y leer servicios y barberos con sus servicios; un servicio ajeno no liga ni deja barbero a medias; dar acceso crea membresía `barbero` y el usuario la activa al entrar; correo de otra ficha da `CorreoOcupado`; el dueño liga su propia membresía una sola vez; quitar acceso borra la de barbero y conserva la de dueño; cada escritura deja auditoría.
- [x] Pruebas del disco: ida y vuelta; borrar dos veces no falla; `leer("../x")` y un nombre con `/` devuelven `None` sin tocar el disco (solo se acepta `[0-9a-f-]{36}.(jpg|png|webp)`).
- [x] Fallan, se implementa, pasan.
- [x] Commit `feat: agregar repositorio de catalogo y almacen de fotos`.

### Task 5: API, OpenAPI y tipos

**Files:** Create `api/src/catalogo.rs`, `api/tests/catalogo.rs`; Modify `api/src/{lib,main,errores,openapi}.rs`, `api/tests/{admin,aislamiento,rutas}.rs` (nueva firma de `app`), `backend/openapi.json`, `backend/.env.example`, `.gitignore`, `web/src/api/{esquema.d.ts,tipos.ts}`.

**Consumes:** `Catalogo` (Task 3), adaptadores (Task 4).

**Produces:** `app(identidades, administracion, catalogo)`; variable `CARPETA_FOTOS` (`datos/fotos` por defecto, ignorada por git).

| Ruta bajo `/v1/barberias/{id}` | Cuerpo | Respuesta |
|---|---|---|
| `GET /servicios` | | `[ServicioRespuesta]` |
| `POST /servicios`; `PATCH /servicios/{sid}` | `ServicioPeticion {nombre, duracion_min, precio, visible, activo}` | `ServicioRespuesta` (201 al crear) |
| `GET /barberos` | | `[BarberoRespuesta]` |
| `POST /barberos` | `BarberoPeticion {nombre, color, servicios, activo, soy_yo}` | `BarberoRespuesta` (201) |
| `PATCH /barberos/{bid}` | `BarberoPeticion` | `BarberoRespuesta` |
| `PUT /barberos/{bid}/acceso` | `AccesoPeticion {correo}` | `BarberoRespuesta` |
| `DELETE /barberos/{bid}/acceso` | | `BarberoRespuesta` |
| `PATCH /barberos/{bid}/perfil` | `PerfilPeticion {descripcion}` | `BarberoRespuesta` |
| `PUT`, `DELETE /barberos/{bid}/foto` | bytes de la imagen | `BarberoRespuesta` |
| `GET`, `PATCH /ajustes` | `AjustesPeticion` (todos los campos) | `AjustesRespuesta` |

`GET /v1/fotos/{nombre}` responde los bytes con su `Content-Type`, `X-Content-Type-Options: nosniff` y `Cache-Control: public, max-age=31536000, immutable`; 404 si no existe. `BarberoRespuesta.foto` es la ruta completa `/v1/fotos/{nombre}` o `null`. Error nuevo: `imagen_no_valida` (422).

- [x] Pruebas de punta a punta: flujo del dueño (servicio, barbero, acceso, foto, ajustes); el barbero invitado entra, ve solo lo suyo y sube su foto; 403 al barbero en cada escritura ajena; sin token, 401; por cada ruta nueva, el dueño de otra barbería recibe 404 sin datos; un archivo de texto da 422; `openapi.json` coincide con el generado.
- [x] Fallan, se implementa, pasan. `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato` y `npm run api:tipos`.
- [x] Commit `feat: agregar rutas de catalogo y barberos`.

### Task 6: Pantallas de servicios y ajustes

**Files:** Create `web/src/features/catalogo/{Servicios,FormServicio,Catalogo.test}.tsx`, `web/src/features/ajustes/{Ajustes,Ajustes.test}.tsx`, `web/src/features/panel/ConBarberia.tsx`, `web/src/componentes/{Volver,Renglon,campos,Hecho}.tsx`; Modify `web/src/{App.tsx,api/cliente.ts,api/useEnvio.ts,features/panel/Panel.tsx}`; Move `features/admin/{Mensaje,Confirmar}.tsx` a `componentes/`.

**Consumes:** rutas y tipos de la Task 5.

**Produces:**
- `cliente.ts`: `metodo` admite `'PUT'`; un `cuerpo` de tipo `Blob` se envía sin convertir, con su `Content-Type`.
- `ConBarberia` entrega el panel de la barbería (`{ id, slug, nombre, rol, estado, moneda }`)
- Rutas web `/b/:slug/{servicios,servicios/nuevo,servicios/:sid,ajustes}`.
- `Panel`: renglones según el rol; lista de primer uso mientras falten servicios o barberos, con «Horarios» como pendiente.

- [x] Pruebas: lista y estado vacío; crear y editar; el error muestra su campo sin perder lo escrito; desactivar pide confirmación; el barbero consulta sin botones de edición; ajustes guarda los cinco campos; el primer uso desaparece al haber servicios y barberos.
- [x] Fallan, se implementa como el prototipo, pasan.
- [x] Commit `feat: agregar pantallas de servicios y ajustes`.

### Task 7: Pantallas de barberos y perfil

**Files:** Create `web/src/features/equipo/{Barberos,NuevoBarbero,Ficha,Acceso,Perfil,Recorte,Avatar}.tsx`, `web/src/features/equipo/{colores,foto}.ts`, `web/src/features/equipo/{Equipo.test.tsx,foto.test.ts}`; Modify `web/src/App.tsx`, `README.md`.

**Consumes:** Task 6 (`ConBarberia`, `Volver`, `Mensaje`, `Confirmar`, cliente con `Blob`).

**Produces:**
- `COLORES`: `#ffc21a #ff9a4d #ff8a8a #f59ac8 #b9a2ff #8fb4ff #5fd3c4 #8fd46a`, con su nombre para lectores de pantalla.
- `areaDeRecorte(ancho: number, alto: number, zoom: number) -> { x, y, lado }`: cuadrado centrado.
- `exportarFoto(imagen: ImageBitmap, zoom: number) -> Promise<Blob>`: JPEG de 512 px.
- Rutas web `/b/:slug/{barberos,barberos/nuevo,barberos/:bid,barberos/:bid/perfil,perfil}`.

- [x] Pruebas: `areaDeRecorte` con foto ancha, alta y cuadrada, con zoom 1 y 2; lista con sus badges; «Yo también corto» envía `soy_yo`; dar acceso muestra el enlace para copiar; quitar acceso pide confirmación y no aparece en la ficha del dueño; el barbero ve «Mi perfil»; un archivo rechazado muestra el aviso de `imagen_no_valida`.
- [x] Fallan, se implementa como el prototipo, pasan. Revisión en el navegador a 360 px en claro y oscuro, incluida la carga real de una foto.
- [x] Commit `feat: agregar pantallas de barberos y perfil`.

### Cierre

- [x] `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo llvm-cov -p domain --fail-under-lines 90`, `cargo deny check`; en web, `npm run lint`, `npm test`, `npm run build`.
- [x] Revisión de la rama (superpowers:requesting-code-review).
- [x] Subir `feature/catalogo-barberos`; el usuario abre el pull request.
