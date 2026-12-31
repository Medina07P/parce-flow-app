# Notificaciones, tanda 2 (equipo): plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans. Steps use checkbox (`- [x]`) syntax. Cada tarea va con pruebas primero (superpowers:test-driven-development).

**Goal:** El barbero recibe en su celular las reservas nuevas y cancelaciones de sus citas, y el dueño las de todas (RF-49).

**Architecture:** La tabla `suscripcion_aviso` admite filas de `usuario_id`. El equipo las escribe con el rol `parce_app` (solo las suyas); el envío las lee con el rol público mediante una función `SECURITY DEFINER` fijada a la barbería y la cita, que decide quién recibe. `AvisosDeCambios` suma el método `equipo`, que llaman la agenda, la reserva y el enlace. La web activa en «Más» y quita al salir.

**Tech Stack:** Rust (axum, sqlx), PostgreSQL con RLS, React, Vitest, Firebase Cloud Messaging.

Spec: [12c](../specs/2026-12-30-12c-notificaciones-design.md) §3 a §7. Rama: `feature/notificaciones`.

## Global Constraints

- Solo reserva nueva y cancelación. Quien hizo el cambio no recibe aviso.
- El barbero recibe lo suyo; el dueño, todo. Un barbero desactivado o un usuario retirado no recibe.
- Máximo 5 dispositivos por usuario en cada barbería; al pasarse se borra el más antiguo.
- El aviso lleva primer nombre, servicio, día y hora. Nunca celular, apellido, nota ni código.
- Al tocarlo se abre `/b/{slug}/panel?fecha=AAAA-MM-DD`.
- Un aviso que falla nunca bloquea reservar, cancelar ni agendar. Los registros no llevan tokens ni datos personales.
- Texto de interfaz en español, de tú; iconos SVG; controles de 44 px.
- Sin Prettier en `web/`. `.gitignore` y `backend/.sqlx/` no van en los commits.
- `CARGO_TARGET_DIR=target/otra` si hay una API corriendo. Base local en el puerto 5433.
- Contrato: `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato` y `npm run api:tipos`.
- Los commits terminan con `Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>`. Sin pull request.

---

### Task 1: Tabla, políticas y quién recibe

**Files:**
- Create: `backend/migrations/0016_avisos_equipo.sql`
- Modify: `backend/crates/infrastructure/tests/esquema_avisos.rs`

**Interfaces (Produces):** `avisos_de_equipo(excepto uuid) → (token, nombre, servicio, fecha, hora, slug)` y `olvidar_aviso_de_equipo(p_token text)`, ambas solo para `parce_publico`.

- [x] **Pruebas** en `esquema_avisos.rs` (usa `local`, `como` y `contexto`; añade barbero, servicio y cita como en el resto del archivo):
  - `parce_app` inserta, ve y borra las suyas; no las de otro usuario ni las de otra barbería; no puede insertar con `usuario_id` ajeno.
  - `parce_publico` no ve las filas de equipo con `SELECT`.
  - `avisos_de_equipo(NULL)` con la cita en `app.cita` devuelve dueño y barbero de la cita; no al otro barbero; no al autor pasado en `excepto`; no al barbero con `activo = false`; nada para una cita de otra barbería.
  - Borrar la membresía borra sus suscripciones.
  - No se admite una fila con `cita_id` y `usuario_id` a la vez, ni sin ninguno.
- [x] `cargo test -p infrastructure --test esquema_avisos`: falla. Escribir la migración:

