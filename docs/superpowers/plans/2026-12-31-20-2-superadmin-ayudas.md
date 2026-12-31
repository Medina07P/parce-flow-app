# Superadministrador y ayudas de la prueba (tanda 2): Plan de implementación

> **Para quien ejecute:** sub-skill requerida: superpowers:executing-plans (en la sesión) o
> superpowers:subagent-driven-development. Los pasos usan casillas `- [ ]`.

**Objetivo:** el superadministrador sabe quién está probando y recibe aviso; el dueño recibe ayudas
para dejar la barbería lista y decidirse antes de que la prueba termine.

**Arquitectura:** los avisos de negocio van en un caso de uso nuevo, `AvisosDeNegocio`, con
funciones `SECURITY DEFINER` para leer los dispositivos. El aviso del penúltimo día es una tarea de
Cloud Tasks que llega a la misma ruta interna de los recordatorios. El embudo se calcula en el
dominio con lo que la base ya sabe. El resto es web.

**Tecnologías:** Rust (axum, sqlx, utoipa), PostgreSQL con RLS, React, Vitest.

**Spec:** `docs/superpowers/specs/2026-12-31-20-registro-prueba-design.md`, §6 y §11.

## Reglas para todas las tareas

- El aviso al superadministrador lleva **solo el nombre de la barbería**.
- Si un aviso falla, el registro y la solicitud **no fallan**.
- Sugeridos: Corte (30 min), Barba (20 min), Corte y barba (45 min).
- Horario sugerido: lunes a sábado, 09:00 a 19:00, descanso 13:00 a 14:00.
- Interfaz en español, de tú; iconos `lucide-react`, sin emojis; controles de 44 px.
- Usar las skills `frontend-design` e `impeccable` en las tareas 4 a 7.
- Commits locales; **sin push ni PR**. Cada commit termina con
  `Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>`.
- No incluir `.gitignore` ni `backend/.sqlx/`. Sin Prettier.
- Compilar Rust con `CARGO_TARGET_DIR=target/otra`. Base local en el puerto 5433. Después de la
  migración, `sqlx migrate run`.
- Cambios de API: `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato` y
  `npm --prefix web run api:tipos`.

## Decisiones que este plan toma (revisar antes de aprobar)

1. La hora del aviso de fin de prueba es las 10:00 de Colombia del penúltimo día.
2. Se programa al crear la barbería (registro o administración). Si el superadministrador cambia la
   fecha después, ese aviso se descarta y no se reprograma.
3. «Pagó» solo se muestra en barberías que se registraron solas (tienen celular) y tienen un pago.
4. El botón actual «Lunes a sábado, 9 a. m. a 7 p. m.» pasa a incluir el descanso de 1 a 2.
5. Se suman dos arreglos vistos en la prueba del 2026-12-31: los cuatro puntos del enlace en
   `/crear` y las iniciales «BD» de «Barbero de Prueba».

---

### Task 1: Base de datos

**Files:**
- Create: `backend/migrations/0021_avisos_negocio.sql`
- Test: `backend/crates/infrastructure/tests/esquema_avisos_negocio.rs`

**Produces:** tabla `aviso_admin(usuario_id, token)`; funciones
`avisos_de_admin(uuid) → (token, nombre)`, `olvidar_aviso_de_admin(text)`,
`avisos_fin_de_prueba(date) → (token, slug, nombre)`,
`embudo() → (barberia_id, lista, con_reserva, con_pago, pidio, celular)`.

- [ ] **Step 1: prueba que falla.**

```rust
//! Avisos de negocio y embudo (spec 20 §6 y §11): cada quien, solo lo que le toca.

use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};

async fn api(opciones: PgConnectOptions) -> PgPool {
    PgPool::connect_with(opciones.username("parce_app").password("parce_app_local"))
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn solo_el_superadmin_llega_a_sus_avisos(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let barberia: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO barberia (slug, nombre, zona_horaria, moneda, paga_hasta)
         VALUES ('el-corte', 'El Corte', 'America/Bogota', 'COP', current_date) RETURNING id",
    )
    .fetch_one(&admin)
    .await
    .unwrap();
    for (correo, jefe) in [("jefe@b.co", true), ("ana@b.co", false)] {
        sqlx::query(
            "WITH u AS (INSERT INTO usuario (correo, es_superadmin) VALUES ($1, $2) RETURNING id)
             INSERT INTO aviso_admin (usuario_id, token) SELECT id, $1 FROM u",
        )
        .bind(correo)
        .bind(jefe)
        .execute(&admin)
        .await
        .unwrap();
    }
    let api = api(opciones).await;
    let destinos: Vec<(String, String)> =
        sqlx::query_as("SELECT token, nombre FROM avisos_de_admin($1)")
            .bind(barberia)
            .fetch_all(&api)
            .await
            .unwrap();
    assert_eq!(destinos, [("jefe@b.co".into(), "El Corte".into())]);

    // Sin contexto no se lee ni la tabla ni el embudo.
    let tabla: i64 = sqlx::query_scalar("SELECT count(*) FROM aviso_admin")
        .fetch_one(&api)
        .await
        .unwrap();
    let embudo: i64 = sqlx::query_scalar("SELECT count(*) FROM embudo()")
        .fetch_one(&api)
        .await
        .unwrap();
    assert_eq!((tabla, embudo), (0, 0));

    let mut tx = api.begin().await.unwrap();
    sqlx::query("SELECT set_config('app.superadmin', 'si', true)")
        .execute(&mut *tx)
        .await
        .unwrap();
    let fila: (bool, bool, bool, bool) =
        sqlx::query_as("SELECT lista, con_reserva, con_pago, pidio FROM embudo()")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
    assert_eq!(fila, (false, false, false, false));
}
```

