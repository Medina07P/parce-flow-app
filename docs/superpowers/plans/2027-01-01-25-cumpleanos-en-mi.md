# Cumpleaños desde la cuenta del cliente: plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this
> plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. Sin subagentes.

**Goal:** que el cliente anote su cumpleaños en `/mi` y llegue a sus fichas sin fecha.

**Architecture:** la fecha se guarda en `cuenta_cliente`. Una función `SECURITY DEFINER`
(`copiar_cumple_cuenta`) la copia a las fichas de las citas guardadas en la cuenta, por barbería.
Los casos de uso de `Cuentas` la llaman al guardar la fecha y al guardar una cita. La web usa dos
rutas nuevas, `GET` y `PUT /v1/mi/cumple`.

**Tech Stack:** PostgreSQL, Rust (Axum, sqlx), React, Vitest, Playwright.

**Spec:** [25](../specs/2027-01-01-25-cumpleanos-en-mi-design.md)

## Global Constraints

- Rama `feature/cumpleanos-en-mi`. Se sube una sola vez, terminada.
- Pruebas solo contra la base local. Nunca contra la nube.
- Interfaz en español, de tú. Sin emojis. 360 px y controles de al menos 44 px.
- La migración debe funcionar también con la versión anterior de la API.
- `web/` no tiene Prettier: no formatear con él.
- Commits con `Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>`.
- Los comandos de `cargo` van en `backend/`; los de `npm`, en `web/`.

## Alcance de «sus fichas»

Las fichas de una cuenta son las de las citas guardadas en ella (`cuenta_cita`). Quien guarda la
cita de otra persona (con su enlace) la cuenta como propia, igual que hoy para verla o cancelarla.
La copia no reemplaza nunca una fecha.

---

### Task 1: La fecha en la cuenta y su copia a las fichas

**Files:**
- Create: `backend/migrations/0033_cumple_de_cuenta.sql`
- Modify: `backend/crates/application/src/cuentas.rs` (trait `RepositorioCuentas`)
- Modify: `backend/crates/infrastructure/src/postgres/cuentas.rs`
- Modify: `backend/crates/application/tests/cuentas.rs` (repositorio falso)
- Test: `backend/crates/infrastructure/tests/cuentas.rs`

**Interfaces:**
- Produces, en `RepositorioCuentas`:
  - `cumple(uid: &str) -> Result<Option<(u8, u8)>, ErrorRepositorio>` — (día, mes)
  - `guardar_cumple(uid: &str, cumple: Option<(u8, u8)>, version: &str) -> Result<(), ErrorRepositorio>`
  - `copiar_cumple(uid: &str, barberia: Uuid) -> Result<(), ErrorRepositorio>`

- [ ] **Step 1: Prueba que falla** — al final de `infrastructure/tests/cuentas.rs`:

