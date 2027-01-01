# Cuenta del cliente, tanda 1: plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax. Cada tarea va con pruebas primero (superpowers:test-driven-development).

**Goal:** El cliente entra con Google o correo, guarda sus citas, ve las próximas y el historial de todas las barberías y puede eliminar su cuenta.

**Architecture:** Dos tablas usadas solo por el rol público, aisladas por el `firebase_uid` de la sesión. Un caso de uso `Cuentas` que reutiliza `Enlaces` para leer cada cita con la barbería fijada, así que no hay políticas nuevas sobre `cita`. El perfil devuelve el código de cada cita guardada y sus acciones se hacen en `/c`, que ya existe.

**Tech Stack:** Rust (axum, sqlx, utoipa), PostgreSQL con RLS, Firebase Authentication, React, Vite, Vitest.

Spec: [16](../specs/2026-12-31-16-cuenta-cliente-design.md). Rama: `feature/version-2`. La tanda 2 (mis barberías, favoritas y app instalada) lleva su propio plan.

## Global Constraints

- Reservar sin cuenta sigue igual.
- Las citas nunca se buscan por celular ni por correo.
- Los roles de barbería (`parce_app`) no leen las tablas de cuentas.
- El código de la cita nunca va en una ruta ni en los registros: cabecera `X-Codigo-Cita` o detrás de `#`.
- Una cita pertenece a una sola cuenta. Guardarla dos veces no es un error.
- La cuenta de cliente no exige correo verificado y no da acceso al panel.
- Política y términos: versión `2026-12-31`.
- Texto de interfaz en español, de tú; iconos SVG; controles de 44 px; revisión a 360 px.
- Sin Prettier en `web/`. `.gitignore` y `backend/.sqlx/` no van en los commits.
- Base local en el puerto 5433. `CARGO_TARGET_DIR=target/otra` si hay una API corriendo.
- Tras una migración: `sqlx migrate run` antes de compilar (`query!` consulta la base).
- Contrato: `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato` y `npm run api:tipos`.
- Commits locales con `Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>`. **Sin push ni pull request** hasta que el usuario lo pida.

---

### Task 1: Tablas y aislamiento

**Files:**
- Create: `backend/migrations/0017_cuentas.sql`, `backend/crates/infrastructure/tests/esquema_cuentas.rs`

**Interfaces (Produces):** tablas `cuenta_cliente` y `cuenta_cita`; contexto `app.firebase_uid`.

- [ ] **Pruebas** en `esquema_cuentas.rs`, con las ayudas de `esquema_avisos.rs` (`valor`, `local`, `como`) y una cita por barbería. Cada caso fija el contexto con `SELECT set_config(...)` dentro de una transacción:
  1. `parce_publico` sin `app.firebase_uid` ve 0 filas en las dos tablas.
  2. La cuenta `u1` se crea con su uid; crearla con el uid de otra falla.
  3. `u1` vincula su cita solo con `app.barberia_id` y `app.cita` fijados a esa cita; con otra cita fijada falla.
  4. `u2` no ve ni borra el vínculo de `u1`, y su `INSERT ... ON CONFLICT (cita_id) DO NOTHING` afecta 0 filas.
  5. `parce_app` recibe «permission denied» al leer cualquiera de las dos.
  6. Al poner `cita.anonimizada_en`, el vínculo desaparece.
  7. Al borrar la cuenta, desaparecen sus vínculos y la cita sigue.
- [ ] `cargo test -p infrastructure --test esquema_cuentas`: falla porque las tablas no existen.
- [ ] **Migración** `0017_cuentas.sql`:

```sql
-- Cuenta del cliente (spec 16). Solo la usa el rol público, con el uid de la sesión.
CREATE FUNCTION ctx_uid() RETURNS text LANGUAGE sql STABLE
  RETURN nullif(current_setting('app.firebase_uid', true), '');

CREATE TABLE cuenta_cliente (
  id               uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  firebase_uid     text NOT NULL UNIQUE CHECK (char_length(firebase_uid) <= 128),
  nombre           text NOT NULL CHECK (char_length(nombre) BETWEEN 1 AND 80),
  celular          text CHECK (char_length(celular) <= 20),
  politica_version text NOT NULL,
  aceptada_en      timestamptz NOT NULL DEFAULT now(),
  creada_en        timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE cuenta_cita (
  cita_id     uuid PRIMARY KEY REFERENCES cita (id) ON DELETE CASCADE,
  barberia_id uuid NOT NULL REFERENCES barberia (id),
  cuenta_id   uuid NOT NULL REFERENCES cuenta_cliente (id) ON DELETE CASCADE,
  creada_en   timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX cuenta_cita_cuenta ON cuenta_cita (cuenta_id);

ALTER TABLE cuenta_cliente ENABLE ROW LEVEL SECURITY;
ALTER TABLE cuenta_cita ENABLE ROW LEVEL SECURITY;

GRANT SELECT, DELETE, INSERT (firebase_uid, nombre, celular, politica_version),
  UPDATE (nombre, celular, politica_version, aceptada_en)
  ON cuenta_cliente TO parce_publico;
GRANT SELECT, DELETE, INSERT (cita_id, barberia_id, cuenta_id) ON cuenta_cita TO parce_publico;

CREATE POLICY propia ON cuenta_cliente TO parce_publico
  USING (firebase_uid = ctx_uid()) WITH CHECK (firebase_uid = ctx_uid());

CREATE POLICY propia ON cuenta_cita TO parce_publico
  USING (cuenta_id IN (SELECT id FROM cuenta_cliente WHERE firebase_uid = ctx_uid()))
  WITH CHECK (cuenta_id IN (SELECT id FROM cuenta_cliente WHERE firebase_uid = ctx_uid())
    AND barberia_id = ctx_barberia()
    AND cita_id::text = current_setting('app.cita', true)
    AND EXISTS (SELECT 1 FROM cita c WHERE c.id = cita_id
      AND c.barberia_id = ctx_barberia() AND c.anonimizada_en IS NULL));

CREATE FUNCTION cuentas_olvidan_cliente() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  DELETE FROM cuenta_cita WHERE cita_id = NEW.id;
  RETURN NEW;
END $$;
CREATE TRIGGER cita_olvida_cuenta AFTER UPDATE OF anonimizada_en ON cita
  FOR EACH ROW WHEN (NEW.anonimizada_en IS NOT NULL)
  EXECUTE FUNCTION cuentas_olvidan_cliente();
```

- [ ] `cargo test -p infrastructure --test esquema_cuentas`: pasa. Commit `feat: tablas de la cuenta del cliente`.

### Task 2: Caso de uso y repositorio

**Files:**
- Create: `backend/crates/application/src/cuentas.rs`, `backend/crates/application/tests/cuentas.rs`, `backend/crates/infrastructure/src/postgres/cuentas.rs`, `backend/crates/infrastructure/tests/cuentas.rs`
- Modify: `application/src/lib.rs`, `application/src/identidad.rs` (error), `application/src/enlace.rs`, `infrastructure/src/postgres.rs` (`mod cuentas;`), `infrastructure/src/postgres/enlace.rs`, `infrastructure/src/postgres/publico.rs`

**Interfaces (Produces):**

