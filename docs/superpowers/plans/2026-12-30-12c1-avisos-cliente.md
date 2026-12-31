# Notificaciones, tanda 1 (cliente y web instalable): plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax. Cada tarea va con pruebas primero (superpowers:test-driven-development).

**Goal:** El cliente activa en su celular el recordatorio de su cita y se entera si la barbería la mueve o la cancela; la web se puede instalar.

**Architecture:** Tabla `suscripcion_aviso` usada solo por el rol público, fijado a la cita. Un caso de uso `Avisos` con tres puertos (repositorio, envío y programación). Cloud Tasks llama a `/v1/interno/recordatorios`; la agenda avisa los cambios por un puerto que por defecto no hace nada. La web recibe mensajes de datos de FCM en un service worker propio.

**Tech Stack:** Rust (axum, sqlx, reqwest, jsonwebtoken), PostgreSQL, Firebase Cloud Messaging HTTP v1, Cloud Tasks v2, React, Vite, Vitest, Cloudflare Worker.

Spec: [12c](../specs/2026-12-30-12c-notificaciones-design.md). Rama: `feature/notificaciones`. La tanda 2 (equipo) lleva su propio plan.

## Global Constraints

- El recordatorio sale `plazo_cancelacion_h + 1` horas antes del inicio. Una tarea se programa como máximo a 29 días.
- Máximo 3 dispositivos por cita; al pasarse se borra el más antiguo.
- El aviso nunca lleva celular, apellido, nota ni el código de la cita.
- Un aviso que falla nunca bloquea reservar, cancelar ni reprogramar. Los registros no llevan tokens ni datos personales.
- Sin configurar, la API arranca igual; sin `VITE_FIREBASE_VAPID_KEY` la web no muestra el botón.
- Texto de interfaz en español, de tú; iconos SVG; controles de 44 px.
- Sin Prettier en `web/`. `.gitignore` y `backend/.sqlx/` no van en los commits.
- `CARGO_TARGET_DIR=target/otra` si hay una API corriendo. Base local en el puerto 5433.
- Contrato: `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato` y `npm run api:tipos`.
- Los commits terminan con `Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>`. Sin pull request.

---

### Task 1: Reglas y tabla

**Files:**
- Create: `backend/crates/domain/src/aviso.rs`, `backend/migrations/0015_avisos.sql`, `backend/crates/infrastructure/tests/esquema_avisos.rs`
- Modify: `backend/crates/domain/src/lib.rs`

**Interfaces (Produces):**
```rust
pub const MAX_DIAS_TAREA: i64 = 29;
pub struct Programado { pub cuando: i64, pub revisar: bool } // segundos UTC
pub fn programar_recordatorio(inicio: i64, plazo_h: i32, ahora: i64) -> Option<Programado>;
/// «viernes 2 de enero, 3:00 p. m.»
pub fn cuando_en_palabras(fecha: Fecha, minuto: u16) -> String;
pub fn token_valido(token: &str) -> bool; // 20..=4096, ASCII alfanumérico o `-_:`
```

- [x] **Pruebas** en `aviso.rs`:

```rust
#[test]
fn sale_una_hora_antes_del_plazo() {
    let p = programar_recordatorio(100_000, 2, 0).unwrap();
    assert_eq!((p.cuando, p.revisar), (100_000 - 3 * 3600, false));
    assert_eq!(programar_recordatorio(100_000, 0, 0).unwrap().cuando, 100_000 - 3600);
}

#[test]
fn si_la_hora_ya_paso_no_se_programa() {
    assert!(programar_recordatorio(3 * 3600, 2, 0).is_none());
    assert!(programar_recordatorio(3 * 3600 + 1, 2, 0).is_some());
}

#[test]
fn a_mas_de_29_dias_se_programa_para_revisar() {
    let p = programar_recordatorio(60 * 86_400, 2, 1000).unwrap();
    assert_eq!((p.cuando, p.revisar), (1000 + 29 * 86_400, true));
}

#[test]
fn la_fecha_en_palabras() {
    let f = Fecha::desde_iso("2027-01-01").unwrap();
    assert_eq!(cuando_en_palabras(f, 900), "viernes 1 de enero, 3:00 p. m.");
    assert_eq!(cuando_en_palabras(f, 0), "viernes 1 de enero, 12:00 a. m.");
    assert_eq!(cuando_en_palabras(f, 725), "viernes 1 de enero, 12:05 p. m.");
}
```