```sql
-- Avisos al equipo (spec 12c §3).
ALTER TABLE suscripcion_aviso DROP CONSTRAINT suscripcion_aviso_pkey;
ALTER TABLE suscripcion_aviso
  ALTER COLUMN cita_id DROP NOT NULL,
  ADD COLUMN usuario_id uuid REFERENCES usuario (id),
  ADD CONSTRAINT suscripcion_aviso_de CHECK ((cita_id IS NULL) <> (usuario_id IS NULL)),
  ADD CONSTRAINT suscripcion_aviso_cita UNIQUE (cita_id, token),
  ADD CONSTRAINT suscripcion_aviso_usuario UNIQUE (barberia_id, usuario_id, token);

GRANT SELECT, DELETE, INSERT (barberia_id, usuario_id, token) ON suscripcion_aviso TO parce_app;
CREATE POLICY miembro_propio ON suscripcion_aviso TO parce_app
  USING (barberia_id = ctx_barberia() AND usuario_id = ctx_usuario())
  WITH CHECK (barberia_id = ctx_barberia() AND usuario_id = ctx_usuario()
    AND EXISTS (SELECT 1 FROM membresia m
                WHERE m.barberia_id = ctx_barberia() AND m.usuario_id = ctx_usuario()));

-- Quién se entera de la cita fijada en el contexto. Corre como dueño de las tablas porque
-- quien reserva no puede leer las suscripciones ni las membresías.
CREATE FUNCTION avisos_de_equipo(excepto uuid)
RETURNS TABLE (token text, nombre text, servicio text, fecha text, hora text, slug text)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT s.token, split_part(btrim(c.nombre), ' ', 1), sv.nombre,
         to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'YYYY-MM-DD'),
         to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'HH24:MI'),
         n.slug
  FROM cita c
  JOIN barberia n ON n.id = c.barberia_id
  JOIN barbero b ON b.id = c.barbero_id
  JOIN servicio sv ON sv.id = c.servicio_id
  JOIN suscripcion_aviso s ON s.barberia_id = c.barberia_id AND s.usuario_id IS NOT NULL
  JOIN membresia m ON m.barberia_id = c.barberia_id AND m.usuario_id = s.usuario_id
  WHERE c.barberia_id = ctx_barberia() AND c.id::text = current_setting('app.cita', true)
    AND c.anonimizada_en IS NULL
    AND s.usuario_id IS DISTINCT FROM excepto
    AND (m.rol = 'dueno' OR (m.id = b.membresia_id AND b.activo))
  ORDER BY s.creada_en, s.token;
$$;

CREATE FUNCTION olvidar_aviso_de_equipo(p_token text) RETURNS void
LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  DELETE FROM suscripcion_aviso
  WHERE barberia_id = ctx_barberia() AND usuario_id IS NOT NULL AND token = p_token;
$$;

REVOKE ALL ON FUNCTION avisos_de_equipo(uuid), olvidar_aviso_de_equipo(text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION avisos_de_equipo(uuid), olvidar_aviso_de_equipo(text) TO parce_publico;

CREATE FUNCTION avisos_olvidan_miembro() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  DELETE FROM suscripcion_aviso
  WHERE barberia_id = OLD.barberia_id AND usuario_id = OLD.usuario_id;
  RETURN OLD;
END $$;
CREATE TRIGGER membresia_olvida_avisos AFTER DELETE ON membresia
  FOR EACH ROW EXECUTE FUNCTION avisos_olvidan_miembro();
```

- [x] `sqlx migrate run && cargo test -p infrastructure`. Commit `feat: tabla y reglas de los avisos al equipo`.

### Task 2: Casos de uso y adaptadores

**Files:**
- Create: `backend/crates/application/src/avisos_equipo.rs`, `backend/crates/infrastructure/src/postgres/avisos_equipo.rs`
- Modify: `application/src/{lib.rs,puertos_avisos.rs,avisos.rs}`, `application/tests/avisos.rs`, `infrastructure/src/{postgres.rs,postgres/avisos.rs,fcm.rs}`, `infrastructure/tests/{avisos.rs,fcm.rs}`

**Interfaces (Produces):**

```rust
// puertos_avisos.rs
pub struct Aviso { pub titulo: String, pub cuerpo: String, pub cita: Uuid, pub ruta: Option<String> }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NovedadDeEquipo { Reservada, Cancelada }

pub struct AlEquipo {
    pub token: String, pub nombre: String, pub servicio: String,
    pub fecha: Fecha, pub minuto: u16, pub slug: String,
}

// en `AvisosDeCambios`, con cuerpo vacío por defecto (`SinAvisos` y los falsos no cambian):
async fn equipo(&self, _barberia: Uuid, _cita: Uuid, _que: NovedadDeEquipo, _autor: Option<Uuid>) {}

// en `RepositorioAvisos` (rol público):
async fn equipo(&self, barberia: Uuid, cita: Uuid, excepto: Option<Uuid>)
    -> Result<Vec<AlEquipo>, ErrorRepositorio>;
async fn olvidar_equipo(&self, barberia: Uuid, cita: Uuid, token: &str)
    -> Result<(), ErrorRepositorio>;

#[async_trait]
pub trait RepositorioAvisosEquipo: Send + Sync {   // rol del equipo
    /// Deja como máximo 5 por usuario.
    async fn guardar_dispositivo(&self, m: &Miembro, token: &str) -> Result<(), ErrorRepositorio>;
    async fn quitar_dispositivo(&self, m: &Miembro, token: &str) -> Result<(), ErrorRepositorio>;
}

// avisos_equipo.rs
pub struct AvisosEquipo { identidades: Arc<Identidades>, repositorio: Arc<dyn RepositorioAvisosEquipo> }
impl AvisosEquipo {
    pub fn new(identidades: Arc<Identidades>, repositorio: Arc<dyn RepositorioAvisosEquipo>) -> Self;
    pub async fn activar(&self, token: &str, barberia: Uuid, dispositivo: &str) -> Result<(), ErrorAcceso>;
    pub async fn quitar(&self, token: &str, barberia: Uuid, dispositivo: &str) -> Result<(), ErrorAcceso>;
}
```