```rust
// application/src/cuentas.rs
pub struct CuentaCliente { pub id: Uuid, pub nombre: String, pub celular: Option<String> }
pub struct DatosCuenta { pub nombre: String, pub celular: String, pub acepta: bool }

#[async_trait]
pub trait RepositorioCuentas: Send + Sync {
    async fn cuenta(&self, uid: &str) -> Result<Option<CuentaCliente>, ErrorRepositorio>;
    async fn guardar(&self, uid: &str, nombre: &str, celular: Option<&str>, version: &str)
        -> Result<CuentaCliente, ErrorRepositorio>;
    async fn borrar(&self, uid: &str) -> Result<(), ErrorRepositorio>;
    /// `false`: la cita ya es de otra cuenta.
    async fn vincular(&self, uid: &str, cuenta: Uuid, barberia: Uuid, cita: Uuid)
        -> Result<bool, ErrorRepositorio>;
    /// (barbería, cita) de la cuenta.
    async fn vinculos(&self, uid: &str) -> Result<Vec<(Uuid, Uuid)>, ErrorRepositorio>;
    async fn quitar(&self, uid: &str, cita: Uuid) -> Result<(), ErrorRepositorio>;
}

pub struct CitaGuardada { pub cita: Uuid, pub codigo: String, pub vista: VistaEnlace }
pub struct MisCitas { pub proximas: Vec<CitaGuardada>, pub historial: Vec<CitaGuardada>, pub hay_mas: bool }

impl Cuentas {
    pub fn new(verificador: Arc<dyn VerificadorIdentidad>,
               repositorio: Arc<dyn RepositorioCuentas>, enlaces: Arc<Enlaces>) -> Self;
    pub async fn ver(&self, token: &str) -> Result<CuentaCliente, ErrorAcceso>;          // NoEncontrada si no hay
    pub async fn guardar(&self, token: &str, datos: DatosCuenta) -> Result<CuentaCliente, ErrorAcceso>;
    pub async fn eliminar(&self, token: &str) -> Result<(), ErrorAcceso>;
    pub async fn guardar_cita(&self, token: &str, codigo: &str) -> Result<(), ErrorAcceso>;
    pub async fn citas(&self, token: &str, pagina: u32) -> Result<MisCitas, ErrorAcceso>;
    pub async fn quitar_cita(&self, token: &str, cita: Uuid) -> Result<(), ErrorAcceso>;
}

// application/src/enlace.rs
impl Enlaces {
    pub fn leer(&self, codigo: &str) -> Result<(Uuid, Uuid), ErrorAcceso>;               // pasa a `pub`
    pub async fn vistas(&self, barberia: Uuid, citas: &[Uuid])
        -> Result<Vec<(Uuid, VistaEnlace)>, ErrorAcceso>;
}
// en RepositorioEnlace; `cita` pasa a llamar a `citas(barberia, &[cita])`
async fn citas(&self, barberia: Uuid, citas: &[Uuid])
    -> Result<Vec<(Uuid, CitaEnlace)>, ErrorRepositorio>;
```

- [ ] **Pruebas** en `application/tests/cuentas.rs`, con dobles en memoria de los dos repositorios, el verificador y el reloj (como en `application/tests/enlace.rs`):
  - `guardar` sin `acepta` en una cuenta nueva da `DatoNoValido("acepta")`; nombre vacío, `DatoNoValido("nombre")`; celular `"abc"`, `DatoNoValido("celular")`; celular vacío queda `None`.
  - Un token con `correo_verificado: false` sirve.
  - `guardar_cita` sin cuenta da `NoEncontrada`; con código alterado, `CitaNoEncontrada`; dos veces por la misma cuenta, `Ok`; por otra cuenta, `CitaDeOtraCuenta`.
  - `citas`: en `proximas` van las reservadas o confirmadas que no han pasado, de la más cercana a la más lejana; en `historial`, las demás, de la más reciente a la más antigua, 20 por página y `hay_mas`.
  - `eliminar` borra; después `ver` da `NoEncontrada`.
- [ ] `cargo test -p application --test cuentas`: falla.
- [ ] En `identidad.rs`, dentro de `ErrorAcceso`:

```rust
    #[error("esa cita ya está en otra cuenta")]
    CitaDeOtraCuenta,
```

- [ ] **Implementar** `cuentas.rs`:

```rust
const POR_PAGINA: usize = 20;

impl Cuentas {
    async fn uid(&self, token: &str) -> Result<String, ErrorAcceso> {
        let identidad = self.verificador.verificar(token).await.map_err(|_| ErrorAcceso::SinSesion)?;
        Ok(identidad.uid)
    }

    async fn propia(&self, uid: &str) -> Result<CuentaCliente, ErrorAcceso> {
        self.repositorio.cuenta(uid).await?.ok_or(ErrorAcceso::NoEncontrada)
    }

    pub async fn guardar(&self, token: &str, d: DatosCuenta) -> Result<CuentaCliente, ErrorAcceso> {
        let uid = self.uid(token).await?;
        // Aceptar la política se exige al crearla; después solo se cambian los datos.
        if !d.acepta && self.repositorio.cuenta(&uid).await?.is_none() {
            return Err(ErrorAcceso::DatoNoValido("acepta"));
        }
        let nombre = nombre_valido(&d.nombre).ok_or(ErrorAcceso::DatoNoValido("nombre"))?;
        let celular = match d.celular.trim() {
            "" => None,
            texto => Some(leer_celular(texto).ok_or(ErrorAcceso::DatoNoValido("celular"))?),
        };
        Ok(self.repositorio
            .guardar(&uid, nombre, celular.as_deref(), AUTORIZACION_VERSION)
            .await?)
    }

    pub async fn guardar_cita(&self, token: &str, codigo: &str) -> Result<(), ErrorAcceso> {
        let uid = self.uid(token).await?;
        let cuenta = self.propia(&uid).await?;
        let (barberia, cita) = self.enlaces.leer(codigo)?;
        // Una cita borrada o anonimizada no se guarda.
        self.enlaces.ver(codigo).await?;
        if self.repositorio.vincular(&uid, cuenta.id, barberia, cita).await? {
            Ok(())
        } else {
            Err(ErrorAcceso::CitaDeOtraCuenta)
        }
    }

    pub async fn citas(&self, token: &str, pagina: u32) -> Result<MisCitas, ErrorAcceso> {
        let uid = self.uid(token).await?;
        self.propia(&uid).await?;
        let mut por_barberia: BTreeMap<Uuid, Vec<Uuid>> = BTreeMap::new();
        for (barberia, cita) in self.repositorio.vinculos(&uid).await? {
            por_barberia.entry(barberia).or_default().push(cita);
        }
        let (mut proximas, mut historial) = (Vec::new(), Vec::new());
        for (barberia, ids) in por_barberia {
            for (cita, vista) in self.enlaces.vistas(barberia, &ids).await? {
                let en_pie = matches!(vista.cita.estado, EstadoCita::Reservada | EstadoCita::Confirmada);
                let guardada = CitaGuardada { cita, codigo: self.enlaces.codigo(barberia, cita), vista };
                if en_pie && !guardada.vista.pasada { proximas.push(guardada) } else { historial.push(guardada) }
            }
        }
        proximas.sort_by(|a, b| a.vista.cita.inicio_utc.cmp(&b.vista.cita.inicio_utc));
        historial.sort_by(|a, b| b.vista.cita.inicio_utc.cmp(&a.vista.cita.inicio_utc));
        let desde = (pagina as usize).saturating_mul(POR_PAGINA);
        let hay_mas = historial.len() > desde.saturating_add(POR_PAGINA);
        let historial = historial.into_iter().skip(desde).take(POR_PAGINA).collect();
        Ok(MisCitas { proximas, historial, hay_mas })
    }
}
```

`ver`, `eliminar` y `quitar_cita` son `uid` y la llamada al repositorio (`ver` usa `propia`). En `enlace.rs`, `vistas` arma cada `VistaEnlace` con el mismo cálculo de `vista`: separarlo en `fn armar(&self, cita: CitaEnlace) -> VistaEnlace` y usarlo desde las dos.

- [ ] `cargo test -p application`: pasa.
- [ ] **Pruebas** en `infrastructure/tests/cuentas.rs` con el rol `parce_publico`: crear y leer la cuenta, volver a guardar cambia el nombre sin duplicarla, `vincular` propio dos veces da `true` y de otra cuenta `false`, `vinculos` solo lo propio, `citas` del enlace devuelve varias de una barbería y ninguna de otra.
- [ ] **Implementar** `postgres/cuentas.rs` sobre `RepositorioPublico`. En `publico.rs`, junto a `abrir`, un `abrir_cuenta(uid)` que abre la transacción y hace `fijar(&mut tx, "app.firebase_uid", uid)`. Sentencias:

```sql
-- guardar
INSERT INTO cuenta_cliente (firebase_uid, nombre, celular, politica_version)
VALUES ($1, $2, $3, $4)
ON CONFLICT (firebase_uid) DO UPDATE SET nombre = EXCLUDED.nombre, celular = EXCLUDED.celular,
  politica_version = EXCLUDED.politica_version, aceptada_en = now()
RETURNING id, nombre, celular;
-- vincular: en la misma transacción se fijan app.barberia_id y app.cita
INSERT INTO cuenta_cita (cita_id, barberia_id, cuenta_id) VALUES ($1, $2, $3)
ON CONFLICT (cita_id) DO NOTHING;
-- si no insertó: ¿ya era mía? (la política solo deja ver lo propio)
SELECT EXISTS (SELECT 1 FROM cuenta_cita WHERE cita_id = $1) AS "mia!";
```

En `postgres/enlace.rs`, la consulta de `cita` pasa a `citas`: añade `c.id AS "cita_id!"`, cambia `c.id = $2` por `c.id = ANY($2)` y usa `fetch_all`.

- [ ] `cargo test -p infrastructure`: pasa. Commit `feat: casos de uso y repositorio de la cuenta del cliente`.

### Task 3: API

**Files:**
- Create: `backend/crates/api/src/cuentas.rs`, `backend/crates/api/tests/cuentas.rs`
- Modify: `api/src/lib.rs` (`pub use cuentas::cuentas;`), `api/src/main.rs`, `api/src/errores.rs`, `api/src/openapi.rs`, `backend/openapi.json`, `web/src/api/esquema.d.ts`, `web/src/api/tipos.ts`

**Interfaces (Produces):**

| Método y ruta | Cuerpo o cabecera | Respuesta |
|---|---|---|
| `GET /v1/mi/cuenta` | | `CuentaRespuesta { nombre, celular }` o 404 `no_encontrada` |
| `PUT /v1/mi/cuenta` | `{ nombre, celular, acepta }` | `CuentaRespuesta` |
| `DELETE /v1/mi/cuenta` | | 204 |
| `POST /v1/mi/citas` | `X-Codigo-Cita` | 204 |
| `GET /v1/mi/citas?pagina=` | | `MisCitasRespuesta { proximas, historial, hay_mas }` |
| `DELETE /v1/mi/citas/{cita}` | | 204 |

Cada cita es `MiCita { cita: Uuid, codigo: String, #[serde(flatten)] datos: EnlaceRespuesta }`. `pub fn cuentas(casos: Arc<Cuentas>, cabecera_ip: Option<String>) -> Router`.

- [ ] **Pruebas** en `api/tests/cuentas.rs`, con la preparación de `api/tests/publico.rs` (base real y roles) y un verificador falso donde el token es el uid:
  - Sin `Authorization`, las seis rutas dan 401.
  - Crear la cuenta, reservar, `POST /v1/mi/citas` con el código, y `GET` devuelve la cita en `proximas` con ese `codigo`.
  - Otra cuenta recibe 409 `cita_de_otra_cuenta` al guardarla y no la ve.
  - `DELETE /v1/mi/citas/{cita}` la quita y `GET /v1/publico/cita` sigue respondiendo 200 y sin cancelar.
  - Tras `DELETE /v1/mi/cuenta`, `GET` da 404 y la cita sigue en la base.
  - Un token de cliente recibe 404 en `GET /v1/barberias/{id}`.
  - La petición 11 de guardar citas desde la misma IP en 10 minutos da 429.
- [ ] `cargo test -p api --test cuentas`: falla.
- [ ] **Implementar.** Las rutas siguen el patrón de `publico.rs`: `Token(token)` de `identidad.rs`, `codigo(&cabeceras)` de `enlace.rs`, `ip_de` y un `Limitador` propio (60 consultas por minuto, 10 cambios por 10 minutos). En `errores.rs`: `CitaDeOtraCuenta => (StatusCode::CONFLICT, "cita_de_otra_cuenta")`. En `main.rs`, `Enlaces` pasa a `Arc` para compartirlo:

```rust
let enlaces = Arc::new(Enlaces::new(publico.clone(), firma, Arc::new(RelojSistema))
    .con_senal(senal)
    .con_avisos(avisos.clone()));
let cuentas = Cuentas::new(verificador_clientes, publico, enlaces.clone());
```

  donde `verificador_clientes` es el mismo `Arc<VerificadorFirebase>` que usa `Identidades` (crearlo una vez y clonarlo).

- [ ] `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato`, `npm run api:tipos` en `web/`, y añadir en `tipos.ts` `CuentaCliente`, `MiCita` y `MisCitas` como los demás.
- [ ] `cargo test` completo y `cargo clippy --all-targets -- -D warnings`: pasan. Commit `feat: rutas de la cuenta del cliente`.

### Task 4: Entrar y perfil en la web

**Files:**
- Create: `web/src/features/acceso/Formulario.tsx`, `web/src/features/mi/MiPerfil.tsx`, `web/src/features/mi/CrearPerfil.tsx`, `web/src/features/mi/Citas.tsx`, `web/src/features/mi/MiPerfil.test.tsx`
- Modify: `web/src/features/acceso/Entrar.tsx`, `web/src/App.tsx`

**Interfaces:**
- Consumes: rutas de la Task 3, `useSesion`, `useRecurso`, `pedir`.
- Produces: `Formulario({ intro }: { intro: string })` (Google, correo, crear con confirmación y recuperar, sacado tal cual de `Entrar`); ruta `/mi` dentro de `ConMarca`.

- [ ] **Pruebas** (con `montar`, `authFalsa` y `apiFalsa`):

```tsx
it('sin sesión ofrece entrar, sin pedir nada', () => {
  const fetch = apiFalsa({});
  montar('/mi', authFalsa(null));
  expect(screen.getByRole('button', { name: /Continuar con Google/ })).toBeVisible();
  expect(fetch).not.toHaveBeenCalled();
});

it('la primera vez pide el nombre y aceptar la política', async () => {
  apiFalsa({ '/v1/mi/cuenta': [404, { codigo: 'no_encontrada' }] });
  montar('/mi', authFalsa({ correo: 'leo@b.co', verificado: false }));
  expect(await screen.findByLabelText('Nombre')).toBeVisible();
  expect(screen.getByRole('checkbox', { name: /Acepto/ })).toBeRequired();
});
```

  Más: con cuenta muestra «Próximas» e «Historial» y cada cita enlaza a `/c#codigo`; sin citas lo dice; «Quitar del perfil» pide confirmar y llama `DELETE /v1/mi/citas/{cita}`; «Ver más» pide `?pagina=1`; sin red muestra `AvisoError` con reintentar; «Eliminar mi cuenta» pide confirmar, llama `DELETE /v1/mi/cuenta` y, si `/v1/yo` responde sin barberías ni superadmin (o `correo_sin_verificar`), llama `auth.borrarUsuario()`; con barberías solo `auth.salir()`.
- [ ] `npm test -- MiPerfil`: falla.
- [ ] **Implementar.** `Auth` suma `borrarUsuario(): Promise<void>` (en `firebase.ts`, `deleteUser(conUsuario())`; si falla con `auth/requires-recent-login`, `signOut`), y `authFalsa` lo suma como `vi.fn`. `Entrar` queda con sus redirecciones y su muro de verificación y usa `Formulario`. `MiPerfil`: `undefined` → `Cargando`; sin usuario → `Formulario intro="Entra para ver tus citas."`; con 404 → `CrearPerfil`; si no, `Citas` y la sección «Mi cuenta» (nombre, celular, «Guardar», «Salir», «Eliminar mi cuenta»). Cada cita muestra fecha, hora, barbería, barbero, servicio, valor (`pesos`), estado y sus `Estrellas` si ya calificó; si `calificable === 'disponible'`, el enlace dice «Calificar».
- [ ] `npm test`, `npm run lint`, `npm run build`: pasan. Commit `feat: entrar y perfil del cliente`.