- [x] `cargo test -p domain aviso`: falla. Implementar:

```rust
pub fn programar_recordatorio(inicio: i64, plazo_h: i32, ahora: i64) -> Option<Programado> {
    let envio = inicio - (i64::from(plazo_h) + 1) * 3600;
    let tope = ahora + MAX_DIAS_TAREA * 86_400;
    (envio > ahora).then(|| Programado { cuando: envio.min(tope), revisar: envio > tope })
}

pub fn cuando_en_palabras(fecha: Fecha, minuto: u16) -> String {
    const DIAS: [&str; 7] =
        ["jueves", "viernes", "sábado", "domingo", "lunes", "martes", "miércoles"];
    const MESES: [&str; 12] = ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio",
        "agosto", "septiembre", "octubre", "noviembre", "diciembre"];
    let iso = fecha.to_string();
    // El día 0 (1970-01-01) fue jueves.
    let semana = DIAS[fecha.dias().rem_euclid(7) as usize];
    let mes = MESES[iso[5..7].parse::<usize>().unwrap_or(1) - 1];
    let dia = iso[8..].trim_start_matches('0');
    let (h, m) = (minuto / 60, minuto % 60);
    let hora = if h % 12 == 0 { 12 } else { h % 12 };
    let franja = if h < 12 { "a. m." } else { "p. m." };
    format!("{semana} {dia} de {mes}, {hora}:{m:02} {franja}")
}
```

- [x] **Migración** `0015_avisos.sql`:

```sql
-- Avisos push (spec 12c). La tanda 2 añade los del equipo.
CREATE TABLE suscripcion_aviso (
  barberia_id uuid NOT NULL REFERENCES barberia (id),
  cita_id     uuid NOT NULL REFERENCES cita (id),
  token       text NOT NULL CHECK (char_length(token) <= 4096),
  -- Inicio (segundos UTC) de la cita ya recordada a este dispositivo.
  recordado_de bigint,
  creada_en   timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (cita_id, token)
);
CREATE INDEX suscripcion_aviso_barberia ON suscripcion_aviso (barberia_id);
ALTER TABLE suscripcion_aviso ENABLE ROW LEVEL SECURITY;

GRANT SELECT, DELETE, INSERT (barberia_id, cita_id, token), UPDATE (recordado_de)
  ON suscripcion_aviso TO parce_publico;

CREATE POLICY publico_cita ON suscripcion_aviso TO parce_publico
  USING (barberia_id = ctx_barberia() AND cita_id::text = current_setting('app.cita', true))
  WITH CHECK (barberia_id = ctx_barberia() AND cita_id::text = current_setting('app.cita', true)
    AND EXISTS (SELECT 1 FROM cita c WHERE c.id = cita_id AND c.barberia_id = ctx_barberia()));

CREATE FUNCTION limpiar_avisos_pasados() RETURNS void
LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  DELETE FROM suscripcion_aviso s USING cita c
  WHERE c.id = s.cita_id AND s.barberia_id = ctx_barberia() AND upper(c.periodo) < now();
$$;
REVOKE ALL ON FUNCTION limpiar_avisos_pasados() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION limpiar_avisos_pasados() TO parce_publico;

CREATE FUNCTION avisos_olvidan_cliente() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  DELETE FROM suscripcion_aviso WHERE cita_id = NEW.id;
  RETURN NEW;
END $$;
CREATE TRIGGER cita_olvida_avisos AFTER UPDATE OF anonimizada_en ON cita
  FOR EACH ROW WHEN (NEW.anonimizada_en IS NOT NULL)
  EXECUTE FUNCTION avisos_olvidan_cliente();
```