- [ ] **Step 2:** `CARGO_TARGET_DIR=target/otra cargo test -p infrastructure --test
  esquema_avisos_negocio`. Debe fallar: `relation "aviso_admin" does not exist`.

- [ ] **Step 3: migración.**

```sql
-- Avisos de negocio y embudo (spec 20 §6 y §11).
CREATE TABLE aviso_admin (
  usuario_id uuid NOT NULL REFERENCES usuario (id),
  token      text NOT NULL CHECK (char_length(token) <= 4096),
  creada_en  timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (usuario_id, token)
);
ALTER TABLE aviso_admin ENABLE ROW LEVEL SECURITY;
CREATE POLICY propio ON aviso_admin TO parce_app
  USING (ctx_superadmin() AND usuario_id = ctx_usuario())
  WITH CHECK (ctx_superadmin() AND usuario_id = ctx_usuario());
GRANT SELECT, INSERT, DELETE ON aviso_admin TO parce_app;

-- Lo pide el servidor al crearse una barbería o pedir premium: quien actúa no es superadmin.
CREATE FUNCTION avisos_de_admin(p_barberia uuid) RETURNS TABLE (token text, nombre text)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT a.token, b.nombre
  FROM aviso_admin a
  JOIN usuario u ON u.id = a.usuario_id AND u.es_superadmin
  JOIN barberia b ON b.id = p_barberia
  ORDER BY a.creada_en, a.token;
$$;

CREATE FUNCTION olvidar_aviso_de_admin(p_token text) RETURNS void
LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  DELETE FROM aviso_admin WHERE token = p_token;
$$;

-- La tarea del penúltimo día: si ya pagó, cambió la fecha o está suspendida, no devuelve nada.
CREATE FUNCTION avisos_fin_de_prueba(p_hasta date)
RETURNS TABLE (token text, slug text, nombre text)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT s.token, b.slug, b.nombre
  FROM barberia b
  JOIN membresia m ON m.barberia_id = b.id AND m.rol = 'dueno'
  JOIN suscripcion_aviso s ON s.barberia_id = b.id AND s.usuario_id = m.usuario_id
  WHERE b.id = ctx_barberia() AND b.en_prueba AND b.paga_hasta = p_hasta
    AND b.suspendida_en IS NULL
  ORDER BY s.creada_en, s.token;
$$;

CREATE FUNCTION embudo()
RETURNS TABLE (barberia_id uuid, lista boolean, con_reserva boolean, con_pago boolean,
               pidio boolean, celular text)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT b.id,
    EXISTS (SELECT 1 FROM servicio s WHERE s.barberia_id = b.id AND s.activo)
      AND EXISTS (SELECT 1 FROM barbero p JOIN jornada j ON j.barbero_id = p.id
                  WHERE p.barberia_id = b.id AND p.activo),
    EXISTS (SELECT 1 FROM cita c WHERE c.barberia_id = b.id),
    EXISTS (SELECT 1 FROM pago g WHERE g.barberia_id = b.id),
    b.pidio_premium_en IS NOT NULL,
    b.celular_contacto
  FROM barberia b
  WHERE ctx_superadmin();
$$;

REVOKE ALL ON FUNCTION avisos_de_admin(uuid), olvidar_aviso_de_admin(text),
  avisos_fin_de_prueba(date), embudo() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION avisos_de_admin(uuid), olvidar_aviso_de_admin(text), embudo()
  TO parce_app;
GRANT EXECUTE ON FUNCTION avisos_fin_de_prueba(date) TO parce_publico;
```

- [ ] **Step 4:** `sqlx migrate run` y la prueba del paso 2: PASS.
- [ ] **Step 5:** `git add backend/migrations backend/crates/infrastructure/tests/esquema_avisos_negocio.rs`
  y commit `feat: base de los avisos de negocio y el embudo`.

---

### Task 2: Avisos al superadministrador y de fin de prueba (backend)

**Files:**
- Create: `backend/crates/application/src/negocio.rs`
- Create: `backend/crates/infrastructure/src/postgres/negocio.rs`
- Modify: `backend/crates/application/src/{lib.rs,registro.rs,admin.rs,avisos.rs,puertos_registro.rs}`
- Modify: `backend/crates/infrastructure/src/{postgres.rs,postgres/registro.rs,tareas.rs}`
- Modify: `backend/crates/api/src/{avisos.rs,lib.rs,main.rs,openapi.rs}`, `web/public/avisos-sw.js`
- Test: `backend/crates/application/tests/negocio.rs`, `backend/crates/api/tests/avisos.rs`

**Consumes:** las funciones de la tarea 1.

**Produces:**