```rust
async fn cortesia(pool: &PgPool, l: &Local) {
    sqlx::raw_sql(AssertSqlSafe(format!(
        "INSERT INTO programa_fidelidad (barberia_id, cumple_activo, cumple_texto)
         VALUES ('{}', true, 'Una bebida')",
        l.barberia
    )))
    .execute(pool)
    .await
    .unwrap();
}

/// (día, mes, si la marca de tiempo es la de la cuenta) de la ficha de una cita.
async fn ficha(pool: &PgPool, cita: Uuid) -> (Option<i16>, Option<i16>) {
    let dia = valor(
        pool,
        format!(
            "SELECT cl.cumple_dia FROM cita c JOIN cliente cl ON cl.id = c.cliente_id
             WHERE c.id = '{cita}'"
        ),
    )
    .await;
    let mes = valor(
        pool,
        format!(
            "SELECT cl.cumple_mes FROM cita c JOIN cliente cl ON cl.id = c.cliente_id
             WHERE c.id = '{cita}'"
        ),
    )
    .await;
    (dia, mes)
}

#[sqlx::test(migrations = "../../migrations")]
async fn el_cumple_de_la_cuenta_se_copia_solo_a_lo_propio_y_sin_fecha(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let admin = PgPool::connect_with(opciones.clone()).await.unwrap();
    let a = local(&admin, "a").await;
    let b = local(&admin, "b").await;
    let c = local(&admin, "c").await;
    cortesia(&admin, &a).await;
    cortesia(&admin, &c).await;
    let (_, sin_fecha) = atencion(&admin, &a, "confirmada", 1).await;
    let (_, ajena) = atencion(&admin, &a, "confirmada", 2).await;
    let (_, sin_cortesia) = atencion(&admin, &b, "confirmada", 3).await;
    let (_, con_fecha) = atencion(&admin, &c, "confirmada", 4).await;
    sqlx::raw_sql(AssertSqlSafe(format!(
        "UPDATE cliente SET cumple_dia = 1, cumple_mes = 1, cumple_en = now()
         WHERE id = (SELECT cliente_id FROM cita WHERE id = '{con_fecha}')"
    )))
    .execute(&admin)
    .await
    .unwrap();
    let repo = publico(&opciones).await;
    let cuenta = repo.guardar("u1", "Leo", None, "1").await.unwrap();
    for (barberia, cita) in [
        (a.barberia, sin_fecha),
        (b.barberia, sin_cortesia),
        (c.barberia, con_fecha),
    ] {
        assert!(repo.vincular("u1", cuenta.id, barberia, cita).await.unwrap());
    }

    assert_eq!(repo.cumple("u1").await.unwrap(), None);
    repo.guardar_cumple("u1", Some((24, 3)), "2").await.unwrap();
    assert_eq!(repo.cumple("u1").await.unwrap(), Some((24, 3)));
    // Otra cuenta, sin citas, no toca nada.
    repo.guardar("u2", "Ana", None, "1").await.unwrap();
    repo.guardar_cumple("u2", Some((5, 5)), "2").await.unwrap();
    for barberia in [a.barberia, b.barberia, c.barberia] {
        repo.copiar_cumple("u2", barberia).await.unwrap();
    }
    assert_eq!(ficha(&admin, sin_fecha).await, (None, None));

    for barberia in [a.barberia, b.barberia, c.barberia] {
        repo.copiar_cumple("u1", barberia).await.unwrap();
    }
    assert_eq!(ficha(&admin, sin_fecha).await, (Some(24), Some(3)));
    assert_eq!(ficha(&admin, ajena).await, (None, None));
    assert_eq!(ficha(&admin, sin_cortesia).await, (None, None));
    assert_eq!(ficha(&admin, con_fecha).await, (Some(1), Some(1)));
    // La regla de los 7 días cuenta desde que se anotó en la cuenta.
    let misma: bool = valor(
        &admin,
        format!(
            "SELECT cl.cumple_en = cu.cumple_en
             FROM cita c JOIN cliente cl ON cl.id = c.cliente_id
             CROSS JOIN cuenta_cliente cu
             WHERE c.id = '{sin_fecha}' AND cu.firebase_uid = 'u1'"
        ),
    )
    .await;
    assert!(misma);

    // Cambiarla o borrarla no toca la ficha.
    repo.guardar_cumple("u1", Some((25, 3)), "2").await.unwrap();
    repo.copiar_cumple("u1", a.barberia).await.unwrap();
    repo.guardar_cumple("u1", None, "2").await.unwrap();
    repo.copiar_cumple("u1", a.barberia).await.unwrap();
    assert_eq!(repo.cumple("u1").await.unwrap(), None);
    assert_eq!(ficha(&admin, sin_fecha).await, (Some(24), Some(3)));
}
```

- [ ] **Step 2: Ver que falla.** `cargo test -p infrastructure --test cuentas` → no compila:
  `no method named cumple`.

- [ ] **Step 3: Migración** `0033_cumple_de_cuenta.sql`:

```sql
-- El cumpleaños desde la cuenta del cliente (spec 25).
ALTER TABLE cuenta_cliente
  ADD COLUMN cumple_dia smallint,
  ADD COLUMN cumple_mes smallint,
  ADD COLUMN cumple_en timestamptz,
  ADD CONSTRAINT cuenta_cumple CHECK (
    num_nonnulls(cumple_dia, cumple_mes, cumple_en) IN (0, 3)
    AND (cumple_dia IS NULL OR (cumple_mes BETWEEN 1 AND 12 AND cumple_dia BETWEEN 1 AND
      (ARRAY[31,29,31,30,31,30,31,31,30,31,30,31])[cumple_mes])));
GRANT UPDATE (cumple_dia, cumple_mes, cumple_en) ON cuenta_cliente TO parce_publico;

-- A las fichas de las citas guardadas en la cuenta de la sesión, en la barbería del contexto.
-- Nunca reemplaza una fecha.
CREATE FUNCTION copiar_cumple_cuenta()
RETURNS void LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  UPDATE cliente cl SET cumple_dia = cu.cumple_dia, cumple_mes = cu.cumple_mes,
    cumple_en = cu.cumple_en
  FROM cuenta_cliente cu
  JOIN cuenta_cita cc ON cc.cuenta_id = cu.id
  JOIN cita c ON c.id = cc.cita_id AND c.anonimizada_en IS NULL
  JOIN programa_fidelidad f ON f.barberia_id = c.barberia_id AND f.cumple_activo
  WHERE cu.firebase_uid = ctx_uid() AND cu.cumple_dia IS NOT NULL
    AND c.barberia_id = ctx_barberia()
    AND cl.id = c.cliente_id AND cl.barberia_id = ctx_barberia()
    AND cl.cumple_dia IS NULL;
$$;
REVOKE ALL ON FUNCTION copiar_cumple_cuenta() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION copiar_cumple_cuenta() TO parce_publico;
```

Aplicarla a la base local: `sqlx migrate run`.

- [ ] **Step 4: Puerto.** En el trait `RepositorioCuentas`, tras `quitar_foto`:

```rust
    /// El cumpleaños anotado en la cuenta: (día, mes).
    async fn cumple(&self, uid: &str) -> Result<Option<(u8, u8)>, ErrorRepositorio>;

    /// `None` lo borra. La misma fecha conserva cuándo se anotó.
    async fn guardar_cumple(
        &self,
        uid: &str,
        cumple: Option<(u8, u8)>,
        version: &str,
    ) -> Result<(), ErrorRepositorio>;

    /// A las fichas sin fecha de las citas guardadas en esa barbería, si da cortesía.
    async fn copiar_cumple(&self, uid: &str, barberia: Uuid) -> Result<(), ErrorRepositorio>;
```

- [ ] **Step 5: PostgreSQL.** En `impl RepositorioCuentas for RepositorioPublico`:

```rust
    async fn cumple(&self, uid: &str) -> Result<Option<(u8, u8)>, ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        let fila = sqlx::query!("SELECT cumple_dia, cumple_mes FROM cuenta_cliente")
            .fetch_optional(&mut *tx)
            .await
            .map_err(fallo)?;
        Ok(fila.and_then(|f| {
            Some((
                u8::try_from(f.cumple_dia?).ok()?,
                u8::try_from(f.cumple_mes?).ok()?,
            ))
        }))
    }

    async fn guardar_cumple(
        &self,
        uid: &str,
        cumple: Option<(u8, u8)>,
        version: &str,
    ) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        sqlx::query!(
            "UPDATE cuenta_cliente SET cumple_dia = $1, cumple_mes = $2,
               cumple_en = CASE
                 WHEN $1::smallint IS NULL THEN NULL
                 WHEN cumple_dia = $1 AND cumple_mes = $2 THEN cumple_en
                 ELSE now() END,
               politica_version = $3, aceptada_en = now()",
            cumple.map(|(dia, _)| i16::from(dia)),
            cumple.map(|(_, mes)| i16::from(mes)),
            version
        )
        .execute(&mut *tx)
        .await
        .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }

    async fn copiar_cumple(&self, uid: &str, barberia: Uuid) -> Result<(), ErrorRepositorio> {
        let mut tx = self.abrir_cuenta(uid).await?;
        fijar(&mut tx, "app.barberia_id", &barberia.to_string()).await?;
        sqlx::query!(r#"SELECT copiar_cumple_cuenta()::text AS "hecho""#)
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
        tx.commit().await.map_err(fallo)
    }
```