- [x] **Pruebas de esquema** (ayudantes de `esquema_calificaciones.rs`): el público no inserta ni ve las de una cita distinta de `app.cita`, ni una cita de otra barbería; `limpiar_avisos_pasados` borra solo las pasadas de su barbería; anonimizar borra las de la cita.
- [x] `sqlx migrate run && cargo test -p domain -p infrastructure`. Commit `feat: reglas y tabla de los avisos`.

### Task 2: Caso de uso `Avisos`

**Files:**
- Create: `backend/crates/application/src/{puertos_avisos.rs,avisos.rs}`, `backend/crates/application/tests/avisos.rs`
- Modify: `application/src/{lib.rs,puertos.rs}` (`Reloj::segundos`, `ErrorAcceso::AvisoNoProgramado`)

**Interfaces (Produces):**
```rust
// puertos.rs, dentro de `Reloj`
fn segundos(&self) -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

// puertos_avisos.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tarea { pub barberia: Uuid, pub cita: Uuid, pub inicio: i64, pub revisar: bool }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aviso { pub titulo: String, pub cuerpo: String, pub cita: Uuid }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Envio { Enviado, Desaparecido }
pub struct ErrorAviso(pub String);
pub struct CitaAviso {
    pub barberia: String, pub fecha: Fecha, pub minuto: u16, pub inicio: i64,
    pub plazo_h: i32, pub en_pie: bool, pub asiste: bool,
}
pub struct Suscrito { pub token: String, pub recordado_de: Option<i64> }

#[async_trait] pub trait EnviadorDeAvisos: Send + Sync {
    async fn enviar(&self, token: &str, aviso: &Aviso) -> Result<Envio, ErrorAviso>;
}
#[async_trait] pub trait ProgramadorDeRecordatorios: Send + Sync {
    async fn programar(&self, tarea: &Tarea, cuando: i64) -> Result<(), ErrorAviso>;
}
#[async_trait] pub trait RepositorioAvisos: Send + Sync {
    async fn cita(&self, barberia: Uuid, cita: Uuid) -> Result<Option<CitaAviso>, ErrorRepositorio>;
    /// Limpia las pasadas y deja como máximo 3 por cita.
    async fn guardar(&self, barberia: Uuid, cita: Uuid, token: &str) -> Result<(), ErrorRepositorio>;
    async fn quitar(&self, barberia: Uuid, cita: Uuid, token: &str) -> Result<(), ErrorRepositorio>;
    async fn suscritos(&self, barberia: Uuid, cita: Uuid) -> Result<Vec<Suscrito>, ErrorRepositorio>;
    async fn recordado(&self, barberia: Uuid, cita: Uuid, token: &str, inicio: i64)
        -> Result<(), ErrorRepositorio>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CambioDeCita { Movida, Cancelada }
#[async_trait] pub trait AvisosDeCambios: Send + Sync {
    async fn cambio(&self, barberia: Uuid, cita: Uuid, cambio: CambioDeCita);
}
pub struct SinAvisos; // implementa AvisosDeCambios sin hacer nada

// avisos.rs
impl Avisos {
    pub fn new(repositorio: Arc<dyn RepositorioAvisos>, enviador: Arc<dyn EnviadorDeAvisos>,
        programador: Arc<dyn ProgramadorDeRecordatorios>, firma: Arc<dyn FirmaDeEnlaces>,
        reloj: Arc<dyn Reloj>) -> Self;
    /// Devuelve la cita, para que el celular guarde a qué enlace abrir.
    pub async fn activar(&self, codigo: &str, token: &str) -> Result<Uuid, ErrorAcceso>;
    pub async fn quitar(&self, codigo: &str, token: &str) -> Result<(), ErrorAcceso>;
    pub async fn recordar(&self, tarea: Tarea) -> Result<(), ErrorAviso>;
}
impl AvisosDeCambios for Avisos;
```