```rust
pub struct DestinoAdmin { pub token: String, pub nombre: String }
pub struct DestinoPrueba { pub token: String, pub slug: String, pub nombre: String }

#[async_trait]
pub trait RepositorioNegocio: Send + Sync {
    async fn guardar_admin(&self, usuario: Uuid, token: &str) -> Result<(), ErrorRepositorio>;
    async fn quitar_admin(&self, usuario: Uuid, token: &str) -> Result<(), ErrorRepositorio>;
    async fn de_admin(&self, barberia: Uuid) -> Result<Vec<DestinoAdmin>, ErrorRepositorio>;
    async fn olvidar_admin(&self, token: &str) -> Result<(), ErrorRepositorio>;
}
/// Lo cumple el repositorio público: la tarea no tiene sesión.
#[async_trait]
pub trait RepositorioPrueba: Send + Sync {
    async fn del_dueno(&self, barberia: Uuid, hasta: Fecha)
        -> Result<Vec<DestinoPrueba>, ErrorRepositorio>;
    async fn olvidar(&self, barberia: Uuid, token: &str) -> Result<(), ErrorRepositorio>;
}
#[async_trait]
pub trait ProgramadorDeFinDePrueba: Send + Sync {
    async fn programar_fin(&self, barberia: Uuid, hasta: Fecha, cuando: i64)
        -> Result<(), ErrorAviso>;
}
/// Lo que el registro y la administración cuentan. Nunca falla.
#[async_trait]
pub trait Novedades: Send + Sync {
    async fn registrada(&self, _barberia: Uuid, _hasta: Fecha) {}
    async fn creada(&self, _barberia: Uuid, _hasta: Fecha) {}
    async fn pidio_premium(&self, _barberia: Uuid) {}
}
pub struct SinNovedades;
impl Novedades for SinNovedades {}

pub struct AvisosDeNegocio { /* identidades, negocio, prueba, enviador, programador, reloj */ }
impl AvisosDeNegocio {
    pub async fn activar(&self, sesion: &str, dispositivo: &str) -> Result<(), ErrorAcceso>;
    pub async fn quitar(&self, sesion: &str, dispositivo: &str) -> Result<(), ErrorAcceso>;
    pub async fn fin_de_prueba(&self, barberia: Uuid, hasta: Fecha) -> Result<(), ErrorAviso>;
}
```

`Registro::con_novedades(Arc<dyn Novedades>)`, `Administracion::con_novedades(...)` y
`Avisos::con_prueba(Arc<AvisosDeNegocio>)` son constructores encadenados, así las pruebas actuales
no cambian. `ResultadoRegistro::Creada` pasa a ser `Creada(Uuid)`.

- [ ] **Step 1: pruebas que fallan** en `application/tests/negocio.rs`, con repositorio, envío y
  programador falsos (mismo patrón que `tests/avisos.rs`: un `struct Mundo` con `Mutex<Vec<_>>`).
  Reloj fijo en 2027-01-01, `segundos()` = `dias * 86400`. Casos:

```rust
#[tokio::test]
async fn una_barberia_nueva_avisa_con_su_nombre_y_programa_el_penultimo_dia() {
    let (mundo, casos) = montar();
    let hasta = Fecha::desde_iso("2027-01-07").unwrap();
    casos.registrada(BARBERIA, hasta).await;
    let enviados = mundo.enviados.lock().unwrap();
    assert_eq!(enviados[0].1.titulo, "Barbería nueva");
    assert_eq!(enviados[0].1.cuerpo, "El Corte");
    assert_eq!(enviados[0].1.ruta.as_deref(), Some("/admin"));
    // El 6 de enero a las 15:00 UTC (10:00 en Colombia).
    let cuando = i64::from(hasta.dias() - 1) * 86_400 + 15 * 3600;
    assert_eq!(*mundo.programadas.lock().unwrap(), [(BARBERIA, hasta, cuando)]);
}

#[tokio::test]
async fn un_envio_que_falla_no_impide_programar() {
    let (mundo, casos) = montar();
    mundo.falla_envio.store(true, Ordering::SeqCst);
    casos.registrada(BARBERIA, Fecha::desde_iso("2027-01-07").unwrap()).await;
    assert_eq!(mundo.programadas.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn el_fin_de_prueba_llega_al_dueno_y_olvida_el_celular_que_ya_no_existe() {
    let (mundo, casos) = montar();
    mundo.desaparecidos.lock().unwrap().push("viejo".into());
    casos
        .fin_de_prueba(BARBERIA, Fecha::desde_iso("2027-01-07").unwrap())
        .await
        .unwrap();
    let enviados = mundo.enviados.lock().unwrap();
    assert_eq!(enviados[0].1.titulo, "Mañana termina tu prueba");
    assert_eq!(enviados[0].1.ruta.as_deref(), Some("/b/el-corte/mas"));
    assert_eq!(*mundo.olvidados.lock().unwrap(), ["viejo"]);
}
```

  El repositorio falso devuelve: admin `[("jefe", "El Corte")]`; dueño `[("nuevo", "el-corte"),
  ("viejo", "el-corte")]`.

- [ ] **Step 2:** `cargo test -p application --test negocio`: falla al compilar.

- [ ] **Step 3: caso de uso** (`negocio.rs`, además de los tipos de arriba):