- [ ] **Step 6: Repositorio falso** de `application/tests/cuentas.rs`: campos nuevos en
  `RepoCuentas` (que deriva `Default`) y sus métodos.

```rust
    cumple: Mutex<BTreeMap<String, (u8, u8)>>,
    /// (uid, barbería) en el orden en que se pidió copiar.
    copias: Mutex<Vec<(String, Uuid)>>,
```

```rust
    async fn cumple(&self, uid: &str) -> Result<Option<(u8, u8)>, ErrorRepositorio> {
        Ok(self.cumple.lock().unwrap().get(uid).copied())
    }
    async fn guardar_cumple(
        &self,
        uid: &str,
        cumple: Option<(u8, u8)>,
        version: &str,
    ) -> Result<(), ErrorRepositorio> {
        *self.version.lock().unwrap() = version.into();
        let mut todos = self.cumple.lock().unwrap();
        match cumple {
            Some(fecha) => todos.insert(uid.into(), fecha),
            None => todos.remove(uid),
        };
        Ok(())
    }
    async fn copiar_cumple(&self, uid: &str, barberia: Uuid) -> Result<(), ErrorRepositorio> {
        self.copias.lock().unwrap().push((uid.into(), barberia));
        Ok(())
    }
```

- [ ] **Step 7:** `cargo test -p infrastructure --test cuentas` y
  `cargo test -p application --test cuentas` → pasan.

- [ ] **Step 8: Commit** `feat: guardar el cumpleaños en la cuenta y copiarlo a las fichas`.

---

### Task 2: Casos de uso y rutas

**Files:**
- Modify: `backend/crates/application/src/enlace.rs` (junto a `avance`)
- Modify: `backend/crates/application/src/cuentas.rs`, `src/lib.rs`
- Modify: `backend/crates/api/src/cuentas.rs`, `src/openapi.rs`, `src/fidelidad.rs`
- Modify: `backend/openapi.json`, `web/src/api/esquema.d.ts`, `web/src/api/tipos.ts` (generados y un alias)
- Test: `backend/crates/application/tests/cuentas.rs`, `backend/crates/api/tests/cuentas.rs`

**Interfaces:**
- Consumes: los tres métodos de la Task 1.
- Produces:
  - `Enlaces::cortesia(barberia) -> Result<Option<Cortesia>, ErrorAcceso>`
  - `Cuentas::cumple(token) -> Result<MiCumple, ErrorAcceso>`
  - `Cuentas::cambiar_cumple(token, Option<(u8, u8)>) -> Result<(), ErrorAcceso>`
  - `GET /v1/mi/cumple` → `{ cumple: {dia, mes} | null, barberias: [{nombre, descuento, texto}] }`
  - `PUT /v1/mi/cumple` con `{ cumple: {dia, mes} | null }` → 204
  - En la web, el tipo `MiCumple`.

- [ ] **Step 1: Pruebas que fallan.** En `application/tests/cuentas.rs`:

```rust
#[tokio::test]
async fn el_cumple_se_valida_y_se_copia_al_guardarlo_y_al_guardar_una_cita() {
    let (casos, repo, citas, _) = casos();
    citas.poner(1, 7, cita("2026-12-30", 900, EstadoCita::Confirmada));
    citas.poner(2, 8, cita("2026-12-31", 900, EstadoCita::Confirmada));
    con_cuenta(&casos, "u1").await;
    casos.guardar_cita("u1", "1-7").await.unwrap();
    repo.copias.lock().unwrap().clear();

    assert!(matches!(
        casos.cambiar_cumple("u1", Some((31, 2))).await,
        Err(ErrorAcceso::DatoNoValido("cumple"))
    ));
    casos.cambiar_cumple("u1", Some((24, 3))).await.unwrap();
    assert_eq!(casos.cumple("u1").await.unwrap().cumple, Some((24, 3)));
    let una = ("u1".to_string(), Uuid::from_u128(1));
    assert_eq!(*repo.copias.lock().unwrap(), [una.clone()]);

    casos.guardar_cita("u1", "2-8").await.unwrap();
    let otra = ("u1".to_string(), Uuid::from_u128(2));
    assert_eq!(*repo.copias.lock().unwrap(), [una, otra]);
    // Sin fidelidad conectada no hay cortesías que mostrar.
    assert!(casos.cumple("u1").await.unwrap().barberias.is_empty());
}
```