- [x] **Pruebas** en `application/tests/avisos.rs` (el `Mundo` guarda `equipo: Vec<AlEquipo>`, el `excepto` recibido y los olvidados):
  - `Reservada` → título «Reserva nueva», cuerpo «Camila, Corte: viernes 1 de enero, 3:00 p. m.», `ruta` = `/b/el-corte/panel?fecha=2027-01-01`.
  - `Cancelada` → título «Cita cancelada», mismo cuerpo.
  - El `autor` llega al repositorio como `excepto`.
  - `Desaparecida` → `olvidar_equipo`; un envío que falla no impide los demás ni se propaga.
  - El aviso no contiene el código ni el apellido.
  - `AvisosEquipo`: token corto → `DatoNoValido("token")`; quien no es miembro → `NoEncontrada`.
- [x] Ver que fallan. En `avisos.rs`:

```rust
async fn contar_al_equipo(&self, barberia: Uuid, cita: Uuid, que: NovedadDeEquipo,
    autor: Option<Uuid>) -> Result<(), ErrorAviso> {
    let titulo = match que {
        NovedadDeEquipo::Reservada => "Reserva nueva",
        NovedadDeEquipo::Cancelada => "Cita cancelada",
    };
    let destinos = self.repositorio.equipo(barberia, cita, autor).await.map_err(del_repositorio)?;
    let mut fallo = Ok(());
    for d in destinos {
        let aviso = Aviso {
            titulo: titulo.into(),
            cuerpo: format!("{}, {}: {}", d.nombre, d.servicio,
                cuando_en_palabras(d.fecha, d.minuto)),
            cita,
            ruta: Some(format!("/b/{}/panel?fecha={}", d.slug, d.fecha)),
        };
        match self.enviador.enviar(&d.token, &aviso).await {
            Ok(Entrega::Entregada) => {}
            Ok(Entrega::Desaparecida) => self.repositorio
                .olvidar_equipo(barberia, cita, &d.token).await.map_err(del_repositorio)?,
            Err(e) => fallo = Err(e),
        }
    }
    fallo
}
```

`equipo` del trait llama a `contar_al_equipo` y escribe el error con `eprintln!`. `cuando_en_palabras` termina en «m.», así que el cuerpo no lleva punto extra. Los `Aviso` de cliente pasan `ruta: None`.

`AvisosEquipo::activar`: `identidades.miembro`, `token_valido` o `DatoNoValido("token")`, `guardar_dispositivo`. `quitar`: `miembro` y `quitar_dispositivo`.

- [x] **Adaptadores.** `fcm.rs`: el `data` suma `"ruta"` solo si la hay (prueba: con y sin). `postgres/avisos.rs`: `equipo` abre con `abrir_cita` y hace `SELECT token AS "token!", nombre AS "nombre!", servicio AS "servicio!", fecha AS "fecha!", hora AS "hora!", slug AS "slug!" FROM avisos_de_equipo($1)`; `olvidar_equipo` llama a la función y confirma. `postgres/avisos_equipo.rs`: con `catalogo::abrir(self, m)`,

```sql
INSERT INTO suscripcion_aviso (barberia_id, usuario_id, token) VALUES ($1, $2, $3)
ON CONFLICT (barberia_id, usuario_id, token) DO NOTHING;

DELETE FROM suscripcion_aviso WHERE barberia_id = $1 AND usuario_id = $2 AND token NOT IN (
  SELECT token FROM suscripcion_aviso WHERE barberia_id = $1 AND usuario_id = $2
  ORDER BY creada_en DESC, token LIMIT 5);
```