```rust
/// Las 10:00 en Colombia del penúltimo día.
fn hora_del_aviso(hasta: Fecha) -> i64 {
    i64::from(hasta.dias() - 1) * 86_400 + 15 * 3600
}

impl AvisosDeNegocio {
    pub async fn activar(&self, sesion: &str, dispositivo: &str) -> Result<(), ErrorAcceso> {
        let yo = self.identidades.superadmin(sesion).await?;
        if !token_valido(dispositivo) {
            return Err(ErrorAcceso::DatoNoValido("token"));
        }
        self.negocio.guardar_admin(yo.id, dispositivo).await?;
        Ok(())
    }

    pub async fn quitar(&self, sesion: &str, dispositivo: &str) -> Result<(), ErrorAcceso> {
        let yo = self.identidades.superadmin(sesion).await?;
        self.negocio.quitar_admin(yo.id, dispositivo).await?;
        Ok(())
    }

    async fn al_admin(&self, barberia: Uuid, titulo: &str) {
        let destinos = match self.negocio.de_admin(barberia).await {
            Ok(destinos) => destinos,
            Err(e) => return eprintln!("No se pudo avisar al superadministrador: {e}"),
        };
        for d in destinos {
            let aviso = Aviso {
                titulo: titulo.into(),
                cuerpo: d.nombre,
                cita: barberia,
                ruta: Some("/admin".into()),
            };
            match self.enviador.enviar(&d.token, &aviso).await {
                Ok(Entrega::Entregada) => {}
                Ok(Entrega::Desaparecida) => {
                    if let Err(e) = self.negocio.olvidar_admin(&d.token).await {
                        eprintln!("No se pudo olvidar un dispositivo: {e}");
                    }
                }
                Err(e) => eprintln!("No se pudo avisar al superadministrador: {e}"),
            }
        }
    }

    async fn programar(&self, barberia: Uuid, hasta: Fecha) {
        let cuando = hora_del_aviso(hasta);
        if cuando <= self.reloj.segundos() {
            return;
        }
        if let Err(e) = self.programador.programar_fin(barberia, hasta, cuando).await {
            eprintln!("No se pudo programar el aviso de fin de prueba: {e}");
        }
    }

    /// Con error, Cloud Tasks reintenta.
    pub async fn fin_de_prueba(&self, barberia: Uuid, hasta: Fecha) -> Result<(), ErrorAviso> {
        let destinos = self
            .prueba
            .del_dueno(barberia, hasta)
            .await
            .map_err(|e| ErrorAviso(e.to_string()))?;
        let mut fallo = Ok(());
        for d in destinos {
            let aviso = Aviso {
                titulo: "Mañana termina tu prueba".into(),
                cuerpo: format!("{}: pide premium para seguir recibiendo reservas.", d.nombre),
                cita: barberia,
                ruta: Some(format!("/b/{}/mas", d.slug)),
            };
            match self.enviador.enviar(&d.token, &aviso).await {
                Ok(Entrega::Entregada) => {}
                Ok(Entrega::Desaparecida) => self
                    .prueba
                    .olvidar(barberia, &d.token)
                    .await
                    .map_err(|e| ErrorAviso(e.to_string()))?,
                Err(e) => fallo = Err(e),
            }
        }
        fallo
    }
}

#[async_trait]
impl Novedades for AvisosDeNegocio {
    async fn registrada(&self, barberia: Uuid, hasta: Fecha) {
        self.al_admin(barberia, "Barbería nueva").await;
        self.programar(barberia, hasta).await;
    }
    async fn creada(&self, barberia: Uuid, hasta: Fecha) {
        self.programar(barberia, hasta).await;
    }
    async fn pidio_premium(&self, barberia: Uuid) {
        self.al_admin(barberia, "Pidió premium").await;
    }
}
```

  En `Registro::crear`, la rama `Creada(id)` llama `self.novedades.registrada(id, nuevo.paga_hasta)`.
  En `pedir_premium`, solo si el repositorio devuelve `true` (así no se repite el mismo día).
  En `Administracion::crear`, rama `Alta::Creada(id)`: `self.novedades.creada(id, paga_hasta)`.

- [ ] **Step 4: adaptadores.**
  - `postgres/registro.rs`: la consulta pide `resultado AS "resultado!", barberia` y devuelve
    `Creada(fila.barberia.ok_or_else(...)?)`.
  - `postgres/negocio.rs`: `guardar_admin` y `quitar_admin` abren transacción con
    `app.superadmin = si` y `app.usuario_id`; insertan con `ON CONFLICT DO NOTHING` y dejan los 5
    más nuevos, como `avisos_equipo.rs`. `de_admin` y `olvidar_admin` llaman las funciones.
    `impl RepositorioPrueba for RepositorioPublico`: fija `app.barberia_id` y llama
    `avisos_fin_de_prueba(DATE '1970-01-01' + $1::int)`; `olvidar` llama
    `olvidar_aviso_de_equipo($1)`.
  - `tareas.rs`: separar en `async fn encolar(&self, cuerpo: serde_json::Value, cuando: i64)` lo que
    hoy hace `crear`, y sumar:

```rust
#[async_trait]
impl ProgramadorDeFinDePrueba for CloudTasks {
    async fn programar_fin(&self, barberia: Uuid, hasta: Fecha, cuando: i64)
        -> Result<(), ErrorAviso>
    {
        self.encolar(json!({ "barberia": barberia, "prueba_hasta": hasta.dias() }), cuando)
            .await
            .map_err(|e| ErrorAviso(format!("programación: {e}")))
    }
}
```