- [x] **Pruebas** con repositorio, enviador y programador en memoria y un reloj con `segundos` fijo:
  - `activar`: programa y guarda; código malo → `CitaNoEncontrada`; token corto → `DatoNoValido("token")`; cita no en pie o ya empezada → `CitaCambio`; hora del recordatorio pasada → guarda sin programar; programador que falla → `AvisoNoProgramado` y nada guardado.
  - `recordar`: envía y marca; repetido no envía; `inicio` distinto, cita cancelada, inexistente o ya empezada → `Ok` sin envío; `revisar` → no envía y programa otra; `Desaparecido` → quita; un envío que falla → `Err`, y al reintentar solo recibe el que faltaba.
  - `cambio`: `Movida` envía «Tu cita cambió» y programa otra tarea; `Cancelada` envía «Tu cita fue cancelada» sin programar; sin suscritos no programa; un fallo no se propaga.
  - Ningún `Aviso` contiene apellido, celular ni el código.
- [x] Ver que fallan. Implementar:

```rust
pub async fn activar(&self, codigo: &str, token: &str) -> Result<Uuid, ErrorAcceso> {
    let (barberia, cita) = self.firma.leer(codigo).ok_or(ErrorAcceso::CitaNoEncontrada)?;
    if !token_valido(token) {
        return Err(ErrorAcceso::DatoNoValido("token"));
    }
    let c = self.repositorio.cita(barberia, cita).await?.ok_or(ErrorAcceso::CitaNoEncontrada)?;
    let ahora = self.reloj.segundos();
    if !c.en_pie || c.inicio <= ahora {
        return Err(ErrorAcceso::CitaCambio);
    }
    // Primero la tarea: si no se puede programar, no queda una suscripción sin recordatorio.
    self.programar(barberia, cita, &c, ahora).await.map_err(|_| ErrorAcceso::AvisoNoProgramado)?;
    self.repositorio.guardar(barberia, cita, token).await?;
    Ok(cita)
}

async fn programar(&self, barberia: Uuid, cita: Uuid, c: &CitaAviso, ahora: i64)
    -> Result<(), ErrorAviso> {
    let Some(p) = programar_recordatorio(c.inicio, c.plazo_h, ahora) else { return Ok(()) };
    let tarea = Tarea { barberia, cita, inicio: c.inicio, revisar: p.revisar };
    self.programador.programar(&tarea, p.cuando).await
}

pub async fn recordar(&self, t: Tarea) -> Result<(), ErrorAviso> {
    let repo = |e: ErrorRepositorio| ErrorAviso(e.0);
    let Some(c) = self.repositorio.cita(t.barberia, t.cita).await.map_err(repo)? else {
        return Ok(());
    };
    let ahora = self.reloj.segundos();
    if !c.en_pie || c.inicio != t.inicio || c.inicio <= ahora {
        return Ok(());
    }
    if t.revisar {
        return self.programar(t.barberia, t.cita, &c, ahora).await;
    }
    let cuando = cuando_en_palabras(c.fecha, c.minuto);
    let pide = if c.asiste { "" } else { " Confirma que asistes o cancela." };
    let aviso = Aviso {
        titulo: format!("Tu cita en {}", c.barberia),
        cuerpo: format!("Es el {cuando}.{pide}"),
        cita: t.cita,
    };
    let mut fallo = None;
    for s in self.repositorio.suscritos(t.barberia, t.cita).await.map_err(repo)? {
        if s.recordado_de == Some(t.inicio) {
            continue;
        }
        match self.enviador.enviar(&s.token, &aviso).await {
            Ok(Envio::Enviado) => self.repositorio
                .recordado(t.barberia, t.cita, &s.token, t.inicio).await.map_err(repo)?,
            Ok(Envio::Desaparecido) => self.repositorio
                .quitar(t.barberia, t.cita, &s.token).await.map_err(repo)?,
            Err(e) => fallo = Some(e),
        }
    }
    fallo.map_or(Ok(()), Err)
}
```

`cambio`: lee la cita y los suscritos; sin suscritos, sale. `Movida`: título «Tu cita cambió», cuerpo «{barbería}: ahora es el {cuando}.», y vuelve a programar. `Cancelada`: «Tu cita fue cancelada», «{barbería} canceló tu cita del {cuando}.». Cada error se escribe con `eprintln!` sin el token.

