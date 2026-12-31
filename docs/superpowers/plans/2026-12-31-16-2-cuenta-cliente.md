# Cuenta del cliente, tanda 2: Plan de implementación

> **Para quien ejecute:** sub-skill requerida: superpowers:executing-plans (en la sesión) o
> superpowers:subagent-driven-development. Los pasos usan casillas `- [ ]`.

**Objetivo:** el cliente ve sus barberías con visitas y calificaciones, marca favoritas, vuelve
a reservar, y la aplicación instalada desde su perfil abre en `/mi`.

**Arquitectura:** una tabla `cuenta_favorita` con RLS por uid; el resumen por barbería se
calcula en `application` a partir de las mismas citas vinculadas de la tanda 1; la web agrega
una sección en `/mi` y un manifiesto propio.

**Tecnologías:** Rust (axum, sqlx, utoipa), PostgreSQL con RLS, React, Vite, Vitest, Playwright.

**Spec:** `docs/superpowers/specs/2026-12-31-16-cuenta-cliente-design.md` (§5, §7, §8, §9).

## Reglas para todas las tareas

- Commits locales; **sin push ni PR**. Cada commit termina con
  `Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>`.
- No incluir `.gitignore` ni `backend/.sqlx/`.
- Interfaz en español, de tú; iconos SVG (`lucide-react`), sin emojis; controles de 44 px.
- Sin Prettier. Compilar Rust con `CARGO_TARGET_DIR=target/otra` (hay una API corriendo).
- Las consultas `query!` se validan contra la base local (puerto 5433).
- Al agregar una migración, `touch` las pruebas de base para que se recompilen.

---

### Task 1: Tabla de favoritas

**Files:**
- Create: `backend/migrations/0018_favoritas.sql`
- Test: `backend/crates/infrastructure/tests/esquema_cuentas.rs`

**Produces:** tabla `cuenta_favorita (cuenta_id, barberia_id, creada_en)`; el rol
`parce_publico` solo toca las de su uid, y solo de barberías donde tiene una cita guardada.

- [ ] **Step 1: prueba que falla.** Agregar al final de `esquema_cuentas.rs` y sumar
  `"cuenta_favorita"` a la lista de tablas de `la_barberia_no_ve_las_cuentas`:

```rust
async fn marcar(
    tx: &mut Transaction<'_, Postgres>,
    cuenta: Uuid,
    barberia: Uuid,
) -> Result<u64, sqlx::Error> {
    sqlx::query(
        "INSERT INTO cuenta_favorita (cuenta_id, barberia_id) VALUES ($1, $2)
         ON CONFLICT DO NOTHING",
    )
    .bind(cuenta)
    .bind(barberia)
    .execute(&mut **tx)
    .await
    .map(|r| r.rows_affected())
}

#[sqlx::test(migrations = "../../migrations")]
async fn las_favoritas_son_de_cada_cuenta(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let b = local(&admin, "b").await;
    let (_, cita) = atencion(&admin, &a, "completada", 1).await;
    let cuenta = sembrar(&admin, "u1", a.barberia, cita).await;
    let mut publico = como(&opciones, "parce_publico").await;

    let mut tx = con(&mut publico, &uid("u1")).await;
    assert!(
        marcar(&mut tx, cuenta, b.barberia).await.is_err(),
        "sin ninguna cita allí"
    );
    drop(tx);

    let mut tx = con(&mut publico, &uid("u1")).await;
    assert_eq!(marcar(&mut tx, cuenta, a.barberia).await.unwrap(), 1);
    tx.commit().await.unwrap();

    let mut tx = con(&mut publico, &uid("u2")).await;
    assert_eq!(cuantas(&mut tx, "cuenta_favorita").await, 0);
    assert!(marcar(&mut tx, cuenta, a.barberia).await.is_err(), "con la cuenta de otra");
    drop(tx);

    sqlx::query("DELETE FROM cuenta_cliente WHERE id = $1")
        .bind(cuenta)
        .execute(&admin)
        .await
        .unwrap();
    let quedan: i64 = valor(&admin, "SELECT count(*) FROM cuenta_favorita".into()).await;
    assert_eq!(quedan, 0);
}
```