- [ ] **Step 5: rutas.** En `api/src/avisos.rs` la petición interna acepta las dos formas:

```rust
#[derive(Deserialize)]
#[serde(untagged)]
pub enum TareaPeticion {
    Cita { barberia: Uuid, cita: Uuid, inicio: i64, revisar: bool },
    FinDePrueba { barberia: Uuid, prueba_hasta: i32 },
}
```

  y `recordar` responde con `casos.recordar(tarea)` o `casos.fin_de_prueba(barberia,
  Fecha::desde_dias(prueba_hasta))`. Sumar `pub fn avisos_admin(casos: Arc<AvisosDeNegocio>)` con
  `PUT` y `DELETE /v1/admin/avisos` (cuerpo `DispositivoPeticion`, respuesta 204), registrarlas en
  `openapi.rs` y exportarlas en `lib.rs`. En `main.rs`, `SinAvisosConfigurados` implementa también
  `ProgramadorDeFinDePrueba`, `adaptadores_de_avisos` lo devuelve, y se crea un solo
  `Arc<AvisosDeNegocio>` para `con_novedades` (registro y administración), `con_prueba` y
  `avisos_admin`.
  En `avisos-sw.js`: `if (ruta?.startsWith('/b/') || ruta === '/admin')`.

- [ ] **Step 6: prueba de API** en `api/tests/avisos.rs`: `POST /v1/interno/recordatorios` con
  `{"barberia": …, "prueba_hasta": …}` y token de tarea válido responde 204; sin token, 403.
- [ ] **Step 7:** `cargo test` completo, contrato y tipos. Commit
  `feat: avisos al superadministrador y de fin de prueba`.

---

### Task 3: Embudo y ficha del superadministrador (backend)

**Files:**
- Modify: `backend/crates/domain/src/{admin.rs,lib.rs}`
- Modify: `backend/crates/application/src/{admin.rs,puertos.rs,lib.rs}`
- Modify: `backend/crates/infrastructure/src/postgres/admin.rs`, `backend/crates/api/src/admin.rs`
- Test: `backend/crates/domain/src/admin.rs`, `backend/crates/application/tests/admin.rs`

**Produces:** `BarberiaFila { en_prueba: bool, pidio_premium: bool, paso: Option<String> }`,
`DetalleRespuesta { celular: Option<String>, pidio_premium: bool, paso: Option<String> }` con
`paso` = `registrada` | `lista` | `primera_reserva` | `pidio_premium` | `pago`.

- [ ] **Step 1: prueba que falla** en `domain/src/admin.rs`:

```rust
    #[test]
    fn el_paso_es_el_mas_avanzado() {
        let h = |lista, con_reserva, con_pago, pidio| Hechos {
            lista, con_reserva, con_pago, pidio,
        };
        assert_eq!(h(false, false, false, false).paso().codigo(), "registrada");
        assert_eq!(h(true, false, false, false).paso().codigo(), "lista");
        assert_eq!(h(true, true, false, false).paso().codigo(), "primera_reserva");
        assert_eq!(h(true, true, false, true).paso().codigo(), "pidio_premium");
        assert_eq!(h(true, true, true, false).paso().codigo(), "pago");
    }
```

- [ ] **Step 2:** `cargo test -p domain`: falla, no existe `Hechos`.
- [ ] **Step 3:**

```rust
/// Lo que ya pasó con una barbería (spec 20 §11).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Hechos {
    pub lista: bool,
    pub con_reserva: bool,
    pub con_pago: bool,
    pub pidio: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paso {
    Registrada,
    Lista,
    PrimeraReserva,
    PidioPremium,
    Pago,
}

impl Hechos {
    pub fn paso(self) -> Paso {
        match self {
            Self { con_pago: true, .. } => Paso::Pago,
            Self { pidio: true, .. } => Paso::PidioPremium,
            Self { con_reserva: true, .. } => Paso::PrimeraReserva,
            Self { lista: true, .. } => Paso::Lista,
            _ => Paso::Registrada,
        }
    }
}

impl Paso {
    pub fn codigo(self) -> &'static str {
        match self {
            Self::Registrada => "registrada",
            Self::Lista => "lista",
            Self::PrimeraReserva => "primera_reserva",
            Self::PidioPremium => "pidio_premium",
            Self::Pago => "pago",
        }
    }
}
```

- [ ] **Step 4: puerto y caso de uso.** En `RepositorioAdmin`, con implementación por defecto para
  no tocar los falsos:

```rust
    async fn embudo(&self) -> Result<Vec<EnEmbudo>, ErrorRepositorio> {
        Ok(Vec::new())
    }
// junto a DatosBarberia
#[derive(Debug, Clone)]
pub struct EnEmbudo {
    pub barberia: Uuid,
    pub hechos: Hechos,
    pub celular: Option<String>,
}
```

  `Resumen` y `Detalle` suman `paso: Option<Paso>`, `pidio_premium: bool` y `Detalle` además
  `celular: Option<String>`. El paso solo se pone si la barbería está `en_prueba`, o si tiene
  celular y pago:

```rust
fn paso_de(b: &DatosBarberia, e: Option<&EnEmbudo>) -> Option<Paso> {
    let e = e?;
    (b.en_prueba || (e.celular.is_some() && e.hechos.con_pago)).then(|| e.hechos.paso())
}
```

  Prueba en `application/tests/admin.rs`: `Memoria` implementa `embudo` con un vector; `listar`
  devuelve `paso` solo para la barbería en prueba.
- [ ] **Step 5:** consulta en `postgres/admin.rs` (`abrir` + `SELECT ... FROM embudo()`) y campos
  nuevos en `api/src/admin.rs`. `cargo test`, contrato y tipos. Commit
  `feat: el superadministrador ve el embudo y el celular`.

---

### Task 4: Web de «Administración» y aviso de fin de prueba

**Files:**
- Modify: `web/src/features/admin/{Lista.tsx,Detalle.tsx}`, `web/src/features/admin/Admin.test.tsx`
- Modify: `web/src/api/avisos.ts`, `web/src/features/panel/{AvisosDelEquipo.tsx,Prueba.tsx,Prueba.test.tsx}`
- Create: `web/src/features/admin/pasos.ts`

- [ ] **Step 1: pruebas que fallan.**

```tsx
// Admin.test.tsx
test('filtra las que están en prueba y las que pidieron premium', async () => {
  const fila = { paga_hasta: '2027-01-07', estado: 'al_dia', pidio_premium: false, paso: null };
  apiFalsa({
    '/v1/admin/barberias': [200, [
      { ...fila, id: '1', slug: 'a', nombre: 'Vieja', en_prueba: false },
      { ...fila, id: '2', slug: 'b', nombre: 'Nueva', en_prueba: true, paso: 'lista' },
      { ...fila, id: '3', slug: 'c', nombre: 'Lista ya', en_prueba: true,
        pidio_premium: true, paso: 'pidio_premium' },
    ]],
  });
  montar('/admin', authFalsa(ANA));

  await screen.findByRole('link', { name: /Vieja/ });
  pulsar('En prueba');
  expect(screen.queryByRole('link', { name: /Vieja/ })).toBeNull();
  expect(screen.getByText('Lista para reservar')).toBeTruthy();
  pulsar('Pidió premium');
  expect(screen.queryByRole('link', { name: /Nueva(?! barbería)/ })).toBeNull();
  expect(screen.getByRole('link', { name: /Lista ya/ })).toBeTruthy();
});

// Prueba.test.tsx
test('el penúltimo día lo destaca', () => {
  pintar({ dias_prueba: 2 });
  screen.getByText('Mañana termina tu prueba');
});
```

- [ ] **Step 2:** `npx --prefix web vitest run src/features/admin src/features/panel`: FAIL.
- [ ] **Step 3:**

```ts
// features/admin/pasos.ts
export const PASOS: Record<string, string> = {
  registrada: 'Registrada',
  lista: 'Lista para reservar',
  primera_reserva: 'Ya tiene reservas',
  pidio_premium: 'Pidió premium',
  pago: 'Pagó',
};
```

  - `Lista.tsx`: estado `filtro: 'todas' | 'prueba' | 'premium'`, tres botones con `aria-pressed`,
    cada fila muestra `PASOS[b.paso]` si existe; con el filtro vacío, «Ninguna por ahora.».
  - `Lista.tsx` monta además `<AvisosDelEquipo barberia="admin" llamado="Avisarme de registros y
    solicitudes" />`.
  - `AvisosDelEquipo.tsx`: prop opcional `llamado = 'Avisarme de las reservas'` en el botón.
  - `avisos.ts`: `const rutaEquipo = (b: string) => b === 'admin' ? '/admin/avisos' :
    `/barberias/${b}/avisos`;`
  - `Detalle.tsx`: bajo la insignia, `PASOS[paso]` y, si hay `celular`, un enlace
    `https://wa.me/57{celular}` con texto «Escribir al {celular}».
  - `Prueba.tsx`: en `titulo`, `dias_prueba === 2` → «Mañana termina tu prueba»; la tarjeta suma
    `border-2 border-acento` cuando `en_prueba && (dias_prueba ?? 3) <= 2`.
- [ ] **Step 4:** pruebas del paso 2: PASS. Commit `feat: filtros, embudo y aviso de fin de prueba`.

---

### Task 5: Servicios sugeridos y horario con descanso

**Files:**
- Create: `web/src/features/panel/Sugeridos.tsx`, `web/src/features/panel/Sugeridos.test.tsx`
- Modify: `web/src/features/panel/Panel.tsx`, `web/src/features/horario/{Horario.tsx,Horario.test.tsx}`

**Produces:** `<Sugeridos barberia={id} creados={repetirServicios} />`.

- [ ] **Step 1: pruebas que fallan.**