- [x] `cargo test -p application && cargo clippy --all-targets -- -D warnings && cargo fmt`. Commit `feat: caso de uso de los avisos`.

### Task 3: Adaptadores de Google y PostgreSQL

**Files:**
- Create: `backend/crates/infrastructure/src/{google.rs,fcm.rs,tareas.rs}`, `infrastructure/src/postgres/avisos.rs`, `infrastructure/tests/{fcm.rs,tareas.rs,avisos.rs}`
- Modify: `infrastructure/src/{lib.rs,senal.rs,firebase.rs,postgres.rs}`

**Interfaces (Produces):**
```rust
// google.rs: se saca de senal.rs (Cuenta, Pase, token()), sin cambiar su comportamiento.
pub struct PaseDeGoogle { pub cuenta: Cuenta, /* clave, cliente, alcance, caché */ }
impl PaseDeGoogle {
    pub fn new(cuenta_json: &str, alcance: &'static str) -> Result<Self, String>;
    pub async fn token(&self) -> Result<String, String>;
}
// fcm.rs: EnviadorDeAvisos
pub struct Fcm; // Fcm::new(cuenta_json), Fcm::en(api, cuenta_json)
// tareas.rs: ProgramadorDeRecordatorios y verificador de la llamada
pub struct CloudTasks;    // ::new(cuenta_json, cola, url), ::en(api, cuenta_json, cola, url)
pub struct VerificadorDeTareas; // ::new(url, correo, Box<dyn FuenteDeClaves>)
impl VerificadorDeTareas { pub async fn verificar(&self, token: &str) -> bool; }
```

Contratos HTTP:

| Adaptador | Petición |
|---|---|
| `Fcm` (alcance `https://www.googleapis.com/auth/firebase.messaging`) | `POST {api}/v1/projects/{project_id}/messages:send` con `{"message":{"token":t,"data":{"titulo":..,"cuerpo":..,"cita":..},"webpush":{"headers":{"Urgency":"high","TTL":"3600"}}}}`. 2xx → `Enviado`; 404 → `Desaparecido`; lo demás → `Err` |
| `CloudTasks` (alcance `https://www.googleapis.com/auth/cloud-tasks`) | `POST {api}/v2/{cola}/tasks` con `{"task":{"scheduleTime":"<RFC 3339>","httpRequest":{"url":u,"httpMethod":"POST","headers":{"Content-Type":"application/json"},"body":"<base64 de la tarea>","oidcToken":{"serviceAccountEmail":client_email,"audience":u}}}}}` |

`scheduleTime` sale de los segundos con `jiff::Timestamp::from_second(n)` si `jiff` ya es dependencia (ver `reloj.rs`); si usa otra librería de fechas, la misma.
El cuerpo de la tarea es `{"barberia":uuid,"cita":uuid,"inicio":n,"revisar":bool}`.
`VerificadorDeTareas`: claves de `https://www.googleapis.com/oauth2/v3/certs` (añadir `ClavesDeGoogle::en(url)`), RS256, `aud` = url, `iss` = `https://accounts.google.com`, `email` = correo y `email_verified`. Reutiliza la caché de claves de `VerificadorFirebase` (sacarla a un tipo `CacheDeClaves`).

- [x] **Pruebas** contra el servidor local de `tests/senal.rs` (moverlo a `tests/comun/mod.rs`): cuerpo y ruta de cada petición, los tres resultados de `Fcm`, error de Cloud Tasks sin URL ni clave en el mensaje; verificador: válido, otra audiencia, otro correo, vencido y firma ajena (claves de prueba como en `tests/firebase.rs`). `tests/senal.rs` sigue en verde.
- [x] `postgres/avisos.rs`: `impl RepositorioAvisos for RepositorioPublico`. Cada método: `abrir(barberia)` y `fijar(&mut tx, "app.cita", ..)`. `cita`:

```sql
SELECT n.nombre AS barberia, n.plazo_cancelacion_h,
       to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'YYYY-MM-DD') AS "fecha!",
       to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'HH24:MI') AS "hora!",
       extract(epoch FROM lower(c.periodo))::bigint AS "inicio!",
       (c.estado IN ('reservada', 'confirmada')) AS "en_pie!",
       (c.asistencia_en IS NOT NULL) AS "asiste!"
FROM cita c JOIN barberia n ON n.id = c.barberia_id
WHERE c.barberia_id = $1 AND c.id = $2 AND c.anonimizada_en IS NULL
```

`guardar`: `SELECT limpiar_avisos_pasados()`, `INSERT ... ON CONFLICT DO NOTHING`, y

```sql
DELETE FROM suscripcion_aviso WHERE cita_id = $1 AND token NOT IN (
  SELECT token FROM suscripcion_aviso WHERE cita_id = $1
  ORDER BY creada_en DESC, token LIMIT 3)
```

- [x] Prueba con PostgreSQL (`tests/avisos.rs`): guardar dos veces el mismo token deja una fila; el cuarto borra el más antiguo; `recordado` se lee en `suscritos`.
- [x] `cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt`. Commit `feat: envío y programación de avisos`.

### Task 4: API y cambios de la agenda

**Files:**
- Create: `backend/crates/api/src/avisos.rs`, `api/tests/avisos.rs`
- Modify: `api/src/{lib.rs,publico.rs,errores.rs,openapi.rs,main.rs}`, `application/src/{agenda.rs,agendar.rs}`, `application/tests/agenda.rs`, `backend/.env.example`, `backend/openapi.json`, `web/src/api/esquema.d.ts`

**Interfaces:**
- Consumes: `Avisos`, `VerificadorDeTareas`, `Agenda::con_avisos(Arc<dyn AvisosDeCambios>)`.
- Produces: `PUT /v1/publico/cita/avisos {token}` → `200 {cita}`; `DELETE` igual → 204; `POST /v1/interno/recordatorios` (cuerpo de la tarea, `Authorization: Bearer`) → 204, 403 sin token válido, 503 para que Cloud Tasks reintente. Error `aviso_no_programado` → 503.

- [x] **Pruebas de la agenda:** `cambiar` a cancelada con `Resultado::Hecho` avisa `Cancelada`; `Repetido` y otros estados no avisan; `mover` con otra hora o fecha avisa `Movida`; solo otro barbero o servicio, o un reintento, no.
- [x] Implementar en `Agenda` un campo `avisos: Arc<dyn AvisosDeCambios>` (por defecto `SinAvisos`), llamado después de guardar:

```rust
// agenda.rs, en `cambiar`: guardar el resultado antes del `match`.
if resultado == Resultado::Hecho && orden.hacia == EstadoCita::Cancelada {
    self.avisos.cambio(m.barberia_id, orden.cita, CambioDeCita::Cancelada).await;
}
// agendar.rs, en `mover`
if resultado == Resultado::Hecho
    && (p.turno.fecha, p.turno.minuto) != (cita.fecha, cita.minuto)
{
    self.avisos.cambio(m.barberia_id, p.cita, CambioDeCita::Movida).await;
}
```

- [x] **Pruebas de API** (como `tests/publico.rs`, con enviador y programador en memoria): activar y quitar; código alterado → 404; programador caído → 503 `aviso_no_programado`; ruta interna sin token → 403; reservar y cancelar funcionan con el envío caído; las rutas cuentan en el límite `acciones`.
- [x] `api::avisos(Arc<Avisos>, Arc<VerificadorDeTareas> | None, cabecera_ip)` como router propio con su `Limitador`; la ruta interna sin límite. En `main.rs`, con `FIREBASE_CUENTA_SERVICIO`, `TAREAS_COLA` y `TAREAS_URL` presentes se montan `Fcm` y `CloudTasks` (correo = `client_email` de la cuenta) y `agenda.con_avisos`; si falta una, `Avisos` usa adaptadores que devuelven `Err` y la ruta interna responde 403. Documentar ambas variables en `.env.example`.
- [x] Contrato y tipos. `cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt`. Commit `feat: rutas de los avisos y cambios desde la agenda`.