En `api/tests/cuentas.rs`: en `preparar`, añadir `.con_fidelidad(publico.clone())` a `enlaces`;
añadir `(Method::GET, "/mi/cumple", None)` a la lista de `sin_sesion_no_hay_cuenta`, y:

```rust
#[sqlx::test(migrations = "../../migrations")]
async fn el_cumple_llega_a_la_ficha_de_quien_guarda_su_cita(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones).await;
    crear_cuenta(&p, "u1").await;
    let codigo = reservar(&p).await;
    assert_eq!(guardar(&p, "u1", &codigo).await.0, StatusCode::NO_CONTENT);
    let (_, sin) = pedir(&p, Method::GET, "/mi/cumple", Some("u1"), None, None).await;
    assert_eq!(sin, json!({"cumple": null, "barberias": []}));

    sqlx::raw_sql(
        "INSERT INTO programa_fidelidad (barberia_id, cumple_activo, cumple_texto)
         SELECT id, true, 'Una bebida' FROM barberia",
    )
    .execute(&p.dueno)
    .await
    .unwrap();
    let datos = json!({"cumple": {"dia": 24, "mes": 3}});
    let (estado, cuerpo) =
        pedir(&p, Method::PUT, "/mi/cumple", Some("u1"), None, Some(datos)).await;
    assert_eq!(estado, StatusCode::NO_CONTENT, "{cuerpo}");
    let (_, con) = pedir(&p, Method::GET, "/mi/cumple", Some("u1"), None, None).await;
    assert_eq!(
        con,
        json!({"cumple": {"dia": 24, "mes": 3},
            "barberias": [{"nombre": "el-corte", "descuento": null, "texto": "Una bebida"}]})
    );
    let dia: Option<i16> = sqlx::query_scalar("SELECT cumple_dia FROM cliente")
        .fetch_one(&p.dueno)
        .await
        .unwrap();
    assert_eq!(dia, Some(24));
}
```

- [ ] **Step 2:** `cargo test -p application --test cuentas` → no compila (`cambiar_cumple`).

- [ ] **Step 3: `Enlaces::cortesia`**, junto a `avance` (importar `domain::Cortesia`):

```rust
    /// La cortesía de cumpleaños de la barbería, si la da.
    pub async fn cortesia(&self, barberia: Uuid) -> Result<Option<Cortesia>, ErrorAcceso> {
        match &self.fidelidad {
            Some(f) => Ok(f.cortesia(barberia).await?),
            None => Ok(None),
        }
    }
```

- [ ] **Step 4: Casos de uso** en `application/src/cuentas.rs` (importar `domain::{Cortesia,
  cumple_valido}`; exportar `MiCumple` en `lib.rs`):

```rust
/// El cumpleaños de la cuenta y las barberías suyas que lo celebran (spec 25).
pub struct MiCumple {
    pub cumple: Option<(u8, u8)>,
    /// (nombre, lo que regala).
    pub barberias: Vec<(String, Cortesia)>,
}
```

```rust
    pub async fn cumple(&self, token: &str) -> Result<MiCumple, ErrorAcceso> {
        let uid = self.uid(token).await?;
        self.propia(&uid).await?;
        let mut barberias = Vec::new();
        for (barberia, ids) in self.por_barberia(&uid).await? {
            let Some(cortesia) = self.enlaces.cortesia(barberia).await? else {
                continue;
            };
            let vistas = self.enlaces.vistas(barberia, &ids).await?;
            if let Some((_, v)) = vistas.first() {
                barberias.push((v.cita.barberia.clone(), cortesia));
            }
        }
        barberias.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(MiCumple {
            cumple: self.repositorio.cumple(&uid).await?,
            barberias,
        })
    }

    pub async fn cambiar_cumple(
        &self,
        token: &str,
        cumple: Option<(u8, u8)>,
    ) -> Result<(), ErrorAcceso> {
        let uid = self.uid(token).await?;
        self.propia(&uid).await?;
        if cumple.is_some_and(|(dia, mes)| !cumple_valido(dia, mes)) {
            return Err(ErrorAcceso::DatoNoValido("cumple"));
        }
        self.repositorio
            .guardar_cumple(&uid, cumple, AUTORIZACION_VERSION)
            .await?;
        for barberia in self.por_barberia(&uid).await?.into_keys() {
            self.repositorio.copiar_cumple(&uid, barberia).await?;
        }
        Ok(())
    }
```