```tsx
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import { ANA, apiFalsa, authFalsa } from '../../pruebas/montar';
import { ProveedorSesion } from '../../sesion/contexto';
import { Sugeridos } from './Sugeridos';

test('crea los que quedan con sus precios', async () => {
  const api = apiFalsa({ 'POST /v1/barberias/1/servicios': [201, { id: 's' }] });
  const creados = vi.fn();
  render(
    <ProveedorSesion auth={authFalsa(ANA)}>
      <Sugeridos barberia="1" creados={creados} />
    </ProveedorSesion>,
  );
  fireEvent.click(screen.getByRole('button', { name: 'Quitar Barba' }));
  fireEvent.change(screen.getByLabelText('Precio de Corte'), { target: { value: '20000' } });
  fireEvent.change(screen.getByLabelText('Precio de Corte y barba'), {
    target: { value: '30.000' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Crear estos servicios' }));
  await waitFor(() => expect(creados).toHaveBeenCalled());
  expect(api.mock.calls.map(([, o]) => JSON.parse(o!.body as string))).toEqual([
    { nombre: 'Corte', duracion_min: 30, precio: 20000, visible: true, activo: true },
    { nombre: 'Corte y barba', duracion_min: 45, precio: 30000, visible: true, activo: true },
  ]);
});
```

  En `Horario.test.tsx`, el botón pasa a llamarse «Lunes a sábado, 9 a. m. a 7 p. m.» con la línea
  «Descanso de 1 a 2 p. m.» y el cuerpo enviado incluye `descanso_desde: '13:00'` y
  `descanso_hasta: '14:00'` en los seis días.
- [ ] **Step 2:** correr ambas: FAIL.
- [ ] **Step 3:**

```tsx
import { X } from 'lucide-react';
import { useState, type FormEvent } from 'react';
import { useEnvio } from '../../api/useEnvio';
import { Mensaje } from '../../componentes/Mensaje';

const SUGERIDOS = [
  { nombre: 'Corte', duracion_min: 30 },
  { nombre: 'Barba', duracion_min: 20 },
  { nombre: 'Corte y barba', duracion_min: 45 },
];

/** Los servicios de casi toda barbería: el dueño solo pone el precio (spec 20 §11). */
export function Sugeridos({ barberia, creados }: { barberia: string; creados: () => void }) {
  const { enviar, enviando, error } = useEnvio();
  const [quitados, setQuitados] = useState<string[]>([]);
  const [precios, setPrecios] = useState<Record<string, string>>({});
  const quedan = SUGERIDOS.filter((s) => !quitados.includes(s.nombre));
  if (!quedan.length) return null;

  async function crear(evento: FormEvent) {
    evento.preventDefault();
    let alguno = false;
    for (const s of quedan) {
      const nuevo = await enviar(`/barberias/${barberia}/servicios`, {
        metodo: 'POST',
        cuerpo: {
          ...s,
          precio: Number((precios[s.nombre] ?? '').replace(/\D/g, '')),
          visible: true,
          activo: true,
        },
      });
      if (nuevo === null) break;
      alguno = true;
    }
    // Lo que alcanzó a crearse ya se ve.
    if (alguno) creados();
  }

  return (
    <form className="tarjeta space-y-3 p-4" onSubmit={(e) => void crear(e)}>
      <p className="font-bold">Empieza con estos y pon tus precios</p>
      {quedan.map((s) => (
        <div key={s.nombre} className="flex items-end gap-2">
          <label className="min-w-0 flex-1 font-bold">
            {s.nombre} <span className="font-normal text-suave">{s.duracion_min} min</span>
            <input
              className="campo mt-1"
              aria-label={`Precio de ${s.nombre}`}
              required
              inputMode="numeric"
              pattern="[0-9. ]+"
              placeholder="Precio"
              value={precios[s.nombre] ?? ''}
              onChange={(e) => setPrecios((p) => ({ ...p, [s.nombre]: e.target.value }))}
            />
          </label>
          <button
            type="button"
            className="boton w-12 px-0"
            aria-label={`Quitar ${s.nombre}`}
            onClick={() => setQuitados((q) => [...q, s.nombre])}
          >
            <X aria-hidden size={18} />
          </button>
        </div>
      ))}
      <Mensaje error={error} />
      <button type="submit" className="boton-principal w-full" disabled={enviando}>
        Crear estos servicios
      </button>
    </form>
  );
}
```

  En `Panel.tsx`, dentro de `sinConfigurar`, después de `Pasos`:
  `{conServicio === 0 && <Sugeridos barberia={id} creados={repetirServicios} />}`.
  Comprobar que `repetirServicios` no desmonte la lista entera de forma visible.
  En `Horario.tsx`, `SEMANA_TIPICA` suma `descanso_desde: '13:00', descanso_hasta: '14:00'` y el
  botón, una segunda línea `<span className="block text-sm font-normal">Descanso de 1 a 2 p. m.</span>`.
- [ ] **Step 4:** PASS. Commit `feat: servicios sugeridos y horario con descanso`.

---

### Task 6: Compartir en «Mi página»

**Files:**
- Create: `web/src/features/pagina/Compartir.tsx`, `web/src/features/pagina/Compartir.test.tsx`
- Modify: `web/src/features/pagina/MiPagina.tsx` (debajo de «Ver página»)

- [ ] **Step 1: prueba que falla.**

```tsx
import { render, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { Compartir } from './Compartir';

test('trae los textos con el enlace y los pasos de Google', () => {
  render(<Compartir nombre="El Corte" slug="el-corte" />);
  const whatsapp = screen.getByRole('link', { name: 'Enviar por WhatsApp' });
  expect(decodeURIComponent(whatsapp.getAttribute('href')!)).toContain('/b/el-corte');
  expect(screen.getByRole('button', { name: 'Copiar texto para Instagram' })).toBeTruthy();
  expect(screen.getByText(/Perfil de Empresa/)).toBeTruthy();
});
```