- [ ] **Step 2:** `cargo test -p infrastructure --test esquema_cuentas`. Esperado: falla,
  `relation "cuenta_favorita" does not exist` (en español).
- [ ] **Step 3: migración.**

```sql
-- Barberías favoritas de una cuenta de cliente (spec 16, tanda 2).
CREATE TABLE cuenta_favorita (
  cuenta_id   uuid NOT NULL REFERENCES cuenta_cliente (id) ON DELETE CASCADE,
  barberia_id uuid NOT NULL REFERENCES barberia (id),
  creada_en   timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (cuenta_id, barberia_id)
);
ALTER TABLE cuenta_favorita ENABLE ROW LEVEL SECURITY;
GRANT SELECT, DELETE, INSERT (cuenta_id, barberia_id) ON cuenta_favorita TO parce_publico;

-- Solo lo propio, y solo una barbería donde tiene una cita guardada.
CREATE POLICY propia ON cuenta_favorita TO parce_publico
  USING (cuenta_id IN (SELECT id FROM cuenta_cliente WHERE firebase_uid = ctx_uid()))
  WITH CHECK (cuenta_id IN (SELECT id FROM cuenta_cliente WHERE firebase_uid = ctx_uid())
    AND EXISTS (SELECT 1 FROM cuenta_cita cc
      WHERE cc.cuenta_id = cuenta_favorita.cuenta_id
        AND cc.barberia_id = cuenta_favorita.barberia_id));
```

- [ ] **Step 4:** `touch crates/infrastructure/tests/esquema_cuentas.rs`, correr la prueba
  (esperado: 4 pasan) y `sqlx migrate run`.
- [ ] **Step 5:** commit `feat: tabla de barberías favoritas`.

---

### Task 2: Resumen por barbería (application e infraestructura)

**Files:**
- Modify: `backend/crates/application/src/cuentas.rs`, `application/src/lib.rs`,
  `infrastructure/src/postgres/cuentas.rs`
- Test: `application/tests/cuentas.rs`, `infrastructure/tests/cuentas.rs`

**Produces:**
- `MiBarberia { id: Uuid, nombre: String, slug: String, visitas: u32, promedio: Option<f64>, ultima_visita: Option<Fecha>, favorita: bool }`
- `Cuentas::barberias(token) -> Result<Vec<MiBarberia>, ErrorAcceso>`
- `Cuentas::marcar_favorita(token, barberia: Uuid, favorita: bool) -> Result<(), ErrorAcceso>`
- `RepositorioCuentas::{favoritas(uid) -> Vec<Uuid>, favorita(uid, cuenta, barberia, si)}`

- [ ] **Step 1: prueba que falla** en `application/tests/cuentas.rs`. En `RepoCuentas`
  agregar el campo `favoritas: Mutex<BTreeSet<(String, Uuid)>>` (importar `BTreeSet` y
  `application::CalificacionHecha`), en su `borrar` añadir
  `self.favoritas.lock().unwrap().retain(|(de, _)| de != uid);`, e implementar:

```rust
    async fn favoritas(&self, uid: &str) -> Result<Vec<Uuid>, ErrorRepositorio> {
        Ok(self
            .favoritas
            .lock()
            .unwrap()
            .iter()
            .filter(|(de, _)| de == uid)
            .map(|(_, barberia)| *barberia)
            .collect())
    }
    async fn favorita(
        &self,
        uid: &str,
        _: Uuid,
        barberia: Uuid,
        si: bool,
    ) -> Result<(), ErrorRepositorio> {
        let mut favoritas = self.favoritas.lock().unwrap();
        if si {
            favoritas.insert((uid.into(), barberia));
        } else {
            favoritas.remove(&(uid.into(), barberia));
        }
        Ok(())
    }
```

y las pruebas:

```rust
#[tokio::test]
async fn resume_las_barberias_con_las_favoritas_primero() {
    let (casos, _, citas) = casos();
    con_cuenta(&casos, "u1").await;
    for (barberia, id, fecha, estado, estrellas) in [
        (1, 1, "2026-12-01", EstadoCita::Completada, Some(5)),
        (1, 2, "2026-12-20", EstadoCita::Completada, Some(4)),
        (1, 3, "2026-12-28", EstadoCita::NoAsistio, None),
        (2, 4, "2026-12-27", EstadoCita::Completada, None),
        (3, 5, "2027-01-02", EstadoCita::Reservada, None),
    ] {
        let mut c = cita(fecha, 900, estado);
        c.calificacion = estrellas.map(|estrellas| CalificacionHecha {
            estrellas,
            comentario: String::new(),
        });
        citas.poner(barberia, id, c);
        casos
            .guardar_cita("u1", &format!("{barberia}-{id}"))
            .await
            .unwrap();
    }
    let ids = |lista: &[application::MiBarberia]| {
        lista.iter().map(|b| b.id.as_u128()).collect::<Vec<_>>()
    };

    // Por última visita; sin visitas, al final.
    let lista = casos.barberias("u1").await.unwrap();
    assert_eq!(ids(&lista), [2, 1, 3]);
    assert_eq!((lista[1].visitas, lista[1].promedio), (2, Some(4.5)));
    assert_eq!(lista[1].ultima_visita, Some(dia("2026-12-20")));
    assert_eq!((lista[2].visitas, lista[2].ultima_visita), (0, None));

    casos
        .marcar_favorita("u1", Uuid::from_u128(3), true)
        .await
        .unwrap();
    let lista = casos.barberias("u1").await.unwrap();
    assert_eq!(ids(&lista), [3, 2, 1]);
    assert!(lista[0].favorita);

    casos
        .marcar_favorita("u1", Uuid::from_u128(3), false)
        .await
        .unwrap();
    assert_eq!(ids(&casos.barberias("u1").await.unwrap()), [2, 1, 3]);
}

#[tokio::test]
async fn no_se_marca_una_barberia_ajena() {
    let (casos, _, _) = casos();
    con_cuenta(&casos, "u1").await;
    assert!(matches!(
        casos.marcar_favorita("u1", Uuid::from_u128(9), true).await,
        Err(ErrorAcceso::NoEncontrada)
    ));
}
```

- [ ] **Step 2:** `cargo test -p application --test cuentas`. Esperado: no compila
  (`MiBarberia` no existe).
- [ ] **Step 3: implementar** en `application/src/cuentas.rs`.

En el trait:

```rust
    async fn favoritas(&self, uid: &str) -> Result<Vec<Uuid>, ErrorRepositorio>;

    async fn favorita(
        &self,
        uid: &str,
        cuenta: Uuid,
        barberia: Uuid,
        si: bool,
    ) -> Result<(), ErrorRepositorio>;
```

Tipo y casos (importar `domain::Fecha`):

```rust
pub struct MiBarberia {
    pub id: Uuid,
    pub nombre: String,
    /// Para volver a reservar.
    pub slug: String,
    /// Citas atendidas.
    pub visitas: u32,
    /// De las estrellas que dio.
    pub promedio: Option<f64>,
    pub ultima_visita: Option<Fecha>,
    pub favorita: bool,
}
```