En `guardar_cita`, reemplazar el `if`/`else` final:

```rust
        if !self
            .repositorio
            .vincular(&uid, cuenta.id, barberia, cita)
            .await?
        {
            return Err(ErrorAcceso::CitaDeOtraCuenta);
        }
        // Si anotó su cumpleaños, llega también a la ficha de esta cita.
        Ok(self.repositorio.copiar_cumple(&uid, barberia).await?)
```

- [ ] **Step 5: Rutas.** En `api/src/fidelidad.rs`, `CortesiaDato` pasa a `pub struct` con campos
  `pub(crate)`. En `api/src/cuentas.rs`:

```rust
        .route("/v1/mi/cumple", get(cumple).put(cambiar_cumple))
```

```rust
#[derive(Serialize, ToSchema)]
pub struct BarberiaCumple {
    nombre: String,
    #[serde(flatten)]
    regalo: CortesiaDato,
}

#[derive(Serialize, ToSchema)]
pub struct MiCumpleRespuesta {
    cumple: Option<CumpleDato>,
    /// Las suyas que dan cortesía de cumpleaños.
    barberias: Vec<BarberiaCumple>,
}

#[derive(Deserialize, ToSchema)]
pub struct MiCumplePeticion {
    /// `null` lo borra.
    cumple: Option<CumpleDato>,
}

#[utoipa::path(get, path = "/v1/mi/cumple",
    responses((status = 200, body = MiCumpleRespuesta)))]
pub async fn cumple(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
) -> Result<Json<MiCumpleRespuesta>, ErrorApi> {
    r.contar(&r.consultas, &cabeceras, &extensiones)?;
    let mio = r.casos.cumple(&token).await?;
    Ok(Json(MiCumpleRespuesta {
        cumple: mio.cumple.map(|(dia, mes)| CumpleDato { dia, mes }),
        barberias: mio
            .barberias
            .into_iter()
            .map(|(nombre, regalo)| BarberiaCumple {
                nombre,
                regalo: regalo.into(),
            })
            .collect(),
    }))
}

#[utoipa::path(put, path = "/v1/mi/cumple", request_body = MiCumplePeticion,
    responses((status = 204)))]
pub async fn cambiar_cumple(
    State(r): Estado,
    cabeceras: HeaderMap,
    extensiones: Extensions,
    Token(token): Token,
    Cuerpo(c): Cuerpo<MiCumplePeticion>,
) -> Result<StatusCode, ErrorApi> {
    r.contar(&r.cambios, &cabeceras, &extensiones)?;
    let cumple = c.cumple.map(|c| (c.dia, c.mes));
    r.casos.cambiar_cumple(&token, cumple).await?;
    Ok(StatusCode::NO_CONTENT)
}
```

En `openapi.rs`, junto a las demás: `cuentas::cumple,` y `cuentas::cambiar_cumple,`.

- [ ] **Step 6: Contrato.** `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato`;
  en `web/`, `npm run api:tipos`; en `web/src/api/tipos.ts`:

```ts
export type MiCumple = Esquemas['MiCumpleRespuesta'];
```

- [ ] **Step 7:** `cargo test -p application -p api` → pasa.

- [ ] **Step 8: Commit** `feat: rutas del cumpleaños en la cuenta del cliente`.

---

### Task 3: El campo en «Mi cuenta»

**Files:**
- Create: `web/src/features/mi/MiCumple.tsx`
- Modify: `web/src/features/mi/MiPerfil.tsx` (`MiCuenta`)
- Modify: `web/e2e/datos.ts` (junto a `/v1/mi/cuenta`)
- Test: `web/src/features/mi/MiPerfil.test.tsx`