### Task 5: Web instalable y service worker

**Files:**
- Create: `web/public/{manifest.webmanifest,manifest-cita.webmanifest,avisos-sw.js,icono-192.png,icono-512.png,icono-180.png}`, `web/scripts/iconos.mjs`, `web/src/avisosSw.test.ts`
- Modify: `web/index.html`, `web/worker/{index.ts,index.test.ts}`

**Interfaces (Produces):** `/avisos-sw.js`; caché `avisos` con la entrada `/aviso/{cita}` cuyo texto es la ruta `/c#codigo`.

- [x] **Iconos:** `iconos.mjs` abre con Playwright (`chromium`) una página con las tres barras de `Logo.tsx` centradas al 60 % sobre `#0b0b0c` y captura a 192, 512 y 180 px. `node scripts/iconos.mjs`; revisar los tres PNG.
- [x] **Manifiestos.** `manifest.webmanifest`:

```json
{ "name": "parce-flow", "short_name": "parce-flow", "lang": "es", "start_url": "/",
  "display": "standalone", "background_color": "#0b0b0c", "theme_color": "#0b0b0c",
  "icons": [
    { "src": "/icono-192.png", "sizes": "192x192", "type": "image/png" },
    { "src": "/icono-512.png", "sizes": "512x512", "type": "image/png" } ] }
```

`manifest-cita.webmanifest` es igual sin `start_url`: así el icono abre la dirección desde la que se instaló, que es la de la cita. En `index.html`: `<link rel="manifest" href="/manifest.webmanifest">` y `<link rel="apple-touch-icon" href="/icono-180.png">`.

- [x] **Prueba** del service worker: cargar `public/avisos-sw.js` con un `self` falso; un `push` con `{"data":{"titulo":"T","cuerpo":"C","cita":"u1"}}` llama `showNotification('T', {body:'C', tag:'u1', ...})`; un `push` sin datos no rompe; el clic abre la ruta guardada y, sin ella, `/`.
- [x] **`avisos-sw.js`:**

```js
/* Recibe los avisos de parce-flow. No guarda páginas (eso es del spec 07e). */
self.addEventListener('push', (evento) => {
  const datos = evento.data?.json()?.data;
  if (!datos?.titulo) return;
  evento.waitUntil(
    self.registration.showNotification(datos.titulo, {
      body: datos.cuerpo,
      tag: datos.cita,
      renotify: true,
      icon: '/icono-192.png',
      data: { cita: datos.cita },
    }),
  );
});

self.addEventListener('notificationclick', (evento) => {
  evento.notification.close();
  evento.waitUntil(
    (async () => {
      const cache = await caches.open('avisos');
      const guardada = await cache.match(`/aviso/${evento.notification.data.cita}`);
      await self.clients.openWindow(guardada ? await guardada.text() : '/');
    })(),
  );
});
```

- [x] CSP en `worker/index.ts`: añadir `https://fcmregistrations.googleapis.com https://firebaseinstallations.googleapis.com` a `connect-src`, con su prueba.
- [x] `npm test && npm run typecheck && npm run lint && npm run build` (en `dist/` están el service worker, los manifiestos e iconos). Commit `feat: web instalable y service worker de avisos`.

### Task 6: Botón «Avisarme», despliegue y revisión

**Files:**
- Create: `web/src/api/avisos.ts`, `web/src/features/cita/{AvisarCita.tsx,AvisarCita.test.tsx}`
- Modify: `web/src/features/cita/Cita.tsx`, `web/src/features/reserva/Tiquete.tsx`, `web/src/vite-env.d.ts` si existe, `web/.env.example`, `.github/workflows/publicar.yml`, `docs/operacion/despliegue.md`, `docs/superpowers/pendientes.md`