```rust
    /// Las barberías con al menos una cita guardada: favoritas primero, luego la última visita.
    pub async fn barberias(&self, token: &str) -> Result<Vec<MiBarberia>, ErrorAcceso> {
        let uid = self.uid(token).await?;
        self.propia(&uid).await?;
        let favoritas = self.repositorio.favoritas(&uid).await?;
        let mut lista = Vec::new();
        for (barberia, ids) in self.por_barberia(&uid).await? {
            let vistas = self.enlaces.vistas(barberia, &ids).await?;
            let Some((_, primera)) = vistas.first() else {
                continue;
            };
            let atendidas: Vec<_> = vistas
                .iter()
                .filter(|(_, v)| v.cita.estado == EstadoCita::Completada)
                .map(|(_, v)| &v.cita)
                .collect();
            let estrellas: Vec<u32> = vistas
                .iter()
                .filter_map(|(_, v)| v.cita.calificacion.as_ref())
                .map(|c| c.estrellas.into())
                .collect();
            lista.push(MiBarberia {
                id: barberia,
                nombre: primera.cita.barberia.clone(),
                slug: primera.cita.slug.clone(),
                visitas: atendidas.len() as u32,
                promedio: (!estrellas.is_empty())
                    .then(|| f64::from(estrellas.iter().sum::<u32>()) / estrellas.len() as f64),
                ultima_visita: atendidas.iter().map(|c| c.fecha).max(),
                favorita: favoritas.contains(&barberia),
            });
        }
        lista.sort_by(|a, b| {
            (b.favorita, b.ultima_visita)
                .cmp(&(a.favorita, a.ultima_visita))
                .then_with(|| a.nombre.cmp(&b.nombre))
        });
        Ok(lista)
    }

    pub async fn marcar_favorita(
        &self,
        token: &str,
        barberia: Uuid,
        favorita: bool,
    ) -> Result<(), ErrorAcceso> {
        let uid = self.uid(token).await?;
        let cuenta = self.propia(&uid).await?;
        // Solo una barbería de las suyas.
        if !self.por_barberia(&uid).await?.contains_key(&barberia) {
            return Err(ErrorAcceso::NoEncontrada);
        }
        Ok(self
            .repositorio
            .favorita(&uid, cuenta.id, barberia, favorita)
            .await?)
    }

    async fn por_barberia(&self, uid: &str) -> Result<BTreeMap<Uuid, Vec<Uuid>>, ErrorAcceso> {
        let mut mapa: BTreeMap<Uuid, Vec<Uuid>> = BTreeMap::new();
        for (barberia, cita) in self.repositorio.vinculos(uid).await? {
            mapa.entry(barberia).or_default().push(cita);
        }
        Ok(mapa)
    }
```

En `citas`, reemplazar el bloque que arma `por_barberia` por
`for (barberia, ids) in self.por_barberia(&uid).await? {`.
Exportar `MiBarberia` en `lib.rs`.

- [ ] **Step 4:** correr la prueba. Esperado: pasan las 8.
- [ ] **Step 5: prueba del repositorio** en `infrastructure/tests/cuentas.rs`:

```rust
#[sqlx::test(migrations = "../../migrations")]
async fn las_favoritas_se_marcan_y_quitan(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let (_, cita) = atencion(&admin, &a, "completada", 1).await;
    let repo = publico(&opciones).await;
    let cuenta = repo.guardar("u1", "Leo", None, "1").await.unwrap();
    repo.vincular("u1", cuenta.id, a.barberia, cita).await.unwrap();

    for _ in 0..2 {
        repo.favorita("u1", cuenta.id, a.barberia, true).await.unwrap();
    }
    assert_eq!(repo.favoritas("u1").await.unwrap(), [a.barberia]);
    assert!(repo.favoritas("u2").await.unwrap().is_empty());
    repo.favorita("u1", cuenta.id, a.barberia, false).await.unwrap();
    assert!(repo.favoritas("u1").await.unwrap().is_empty());
}
```

- [ ] **Step 6: implementar** en `postgres/cuentas.rs`:

```rust
    async fn favoritas(&self, uid: &str) -> Result<Vec<Uuid>, ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        let filas = sqlx::query!("SELECT barberia_id FROM cuenta_favorita")
            .fetch_all(&mut *tx)
            .await
            .map_err(fallo)?;
        Ok(filas.into_iter().map(|f| f.barberia_id).collect())
    }

    async fn favorita(
        &self,
        uid: &str,
        cuenta: Uuid,
        barberia: Uuid,
        si: bool,
    ) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        if si {
            sqlx::query!(
                "INSERT INTO cuenta_favorita (cuenta_id, barberia_id) VALUES ($1, $2)
                 ON CONFLICT DO NOTHING",
                cuenta,
                barberia
            )
            .execute(&mut *tx)
            .await
            .map_err(fallo)?;
        } else {
            sqlx::query!(
                "DELETE FROM cuenta_favorita WHERE cuenta_id = $1 AND barberia_id = $2",
                cuenta,
                barberia
            )
            .execute(&mut *tx)
            .await
            .map_err(fallo)?;
        }
        tx.commit().await.map_err(fallo)
    }
```