**Interfaces:**
- Consumes: `MiCumple` de `api/tipos`, `CampoCumple`, `cortesiaEnPalabras`.
- Produces: `<MiCumple />`, sin propiedades.

- [ ] **Step 1: Pruebas que fallan**, dentro del `describe` de `MiPerfil.test.tsx`:

```tsx
  const perfilCon = (cumple: unknown) =>
    apiFalsa({
      'GET /v1/mi/cuenta': CUENTA,
      'GET /v1/mi/barberias': [200, []],
      'GET /v1/mi/citas?pagina=0': citas(),
      'GET /v1/mi/cumple': [200, cumple],
      'PUT /v1/mi/cumple': [204, null],
    });

  it('sin barberías con cortesía no pide el cumpleaños', async () => {
    const fetch = perfilCon({ cumple: null, barberias: [] });
    montar('/mi', authFalsa(LEO));
    await screen.findByRole('heading', { name: 'Mi cuenta' });
    await waitFor(() =>
      expect(fetch).toHaveBeenCalledWith('/v1/mi/cumple', expect.anything()),
    );
    expect(screen.queryByText('Tu cumpleaños')).toBeNull();
  });

  it('dice quién regala qué y guarda el día y el mes', async () => {
    const fetch = perfilCon({
      cumple: null,
      barberias: [{ nombre: 'El Corte', descuento: null, texto: 'Una bebida' }],
    });
    montar('/mi', authFalsa(LEO));
    const grupo = await screen.findByRole('group', { name: 'Tu cumpleaños' });
    expect(grupo.textContent).toContain('El Corte: Una bebida');
    expect(grupo.textContent).toContain('al menos 7 días antes');
    expect(grupo.textContent).toContain('vale la de ella');
    fireEvent.change(within(grupo).getByLabelText('Día'), { target: { value: '24' } });
    fireEvent.change(within(grupo).getByLabelText('Mes'), { target: { value: '3' } });
    fireEvent.click(within(grupo).getByRole('button', { name: 'Guardar cumpleaños' }));
    expect(await screen.findByText('Cumpleaños guardado.')).toBeTruthy();
    const envio = fetch.mock.calls.find(([, o]) => o?.method === 'PUT');
    expect(JSON.parse(String(envio?.[1]?.body))).toEqual({ cumple: { dia: 24, mes: 3 } });
  });
```

- [ ] **Step 2:** `npx vitest run src/features/mi/MiPerfil.test.tsx` → falla la segunda.

- [ ] **Step 3: `MiCumple.tsx`:**

```tsx
import { useState, type FormEvent } from 'react';
import { pedir } from '../../api/cliente';
import type { MiCumple as Datos } from '../../api/tipos';
import { useSesion } from '../../sesion/contexto';
import { CampoCumple, type Cumple } from '../fidelidad/CampoCumple';
import { cortesiaEnPalabras } from '../fidelidad/textos';
import { NO_SE_PUDO } from './CrearPerfil';
import { useMio } from './useMio';

/** El cumpleaños, solo si alguna de sus barberías lo celebra (spec 25). */
export function MiCumple() {
  const [datos] = useMio<Datos>('/mi/cumple');
  // Es opcional: si no carga, el resto del perfil sigue igual.
  if (datos.estado !== 'listo' || datos.datos.barberias.length === 0) return null;
  return <Formulario datos={datos.datos} />;
}

function Formulario({ datos }: { datos: Datos }) {
  const { auth } = useSesion();
  const [cumple, setCumple] = useState<Cumple | null>(datos.cumple ?? null);
  const [mensaje, setMensaje] = useState('');

  async function guardar(evento: FormEvent) {
    evento.preventDefault();
    setMensaje('');
    if (cumple && !(cumple.dia && cumple.mes)) {
      setMensaje('Elige el día y el mes, o deja los dos sin elegir.');
      return;
    }
    try {
      await pedir('/mi/cumple', await auth.token(), { metodo: 'PUT', cuerpo: { cumple } });
      setMensaje(cumple ? 'Cumpleaños guardado.' : 'Cumpleaños borrado de tu cuenta.');
    } catch {
      setMensaje(NO_SE_PUDO);
    }
  }

  return (
    <form onSubmit={(e) => void guardar(e)}>
      <fieldset className="min-w-0 space-y-3">
        <legend className="font-bold">Tu cumpleaños</legend>
        <ul className="text-sm break-words">
          {datos.barberias.map((b, i) => (
            <li key={i}>
              {b.nombre}: {cortesiaEnPalabras(b)}
            </li>
          ))}
        </ul>
        <p className="text-sm text-suave">
          Es opcional y sin el año. Anótalo al menos 7 días antes. Si una barbería ya tenía una
          fecha, vale la de ella y solo su equipo la corrige.
        </p>
        <CampoCumple valor={cumple} cambiar={setCumple} />
        <button type="submit" className="boton w-full">
          Guardar cumpleaños
        </button>
        <p role="status" className="empty:hidden">
          {mensaje}
        </p>
      </fieldset>
    </form>
  );
}
```