### Task 5: Guardar citas, llenar la reserva y los accesos

**Files:**
- Create: `web/src/features/mi/Guardar.tsx`, `web/src/features/mi/BotonGuardar.tsx`, `web/src/features/mi/Guardar.test.tsx`
- Modify: `App.tsx`, `features/reserva/Tiquete.tsx`, `features/cita/Cita.tsx`, `features/reserva/Datos.tsx` o `Reservar.tsx` (donde vive el estado de nombre y celular), `features/presentacion/Presentacion.tsx`, `features/panel/Inicio.tsx`

**Interfaces (Produces):** ruta `/mi/guardar#<codigo>`; `BotonGuardar({ codigo, alReservar }: { codigo: string; alReservar?: boolean })`.

- [ ] **Pruebas:**
  - `/mi/guardar#abc` con sesión y cuenta llama `POST /v1/mi/citas` con `X-Codigo-Cita: abc` y lleva a `/mi`.
  - Sin sesión muestra el formulario; sin cuenta, `CrearPerfil`, y al crearla guarda.
  - `cita_de_otra_cuenta` muestra «Esa cita ya está guardada en otra cuenta.».
  - `BotonGuardar` con `alReservar` y sesión guarda solo y muestra «Guardada en tu perfil»; si falla, queda el enlace «Guardar en mi perfil». Sin sesión es ese enlace y no pide nada.
  - La reserva con sesión y cuenta llega con nombre, apellido (el nombre se parte en el primer espacio) y celular llenos, y lo que el cliente ya escribió no se pisa.
- [ ] `npm test -- Guardar`: falla.
- [ ] **Implementar.** `BotonGuardar` va en `Tiquete` (con `alReservar`) y en `Cita` (sin él, antes de «Cómo llegar»). En `Presentacion`, enlace «Mi cuenta» a `/mi`. En el aviso «Sin permiso» de `Inicio`, enlace «Ir a mi perfil de cliente» a `/mi`.
- [ ] `npm test`, `npm run lint`, `npm run build`: pasan. Commit `feat: guardar las citas en el perfil`.

### Task 6: Política, términos y revisión final

**Files:**
- Modify: `backend/crates/application/src/reservas.rs` (`AUTORIZACION_VERSION = "2026-12-31"`), `web/src/features/reserva/Privacidad.tsx`, `web/src/features/legal/Terminos.tsx`, `Terminos.test.tsx`, `docs/superpowers/pendientes.md`

- [ ] En la prueba de términos, esperar `Versión 2026-12-31`: falla.
- [ ] Subir las tres versiones a `2026-12-31` («desde el 31 de diciembre de 2026»).
- [ ] En «Quién responde por tus datos» añadir: «**Si creas una cuenta de cliente,** parce-flow responde por los datos de la cuenta; cada barbería sigue respondiendo por tus citas.»
- [ ] En «Qué datos se guardan» añadir: «**De tu cuenta de cliente:** nombre, correo, celular si lo pones y las citas que guardes, para mostrarte tu historial. Puedes eliminarla desde tu perfil; las citas quedan en cada barbería.»
- [ ] En `/terminos`, una sección «Cuenta de cliente»: es opcional, gratuita, personal, y se puede eliminar en cualquier momento.
- [ ] En `pendientes.md`: revisión de estos textos por un abogado y prueba a mano de la cuenta.
- [ ] `cargo test`, `npm test`, `npm run lint`, `npm run build`: pasan.
- [ ] A mano, a 360 px, con la API en 8081: crear cuenta con correo y con Google, reservar con y sin sesión, guardar desde el enlace, cancelar desde el perfil y eliminar la cuenta.
- [ ] Commit `docs: política y términos con la cuenta del cliente`. Sin push.