- [ ] **Step 7:** `cargo test -p application -p infrastructure`, `cargo fmt`, commit
  `feat: resumen por barbería y favoritas`.

---

### Task 3: Rutas

**Files:**
- Modify: `backend/crates/api/src/cuentas.rs`, `api/src/openapi.rs`, `backend/openapi.json`,
  `web/src/api/esquema.d.ts`, `web/src/api/tipos.ts`
- Test: `backend/crates/api/tests/cuentas.rs`

**Produces:** `GET /v1/mi/barberias` → `MiBarberiaRespuesta[]`
(`{id, nombre, slug, visitas, promedio, ultima_visita, favorita}`);
`PUT`/`DELETE /v1/mi/barberias/{id}/favorita` → 204. Tipo web `MiBarberia`.

- [ ] **Step 1: prueba que falla.** En `sin_sesion_no_hay_cuenta` agregar a la lista
  `(Method::GET, "/mi/barberias", None)` y
  `(Method::PUT, favorita.as_str(), None)`, con
  `let favorita = format!("/mi/barberias/{}/favorita", Uuid::new_v4());`. Y al final:

```rust
#[sqlx::test(migrations = "../../migrations")]
async fn mis_barberias_y_favoritas(_grupo: PgPoolOptions, opciones: PgConnectOptions) {
    let p = preparar(opciones).await;
    crear_cuenta(&p, "u1").await;
    crear_cuenta(&p, "u2").await;
    let codigo = reservar(&p).await;
    guardar(&p, "u1", &codigo).await;

    let (estado, lista) = pedir(&p, Method::GET, "/mi/barberias", Some("u1"), None, None).await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(lista[0]["slug"], "el-corte");
    assert_eq!(lista[0]["visitas"], 0);
    assert_eq!(lista[0]["favorita"], false);
    let ruta = format!("/mi/barberias/{}/favorita", lista[0]["id"].as_str().unwrap());

    let (estado, _) = pedir(&p, Method::PUT, &ruta, Some("u2"), None, None).await;
    assert_eq!(estado, StatusCode::NOT_FOUND, "sin citas allí");
    let (estado, _) = pedir(&p, Method::PUT, &ruta, Some("u1"), None, None).await;
    assert_eq!(estado, StatusCode::NO_CONTENT);
    let (_, lista) = pedir(&p, Method::GET, "/mi/barberias", Some("u1"), None, None).await;
    assert_eq!(lista[0]["favorita"], true);
    pedir(&p, Method::DELETE, &ruta, Some("u1"), None, None).await;
    let (_, lista) = pedir(&p, Method::GET, "/mi/barberias", Some("u1"), None, None).await;
    assert_eq!(lista[0]["favorita"], false);
}
```

- [ ] **Step 2:** `cargo test -p api --test cuentas`. Esperado: 404 donde se espera 401 o 200.
- [ ] **Step 3: implementar** en `api/src/cuentas.rs` (importar `MiBarberia` y `routing::put`).

Rutas:

```rust
        .route("/v1/mi/barberias", get(barberias))
        .route("/v1/mi/barberias/{id}/favorita", put(marcar).delete(desmarcar))
```

Respuesta y manejadores:

```rust
#[derive(Serialize, ToSchema)]
pub struct MiBarberiaRespuesta {
    id: Uuid,
    nombre: String,
    slug: String,
    visitas: u32,
    promedio: Option<f64>,
    /// `AAAA-MM-DD`.
    ultima_visita: Option<String>,
    favorita: bool,
}

impl From<MiBarberia> for MiBarberiaRespuesta {
    fn from(b: MiBarberia) -> Self {
        Self {
            id: b.id,
            nombre: b.nombre,
            slug: b.slug,
            visitas: b.visitas,
            promedio: b.promedio,
            ultima_visita: b.ultima_visita.map(|f| f.to_string()),
            favorita: b.favorita,
        }
    }
}

#[utoipa::path(get, path = "/v1/mi/barberias",
    responses((status = 200, body = [MiBarberiaRespuesta])))]
pub async fn barberias(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
) -> Result<Json<Vec<MiBarberiaRespuesta>>, ErrorApi> {
    r.contar(&r.consultas, &cabeceras, &extensiones)?;
    let lista = r.casos.barberias(&token).await?;
    Ok(Json(lista.into_iter().map(Into::into).collect()))
}

#[utoipa::path(put, path = "/v1/mi/barberias/{id}/favorita", params(("id" = Uuid, Path)),
    responses((status = 204)))]
pub async fn marcar(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ErrorApi> {
    r.contar(&r.cambios, &cabeceras, &extensiones)?;
    r.casos.marcar_favorita(&token, id, true).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path = "/v1/mi/barberias/{id}/favorita", params(("id" = Uuid, Path)),
    responses((status = 204)))]
pub async fn desmarcar(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ErrorApi> {
    r.contar(&r.cambios, &cabeceras, &extensiones)?;
    r.casos.marcar_favorita(&token, id, false).await?;
    Ok(StatusCode::NO_CONTENT)
}
```

En `openapi.rs` agregar `cuentas::barberias, cuentas::marcar, cuentas::desmarcar`.

- [ ] **Step 4:** correr la prueba (esperado: 6 pasan);
  `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato`; en `web/`, `npm run api:tipos`;
  en `tipos.ts`, `export type MiBarberia = Esquemas['MiBarberiaRespuesta'];`.
- [ ] **Step 5:** `cargo test`, `cargo clippy --all-targets -- -D warnings`, commit
  `feat: rutas de mis barberías`.

---

### Task 4: «Mis barberías» en el perfil

**Files:**
- Create: `web/src/features/mi/Barberias.tsx`
- Modify: `web/src/features/mi/Citas.tsx`
- Test: `web/src/features/mi/MiPerfil.test.tsx`

**Consumes:** `MiBarberia`, `useMio`, `diaCorto`/`fechaLarga`, `Estrella`.
**Produces:** `<Barberias />`, entre «Próximas» e «Historial».

- [ ] **Step 1: pruebas que fallan.** En las pruebas que ya simulan `/v1/mi/citas`, agregar
  `'GET /v1/mi/barberias': [200, []]`. Y al final del `describe`:

```tsx
  const barberia = (cambios: Record<string, unknown> = {}) => ({
    id: 'b1',
    nombre: 'El Corte',
    slug: 'el-corte',
    visitas: 3,
    promedio: 4.5,
    ultima_visita: '2026-12-20',
    favorita: false,
    ...cambios,
  });

  it('muestra cada barbería con sus visitas y deja volver a reservar', async () => {
    apiFalsa({
      'GET /v1/mi/cuenta': CUENTA,
      'GET /v1/mi/citas?pagina=0': citas(),
      'GET /v1/mi/barberias': [
        200,
        [barberia(), barberia({ id: 'b2', nombre: 'La Once', visitas: 0, promedio: null, ultima_visita: null })],
      ],
    });
    montar('/mi', authFalsa(LEO));
    const seccion = await screen.findByRole('region', { name: 'Mis barberías' });
    expect(within(seccion).getByText(/3 visitas/)).toBeTruthy();
    expect(within(seccion).getByText(/4,5/)).toBeTruthy();
    expect(within(seccion).getByText(/Aún sin visitas/)).toBeTruthy();
    expect(
      within(seccion).getAllByRole('link', { name: 'Reservar de nuevo' })[0].getAttribute('href'),
    ).toBe('/b/el-corte');
  });

  it('marca una favorita', async () => {
    const respuestas: Record<string, [number, unknown]> = {
      'GET /v1/mi/cuenta': CUENTA,
      'GET /v1/mi/citas?pagina=0': citas(),
      'GET /v1/mi/barberias': [200, [barberia()]],
      'PUT /v1/mi/barberias/b1/favorita': [204, null],
    };
    apiFalsa(respuestas);
    montar('/mi', authFalsa(LEO));
    const boton = await screen.findByRole('button', { name: 'Favorita: El Corte' });
    expect(boton.getAttribute('aria-pressed')).toBe('false');
    respuestas['GET /v1/mi/barberias'] = [200, [barberia({ favorita: true })]];
    fireEvent.click(boton);
    await waitFor(() => expect(boton.getAttribute('aria-pressed')).toBe('true'));
  });
```