- [ ] **Step 4:** en `MiPerfil.tsx`, importar `{ MiCumple } from './MiCumple'` y poner
  `<MiCumple />` después del `<p role="status">` de `MiCuenta`, antes del botón «Salir».

- [ ] **Step 5:** en `web/e2e/datos.ts`, junto a `'/v1/mi/cuenta'`:

```ts
          '/v1/mi/cumple': {
            cumple: { dia: 30, mes: 9 },
            barberias: [
              { nombre: NOMBRE, descuento: 100, texto: null },
              { nombre: NOMBRE, descuento: null, texto: 'x'.repeat(80) },
            ],
          },
```

`/mi` ya está en `e2e/pantallas.spec.ts`, así que la pantalla queda vigilada con el campo visible.

- [ ] **Step 6:** `npm run lint`, `npm test`, `npm run build`,
  `npx playwright test e2e/pantallas.spec.ts` → todo pasa.

- [ ] **Step 7: Commit** `feat: anotar el cumpleaños desde «Mi cuenta»`.

---

### Task 4: Privacidad, pendientes y publicación

**Files:**
- Modify: `web/src/features/reserva/Privacidad.tsx`, `Privacidad.test.tsx`
- Modify: `backend/crates/application/src/reservas.rs` (`AUTORIZACION_VERSION`)
- Modify: `docs/superpowers/pendientes.md`

- [ ] **Step 1:** en `Privacidad.test.tsx`, esperar `Versión 2027-01-01` y añadir
  `expect(texto).toContain('cumpleaños en tu cuenta');`. `npx vitest run
  src/features/reserva/Privacidad.test.tsx` → falla.

- [ ] **Step 2:** `Privacidad.tsx`: `VERSION = '2027-01-01'`, «Rige desde el 1 de enero de 2027»,
  y en «De tu cuenta de cliente», antes de «Puedes eliminar la cuenta desde tu perfil»:

> Si anotas tu cumpleaños en tu cuenta (día y mes, sin el año), se guarda allí y se copia a tu
> ficha en tus barberías que dan cortesía de cumpleaños; al eliminar la cuenta se borra de ella y
> las fichas conservan la suya.

  La frase debe contener «cumpleaños en tu cuenta». `reservas.rs`:
  `AUTORIZACION_VERSION = "2027-01-01"`.

- [ ] **Step 3: Pendientes.** Añadir, dentro de la tabla de arriba:

```
| Probar en celular el cumpleaños en «Mi cuenta» | Spec 25: guardar, cambiar, borrar y comprobar la ficha desde el dueño |
```

- [ ] **Step 4: Comprobación completa** (CLAUDE.md): en `backend/` `cargo fmt --all -- --check`,
  `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`; en `web/`
  `npm run lint`, `npm test`, `npm run build`, `npx playwright test e2e/pantallas.spec.ts`.

- [ ] **Step 5: Commit** `feat: la política informa el cumpleaños en la cuenta` y
  `docs: pendientes del spec 25`.

- [ ] **Step 6:** `git push -u origin feature/cumpleanos-en-mi` y abrir el PR hacia `develop` con
  Chrome, sin línea de firma. No fusionar.