- [ ] **Step 2:** FAIL, no existe el módulo.
- [ ] **Step 3:**

```tsx
import { Check, Copy, MessageCircle } from 'lucide-react';
import { useState } from 'react';

/** Textos listos para llevar clientes al enlace de reservas (spec 20 §11). */
export function Compartir({ nombre, slug }: { nombre: string; slug: string }) {
  const enlace = `${window.location.origin}/b/${slug}`;
  const whatsapp = `Ya puedes reservar tu turno en ${nombre} desde el celular: ${enlace}`;
  const instagram = `Reserva tu turno en ${nombre}. El enlace está en el perfil: ${enlace}`;
  const [copiado, setCopiado] = useState(false);

  async function copiar() {
    try {
      await navigator.clipboard.writeText(instagram);
      setCopiado(true);
    } catch {
      setCopiado(false);
    }
  }

  return (
    <details className="tarjeta px-4">
      <summary className="flex min-h-12 cursor-pointer items-center font-bold">
        Compartir mi enlace
      </summary>
      <div className="space-y-3 pb-4">
        <p className="text-sm break-words text-suave">{whatsapp}</p>
        <a
          className="boton w-full"
          href={`https://wa.me/?text=${encodeURIComponent(whatsapp)}`}
          target="_blank"
          rel="noopener noreferrer"
        >
          <MessageCircle aria-hidden size={18} />
          Enviar por WhatsApp
        </a>
        <p className="text-sm break-words text-suave">{instagram}</p>
        <button type="button" className="boton w-full" onClick={() => void copiar()}>
          {copiado ? <Check aria-hidden size={18} /> : <Copy aria-hidden size={18} />}
          {copiado ? 'Texto copiado' : 'Copiar texto para Instagram'}
        </button>
        <h2 className="pt-1 text-lg">En Google</h2>
        <ol className="list-decimal space-y-1 pl-5 text-sm">
          <li>Busca tu barbería en Google con la cuenta que administra tu Perfil de Empresa.</li>
          <li>Toca «Editar perfil».</li>
          <li>En «Reservas» o «Sitio web», pega {enlace}.</li>
          <li>Guarda. Google puede tardar unos días en mostrarlo.</li>
        </ol>
      </div>
    </details>
  );
}
```

  Antes de dar por buenos los pasos de Google, comprobar los nombres de los menús en la ayuda
  oficial de Google Business Profile y ajustar el texto.
  En `MiPagina.tsx`: `<Compartir nombre={barberia.nombre} slug={barberia.slug} />`.
- [ ] **Step 4:** PASS. Commit `feat: textos para compartir el enlace`.

---

### Task 7: Dos arreglos de la prueba local

**Files:**
- Modify: `web/src/features/registro/Crear.tsx`, `web/src/features/equipo/iniciales.ts`,
  `web/src/componentes/Iniciales.tsx`
- Test: `web/src/features/equipo/iniciales.test.ts`

- [ ] **Step 1: prueba que falla.**

```ts
import { expect, test } from 'vitest';
import { iniciales } from './iniciales';

test('las iniciales saltan las partículas', () => {
  expect(iniciales('Barbero de Prueba')).toBe('BP');
  expect(iniciales('La Esquina')).toBe('LE');
  expect(iniciales('Santi')).toBe('SA');
});
```

- [ ] **Step 2:** FAIL: devuelve `BD`.
- [ ] **Step 3:**

```ts
const PARTICULAS = ['de', 'del', 'la', 'las', 'los', 'y'];

/** Las de las dos primeras palabras que dicen algo o, con una sola, sus dos primeras letras. */
export function iniciales(nombre: string) {
  // La primera palabra siempre cuenta: «La Esquina» es LE.
  const palabras = nombre
    .trim()
    .split(/\s+/)
    .filter((p, i) => i === 0 || !PARTICULAS.includes(p.toLowerCase()));
  const texto = palabras.length > 1 ? palabras[0][0] + palabras[1][0] : palabras[0].slice(0, 2);
  return texto.toUpperCase();
}
```

  En `Iniciales.tsx`, conservar la regla del número final y usar `iniciales(nombre)` en el otro
  caso. Comprobar que ninguna prueba dependa de la inicial única de un nombre de una palabra.
  En `Crear.tsx`: `parceflow.com/b/{slug || 'tu-barberia'}. Después no se puede cambiar.`
- [ ] **Step 4:** `npx --prefix web vitest run`: PASS. Commit `fix: iniciales y ayuda del enlace`.

---

### Task 8: Cierre

**Files:**
- Modify: `docs/operacion/despliegue.md`, `docs/superpowers/pendientes.md`

- [ ] **Step 1:** en `despliegue.md`, anotar que la cola de tareas también lleva el aviso de fin de
  prueba (misma URL, sin variables nuevas) y que el superadministrador activa sus avisos en
  «Administración».
- [ ] **Step 2:** en `pendientes.md`, anotar lo que falta probar a mano: avisos en un celular real y
  la tarea programada en pruebas.
- [ ] **Step 3:** correr todo: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test`, `npx --prefix web vitest run`, `npm --prefix web run build`.
- [ ] **Step 4:** ver en Chrome, en local y en claro y oscuro: «Administración» con sus filtros, los
  sugeridos, el horario y «Compartir». Commit `docs: tanda 2 del spec 20`.