**Interfaces (Produces):**
```ts
// api/avisos.ts
export type Soporte = 'si' | 'no' | 'instalar'; // 'instalar': iPhone sin instalar
export function soporte(): Soporte;
export function permisoBloqueado(): boolean;
/** Pide el permiso y devuelve el token; null si la persona dice que no. */
export async function obtenerToken(): Promise<string | null>;
export async function activarAvisos(codigo: string): Promise<boolean>;
export async function quitarAvisos(codigo: string): Promise<void>;
export function avisosActivos(codigo: string): boolean;
```
`soporte`: sin `VITE_FIREBASE_VAPID_KEY` → `no`; iOS sin `display-mode: standalone` → `instalar`; sin `serviceWorker`, `PushManager` o `Notification` → `no`.
`obtenerToken`: `Notification.requestPermission()` (llamado directamente desde el toque, antes de cualquier `await` de importación), registrar `/avisos-sw.js`, `import('firebase/messaging')` y `getToken(getMessaging(app), { vapidKey, serviceWorkerRegistration })`, con `app = getApps()[0] ?? initializeApp({ apiKey, authDomain, projectId, appId, messagingSenderId })`.
`activarAvisos`: `PUT /publico/cita/avisos` con `X-Codigo-Cita`; guarda en `caches` `/aviso/{cita}` → `/c#{codigo}` y en `localStorage` `avisos:{codigo}` → token.
`quitarAvisos`: `DELETE` con ese token y borra la marca local.

`AvisarCita({ codigo })`:

| Estado | Muestra |
|---|---|
| `no` | Nada |
| `instalar` | «Para que te avisemos en iPhone, toca Compartir y luego “Agregar a inicio”. Después abre parce-flow desde el icono.» |
| Permiso bloqueado | «Las notificaciones están bloqueadas. Actívalas en los ajustes de tu navegador para este sitio.» |
| Sin activar | Botón «Avisarme antes de mi cita» (icono `Bell`) |
| Activado | «Te avisaremos antes de tu cita» y botón «Quitar» |
| Falló | `role="alert"`: «No se pudo activar. Intenta de nuevo.», con el botón |

Con `soporte() !== 'no'` cambia el `<link rel="manifest">` a `/manifest-cita.webmanifest` mientras el componente está montado, y lo restaura al salir.

- [x] **Pruebas** con `vi.mock('../../api/avisos')`: cada fila de la tabla; activar y quitar; en `Cita` aparece solo con la cita en pie y no pasada; en `Tiquete`, siempre. Pruebas de `avisos.ts` para `soporte()` y que `activarAvisos` no llama a la API si no hay token.
- [x] Implementar y poner `<AvisarCita codigo={...} />` en `Cita.tsx` (dentro de `abierta`, sobre «Cómo llegar») y en `Tiquete.tsx` (bajo el bloque del enlace).
- [x] **Despliegue:** en `publicar.yml`, `VITE_FIREBASE_SENDER_ID` y `VITE_FIREBASE_VAPID_KEY` desde `vars[{prefijo}_…]`, y en `--set-env-vars` `TAREAS_COLA=projects/$PROYECTO/locations/$REGION/queues/recordatorios` y `TAREAS_URL=${{ vars[format('{0}_URL_WEB', …)] }}/v1/interno/recordatorios` (usar la variable de la dirección pública que ya use el paso «Comprobar»). En `despliegue.md`: activar `cloudtasks.googleapis.com` y `fcm.googleapis.com`; `gcloud tasks queues create recordatorios --location $REGION --max-attempts 5`; dar a la cuenta de `parce-firebase` `roles/cloudtasks.enqueuer`, `roles/firebasecloudmessaging.admin` y `roles/iam.serviceAccountUser` sobre sí misma; generar la clave web en Firebase › Cloud Messaging.
- [x] `npm test && npm run typecheck && npm run lint && npx playwright test`; detector de impeccable sobre lo cambiado; capturas a 360 px en claro, oscuro y color propio. `cargo test`.
- [x] Anotar en `pendientes.md`: prueba real en Android y en iPhone instalado (que el icono abra la cita, que llegue el aviso y que el clic abra el enlace); la política de `/privacidad` debe mencionar el identificador del dispositivo y el paso por Google. Commit `feat: botón para avisar antes de la cita` y `git push`.