- [ ] **Step 2:** `npx vitest run MiPerfil`. Esperado: fallan las dos nuevas.
- [ ] **Step 3: `Barberias.tsx`.**

```tsx
import { Heart } from 'lucide-react';
import { useState } from 'react';
import { Link } from 'react-router';
import { pedir } from '../../api/cliente';
import type { MiBarberia } from '../../api/tipos';
import { Estrella } from '../../componentes/Estrellas';
import { useSesion } from '../../sesion/contexto';
import { fechaLarga } from '../reserva/textos';
import { NO_SE_PUDO } from './CrearPerfil';
import { useMio } from './useMio';

const promedio = new Intl.NumberFormat('es-CO', { maximumFractionDigits: 1 });

export function Barberias() {
  const { auth } = useSesion();
  const [lista, recargar] = useMio<MiBarberia[]>('/mi/barberias');
  const [mensaje, setMensaje] = useState('');

  async function marcar(b: MiBarberia) {
    setMensaje('');
    try {
      await pedir(`/mi/barberias/${b.id}/favorita`, await auth.token(), {
        metodo: b.favorita ? 'DELETE' : 'PUT',
      });
      recargar();
    } catch {
      setMensaje(NO_SE_PUDO);
    }
  }

  // Sin citas guardadas, el aviso de «Próximas» ya explica qué hacer.
  if (lista.estado === 'cargando' || (lista.estado === 'listo' && lista.datos.length === 0)) {
    return null;
  }
  return (
    <section className="space-y-3" aria-labelledby="barberias">
      <h2 id="barberias" className="text-2xl">
        Mis barberías
      </h2>
      <p role="alert" className="font-bold text-alerta empty:hidden">
        {mensaje}
      </p>
      {lista.estado === 'error' ? (
        <button type="button" className="boton w-full" onClick={recargar}>
          Reintentar
        </button>
      ) : (
        <ul className="space-y-3">
          {lista.datos.map((b) => (
            <li key={b.id} className="tarjeta space-y-2 p-4">
              <div className="flex items-start justify-between gap-2">
                <h3 className="min-w-0 text-xl font-bold">{b.nombre}</h3>
                <button
                  type="button"
                  className="grid size-11 shrink-0 cursor-pointer place-items-center"
                  aria-label={`Favorita: ${b.nombre}`}
                  aria-pressed={b.favorita}
                  onClick={() => void marcar(b)}
                >
                  <Heart
                    aria-hidden
                    size={22}
                    className={b.favorita ? 'fill-acento text-acento' : 'text-suave'}
                  />
                </button>
              </div>
              <p>
                {b.visitas === 0
                  ? 'Aún sin visitas'
                  : `${b.visitas} ${b.visitas === 1 ? 'visita' : 'visitas'}`}
                {b.ultima_visita && ` · última el ${fechaLarga(b.ultima_visita).toLowerCase()}`}
              </p>
              {typeof b.promedio === 'number' && (
                <p className="flex items-center gap-1 text-sm text-suave">
                  <Estrella llena tamano={16} />
                  {promedio.format(b.promedio)} que le diste
                </p>
              )}
              <Link className="boton" to={`/b/${b.slug}`}>
                Reservar de nuevo
              </Link>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
```

- [ ] **Step 4:** en `Citas.tsx`, agregar `const [cambios, setCambios] = useState(0);`, sumar
  `setCambios((n) => n + 1);` tras quitar una cita, y entre las dos secciones
  `<Barberias key={cambios} />`.