- [x] Prueba con PostgreSQL (`infrastructure/tests/avisos.rs`): dos veces el mismo token deja una fila; el sexto borra el más antiguo; `olvidar_equipo` no toca las filas de cliente.
- [x] `cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt`. Commit `feat: caso de uso de los avisos al equipo`.

### Task 3: Rutas y quién lo dispara

**Files:**
- Modify: `application/src/{agenda.rs,agendar.rs,reservas.rs,enlace.rs}`, `application/tests/{agenda.rs,reservas.rs,enlace.rs}`, `api/src/{avisos.rs,lib.rs,openapi.rs,main.rs}`, `api/tests/avisos.rs`, `backend/openapi.json`, `web/src/api/esquema.d.ts`

**Interfaces:** `Reservas::con_avisos` y `Enlaces::con_avisos(Arc<dyn AvisosDeCambios>)`; `PUT` y `DELETE /v1/barberias/{id}/avisos {token}` → 204; `api::avisos_equipo(Arc<AvisosEquipo>) -> Router`.

- [x] **Pruebas** (el falso anota `(cita, novedad, autor)`):

| Caso | Llama a `equipo` |
|---|---|
| Reserva en línea creada | `Reservada`, sin autor |
| Reintento con la misma clave | no |
| Cliente cancela desde el enlace | `Cancelada`, sin autor |
| Cancelar repetido, o confirmar asistencia | no |
| El equipo agenda (`AltaPanel::Creada`) | `Reservada`, autor = usuario |
| El equipo cancela (`Resultado::Hecho`) | `Cancelada`, autor = usuario |
| Reprogramar, atender, confirmar | no |

- [x] Implementar, siempre después de guardar:

```rust
// reservas.rs, en `AltaDeCita::Creada(cita)`
self.avisos.equipo(cita.barberia_id, cita.id, NovedadDeEquipo::Reservada, None).await;
// enlace.rs, tras `aplicar`
if matches!(accion, AccionEnlace::Cancelar) {
    self.avisos.equipo(barberia, id, NovedadDeEquipo::Cancelada, None).await;
}
// agendar.rs, en `crear`
self.avisos.equipo(m.barberia_id, id, NovedadDeEquipo::Reservada, Some(m.usuario_id)).await;
// agenda.rs, junto al `cambio` de cancelada
self.avisos.equipo(m.barberia_id, orden.cita, NovedadDeEquipo::Cancelada, Some(m.usuario_id)).await;
```

(Los nombres de campo de `Cita` son los de `puertos_reservas.rs`.)

- [x] **Pruebas de API:** un miembro activa y quita (204); sin sesión → 401; otra barbería → 404; reservar en línea envía al dueño suscrito; con el envío caído, reservar y cancelar siguen respondiendo bien.
- [x] Rutas en `api/src/avisos.rs`, con el extractor `Token` y `Path(id)` como en `calificaciones.rs`. En `main.rs`: `.merge(api::avisos_equipo(Arc::new(AvisosEquipo::new(identidades.clone(), Arc::new(RepositorioPostgres::new(base.clone()))))))` y `con_avisos(avisos.clone())` en `reservas` y `enlaces`.
- [x] Contrato y tipos. `cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt`. Commit `feat: rutas de los avisos al equipo`.

### Task 4: Botón en «Más», salir y service worker

**Files:**
- Create: `web/src/features/panel/{AvisosDelEquipo.tsx,AvisosDelEquipo.test.tsx}`
- Modify: `web/src/api/{avisos.ts,avisos.test.ts}`, `web/public/avisos-sw.js`, `web/src/avisosSw.test.ts`, `web/src/features/panel/{Panel.tsx,Protegida.tsx}`, `docs/operacion/despliegue.md`, `docs/superpowers/pendientes.md`

**Interfaces (Produces):**

```ts
export const avisosEquipoActivos = (barberia: string) => boolean; // marca `avisos-equipo:{barberia}` → token
export async function activarAvisosEquipo(barberia: string, sesion: string): Promise<boolean>;
export async function quitarAvisosEquipo(barberia: string, sesion: string): Promise<void>;
/** Antes de salir: este celular deja de recibir en todas las barberías. Nunca falla. */
export async function olvidarAvisosEquipo(sesion: () => Promise<string>): Promise<void>;
```

`AvisosDelEquipo({ barberia })`, entre las cifras y el mosaico del dueño y del barbero:

| Estado de `soporte()` y permiso | Muestra |
|---|---|
| `no` | Nada |
| `instalar` | «Para recibir avisos en iPhone, toca Compartir y luego “Agregar a inicio”. Después abre parce-flow desde el icono.» |
| Bloqueado | «Las notificaciones están bloqueadas. Actívalas en los ajustes de tu navegador para este sitio.» |
| Sin activar | Botón «Avisarme de las reservas» (icono `Bell`) |
| Activado | «Recibes avisos en este celular» y «Quitar» |
| Falló | `role="alert"`: «No se pudo activar. Intenta de nuevo.» |

- [x] **Pruebas:**
  - `avisos.ts`: activar hace `PUT /v1/barberias/1/avisos` con la sesión y guarda la marca; sin permiso no llama; `olvidarAvisosEquipo` hace un `DELETE` por cada marca y las borra; si el `DELETE` falla, llama a `deleteToken` y borra la marca igual; sin marcas no pide la sesión.
  - Componente: cada fila de la tabla.
  - `Protegida`: «Salir» olvida los avisos antes de `auth.salir()`.
  - Service worker: con `ruta` en los datos, `data` la guarda y el toque la abre sin mirar la caché; una `ruta` que no empiece por `/b/` se ignora.
- [x] Ver que fallan. En `avisos.ts`:

```ts
const marcaEquipo = (barberia: string) => `avisos-equipo:${barberia}`;

export const avisosEquipoActivos = (barberia: string) =>
  localStorage.getItem(marcaEquipo(barberia)) !== null;

export async function activarAvisosEquipo(barberia: string, sesion: string): Promise<boolean> {
  const token = await obtenerToken();
  if (!token) return false;
  await pedir<void>(`/barberias/${barberia}/avisos`, sesion, { metodo: 'PUT', cuerpo: { token } });
  localStorage.setItem(marcaEquipo(barberia), token);
  return true;
}

export async function quitarAvisosEquipo(barberia: string, sesion: string): Promise<void> {
  const token = localStorage.getItem(marcaEquipo(barberia)) ?? '';
  await pedir<void>(`/barberias/${barberia}/avisos`, sesion, {
    metodo: 'DELETE',
    cuerpo: { token },
  });
  localStorage.removeItem(marcaEquipo(barberia));
}

export async function olvidarAvisosEquipo(sesion: () => Promise<string>): Promise<void> {
  const barberias = Object.keys(localStorage)
    .filter((c) => c.startsWith('avisos-equipo:'))
    .map((c) => c.slice('avisos-equipo:'.length));
  if (barberias.length === 0) return;
  try {
    const token = await sesion();
    await Promise.all(barberias.map((b) => quitarAvisosEquipo(b, token)));
  } catch {
    // Sin poder avisar a la API, se anula el registro del celular: FCM lo dará por desaparecido.
    barberias.forEach((b) => localStorage.removeItem(marcaEquipo(b)));
    try {
      const { getMessaging, deleteToken } = await import('firebase/messaging');
      await deleteToken(getMessaging());
    } catch {
      /* Salir no se bloquea por esto. */
    }
  }
}
```

`getMessaging()` necesita la app ya iniciada: sacar de `obtenerToken` una función `mensajeria()` que la inicie y usarla en ambos.

Service worker:

```js
// en `push`
data: { cita: datos.cita, ruta: datos.ruta },
// en `notificationclick`, antes de la caché
const { cita, ruta } = evento.notification.data;
if (ruta?.startsWith('/b/')) return self.clients.openWindow(ruta);
```

`Protegida`: `onClick={() => void olvidarAvisosEquipo(() => auth.token()).finally(() => auth.salir())}`.

- [x] `npm test && npm run typecheck && npm run lint && npm run build && npx playwright test`; detector de impeccable sobre lo cambiado; capturas de «Más» a 360 px en claro, oscuro y color propio.
- [x] `despliegue.md`: la migración 0016 entra con las demás; no hay variables nuevas. `pendientes.md`: la tanda 2 queda programada; prueba real en Android y iPhone instalado (dueño y barbero; salir deja de avisar).
- [x] Commit `feat: avisos al equipo en «Más»` y `git push`.

## Cambios al ejecutar

- El respaldo de «Salir» no usa `deleteToken` de Firebase, que registraría un service worker que no existe: anula la suscripción push del navegador.
- `activarAvisosEquipo` y `quitarAvisosEquipo` reciben la sesión como función: el permiso tiene que pedirse antes de esperar nada.
- Las pruebas de `AvisosEquipo` (token corto y no miembro) están en las de la API.
- El panel no usa el color de la barbería: las capturas fueron en claro y oscuro.