- [ ] **Step 5:** `npm test`, `npm run lint`, `npm run build`, commit
  `feat: mis barberías, favoritas y reservar de nuevo`.

---

### Task 5: App instalada, política y revisión

**Files:**
- Create: `web/public/manifest-cliente.webmanifest`, `web/src/features/mi/useManifiesto.ts`
- Modify: `web/src/features/mi/MiPerfil.tsx`, `features/reserva/Privacidad.tsx`,
  `web/e2e/datos.ts`, `docs/superpowers/pendientes.md`
- Test: `web/src/features/mi/MiPerfil.test.tsx`

- [ ] **Step 1: prueba que falla.**

```tsx
  it('instalada desde aquí, abre en el perfil', () => {
    apiFalsa({});
    document.head.innerHTML = '<link rel="manifest" href="/manifest.webmanifest">';
    const manifiesto = () => document.querySelector('link[rel="manifest"]')?.getAttribute('href');
    const { unmount } = montar('/mi', authFalsa(null));
    expect(manifiesto()).toBe('/manifest-cliente.webmanifest');
    unmount();
    expect(manifiesto()).toBe('/manifest.webmanifest');
  });
```


- [ ] **Step 2:** `npx vitest run MiPerfil`. Esperado: falla.
- [ ] **Step 3:** el manifiesto:

```json
{
  "name": "parce-flow",
  "short_name": "parce-flow",
  "lang": "es",
  "start_url": "/mi",
  "scope": "/",
  "display": "standalone",
  "background_color": "#0b0b0c",
  "theme_color": "#0b0b0c",
  "icons": [
    { "src": "/icono-192.png", "sizes": "192x192", "type": "image/png" },
    { "src": "/icono-512.png", "sizes": "512x512", "type": "image/png" }
  ]
}
```

`useManifiesto.ts`:

```ts
import { useEffect } from 'react';

/** Si la instalan desde esta pantalla, el icono abre lo que diga ese manifiesto. */
export function useManifiesto(href: string) {
  useEffect(() => {
    const enlace = document.querySelector('link[rel="manifest"]');
    if (!enlace) return;
    const antes = enlace.getAttribute('href') ?? '';
    enlace.setAttribute('href', href);
    return () => enlace.setAttribute('href', antes);
  }, [href]);
}
```

En `MiPerfil()`, antes de los `return`:
`useManifiesto('/manifest-cliente.webmanifest');`.

- [ ] **Step 4:** en `Privacidad.tsx`, «las citas que guardes» pasa a «las citas que guardes y
  tus barberías favoritas». La versión sigue en 2026-12-31 porque aún no se ha publicado; si al
  ejecutar ya está publicada, subir `VERSION`, `AUTORIZACION_VERSION` y la prueba.
- [ ] **Step 5:** en `e2e/datos.ts`, junto a `/v1/mi/citas`:

```ts
          '/v1/mi/barberias': [
            {
              id: 'b1',
              nombre: NOMBRE,
              slug: 'compadres',
              visitas: 12,
              promedio: 4.5,
              ultima_visita: '2026-12-20',
              favorita: true,
            },
          ],
```

Correr `npx playwright test pantallas -g '\. /mi'` (en Git Bash, con
`MSYS_NO_PATHCONV=1`). Esperado: todas pasan. Mirar una captura a 360 px con las skills
`frontend-design` e `impeccable`.

- [ ] **Step 6:** en `pendientes.md`, «Probar a mano: instalar desde `/mi` en Android y en
  iPhone, comprobar que abre en el perfil y que se puede entrar con Google y con correo desde
  la app instalada».
- [ ] **Step 7:** `cargo test`, `npm test`, `npm run lint`, `npm run build`; commit
  `feat: la app instalada del cliente abre en su perfil`.

---

## Riesgo conocido

En iPhone la aplicación instalada no comparte la sesión con Safari: hay que entrar otra vez, y
la ventana de Google puede fallar dentro de ella. Se comprueba en el paso 6 de la tarea 5; si
falla, entrar con correo sigue sirviendo y el arreglo (inicio de sesión por redirección) se
decide aparte.
