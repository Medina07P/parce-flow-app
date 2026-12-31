# Inasistencias visibles (spec 21, tanda 1): plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** El equipo ve cuántas veces ha faltado un cliente, en la agenda, en las solicitudes, en la hoja de la cita y al agendar.

**Architecture:** Dos funciones `SECURITY DEFINER` cuentan las faltas de la barbería de la sesión y devuelven solo el número, porque las políticas de `cita` no dejan que un barbero vea las citas de otro. La agenda suma `inasistencias` a cada cita y una ruta nueva consulta por celular. La web lo muestra como badge y como aviso bajo el campo del celular.

**Tech Stack:** Rust (axum, sqlx, utoipa), PostgreSQL, React, TypeScript, Vitest, Tailwind, lucide-react.

**Spec:** `docs/superpowers/specs/2026-12-31-21-cambios-cliente-design.md` §2.

## Global Constraints

- El cliente no ve nada de esto ni cambia su forma de reservar.
- Se cuentan todas las citas en `no_asistio` de ese cliente en esa barbería; deshacer la marca la descuenta.
- El barbero recibe únicamente el número: ni fechas, ni barberos, ni nombre.
- La consulta por celular exige el permiso de agendar. Celular desconocido y cliente sin faltas responden cero.
- El celular nunca va en la URL.
- En la interfaz, iconos SVG y badges; sin emojis.
- Commits locales, sin push. Terminan con `Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>`.
- No incluir en los commits `.gitignore` ni `backend/.sqlx/` (cambios previos ajenos).
- La base local está en el puerto 5433. El equipo anda corto de memoria: compilar con `CARGO_BUILD_JOBS=2`.

---

### Task 1: La API cuenta las faltas

**Files:**
- Create: `backend/migrations/0022_inasistencias.sql`
- Modify: `backend/crates/application/src/puertos_agenda.rs` (`CitaAgenda`, `RepositorioAgenda`)
- Modify: `backend/crates/application/src/agendar.rs`
- Modify: `backend/crates/infrastructure/src/postgres/agenda.rs`
- Modify: `backend/crates/api/src/agenda.rs`, `backend/crates/api/src/lib.rs` (junto a la línea 67), `backend/crates/api/src/openapi.rs` (lista `paths`)
- Modify: `backend/openapi.json` (generado)
- Test: `backend/crates/application/tests/agenda.rs`, `backend/crates/api/tests/agenda.rs`, `backend/crates/api/tests/rutas.rs`

**Interfaces:**
- Produces: `CitaAgendaRespuesta.inasistencias: u32`; `POST /v1/barberias/{id}/clientes/inasistencias` con `{"celular": string}` → `{"inasistencias": number}` (esquemas `FaltasPeticion` y `FaltasRespuesta`).

- [ ] **Step 1: Escribir las pruebas que fallan**

En `application/tests/agenda.rs`: agregar `inasistencias: 0,` al final de `cita()`; en `struct Repo` el campo `consultados: Mutex<Vec<String>>,`; en su `Default`, `consultados: Mutex::default(),`; en `impl RepositorioAgenda for Repo`:

```rust
    async fn faltas_de_celular(&self, _: &Miembro, celular: &str) -> Result<u32, ErrorRepositorio> {
        self.consultados.lock().unwrap().push(celular.to_owned());
        Ok(2)
    }
```

y la prueba:

```rust
#[tokio::test]
async fn las_faltas_por_celular_piden_poder_agendar() {
    let (agenda, _) = casos(Rol::Barbero, con(CONFIRMAR));
    let sin = agenda.faltas("t", B, "300 000 0000").await;
    assert!(matches!(sin, Err(ErrorAcceso::SinPermiso)));

    let permisos = PermisosBarbero {
        confirmar: false,
        ver_celular: false,
        agendar: true,
    };
    let (agenda, repo) = casos(Rol::Barbero, con(permisos));
    assert_eq!(agenda.faltas("t", B, "300 000 0000").await.unwrap(), 2);
    assert_eq!(repo.consultados.lock().unwrap().as_slice(), ["+573000000000"]);
    let malo = agenda.faltas("t", B, "12").await;
    assert!(matches!(malo, Err(ErrorAcceso::DatoNoValido("celular"))));
}
```

Al final de `api/tests/agenda.rs`:

```rust
#[sqlx::test(migrations = "../../migrations")]
async fn las_faltas_se_cuentan_en_la_barberia_y_solo_llega_el_numero(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let p = preparar(opciones.clone()).await;
    let (_, fecha) = con_reserva(&p.app, &p.mia).await;
    let dueno = PgPool::connect_with(opciones).await.unwrap();

    // La falta es con otro barbero: Santiago no ve esa cita.
    let (_, servicios) = ver(&p.app, &format!("{}/servicios", p.mia), ANA).await;
    let servicio = servicios[0]["id"].clone();
    let nico = json!({"nombre": "Nico", "color": 1, "servicios": [servicio], "activo": true,
                      "soy_yo": false});
    let nico = crear(&p.app, &format!("{}/barberos", p.mia), nico).await;
    let alta = json!({"barbero_id": nico["id"], "servicio_id": servicio, "fecha": fecha,
        "hora": "10:00", "fuera_de_horario": true, "nombre": "Camila",
        "celular": "300 000 0000", "autoriza": true});
    let citas = format!("{}/citas", p.mia);
    let (estado, falta) = con_clave(&p.app, &citas, ANA, Uuid::new_v4(), alta).await;
    assert_eq!(estado, StatusCode::OK, "{falta}");
    sqlx::query("UPDATE cita SET estado = 'no_asistio' WHERE id = $1")
        .bind(Uuid::parse_str(falta["id"].as_str().unwrap()).unwrap())
        .execute(&dueno)
        .await
        .unwrap();

    let agenda = format!("{}/agenda?fecha={fecha}", p.mia);
    let (_, suyo) = ver(&p.app, &agenda, SANTI).await;
    assert_eq!(suyo["citas"].as_array().unwrap().len(), 1, "{suyo}");
    assert_eq!(suyo["citas"][0]["inasistencias"], 1);

    let ruta = format!("{}/clientes/inasistencias", p.mia);
    let de = |celular: &str| json!({"celular": celular});
    let (estado, r) = pedir(&p.app, Method::POST, &ruta, ANA, de("300 000 0000")).await;
    assert_eq!((estado, r), (StatusCode::OK, json!({"inasistencias": 1})));
    let (_, r) = pedir(&p.app, Method::POST, &ruta, ANA, de("300 999 9999")).await;
    assert_eq!(r, json!({"inasistencias": 0}));
    let (estado, _) = pedir(&p.app, Method::POST, &ruta, SANTI, de("300 000 0000")).await;
    assert_eq!(estado, StatusCode::FORBIDDEN);
    let (estado, r) = pedir(&p.app, Method::POST, &ruta, ANA, de("12")).await;
    assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r["campo"], "celular");

    // Otra barbería no ve las faltas de esta.
    let de_otra = format!("{}/clientes/inasistencias", p.ajena);
    let (_, r) = pedir(&p.app, Method::POST, &de_otra, LUIS, de("300 000 0000")).await;
    assert_eq!(r, json!({"inasistencias": 0}));
    let (estado, _) = pedir(&p.app, Method::POST, &de_otra, ANA, de("300 000 0000")).await;
    assert_eq!(estado, StatusCode::NOT_FOUND);
}
```

En `api/tests/rutas.rs`, dentro de `agendar_y_mover_exigen_un_token_valido`, agregar al arreglo de casos:

```rust
        (
            Method::POST,
            format!("/v1/barberias/{cero}/clientes/inasistencias"),
            json!({"celular": "3000000000"}),
        ),
```

- [ ] **Step 2: Ver que fallan**

Run (desde `backend/`): `CARGO_BUILD_JOBS=2 cargo test -p application --test agenda`
Expected: FAIL al compilar, «no method named `faltas`».

- [ ] **Step 3: La migración**

`backend/migrations/0022_inasistencias.sql`:

```sql
-- Cuántas veces ha faltado un cliente (spec 21, §2). El barbero no ve las citas de otros,
-- así que el total de la barbería sale de aquí, y solo como número.
CREATE FUNCTION faltas_de(p_cliente uuid) RETURNS integer
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT count(*)::int FROM cita
  WHERE barberia_id = ctx_barberia() AND cliente_id = p_cliente AND estado = 'no_asistio';
$$;

CREATE FUNCTION faltas_de_celular(p_celular text) RETURNS integer
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT count(*)::int FROM cita c
  JOIN cliente cl ON cl.id = c.cliente_id AND cl.barberia_id = c.barberia_id
  WHERE c.barberia_id = ctx_barberia() AND cl.celular = p_celular AND c.estado = 'no_asistio';
$$;

REVOKE ALL ON FUNCTION faltas_de(uuid), faltas_de_celular(text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION faltas_de(uuid), faltas_de_celular(text) TO parce_app;
```

Run: `sqlx migrate run` (usa `DATABASE_URL` de `backend/.env`). Sin esto, `query!` no compila.

- [ ] **Step 4: Puertos y caso de uso**

En `puertos_agenda.rs`, en `CitaAgenda` después de `estrellas`:

```rust
    /// Veces que el cliente no asistió en esta barbería.
    pub inasistencias: u32,
```

y en `trait RepositorioAgenda`:

```rust
    /// Cero si el celular no es de un cliente o nunca ha faltado.
    async fn faltas_de_celular(&self, m: &Miembro, celular: &str) -> Result<u32, ErrorRepositorio>;
```

En `agendar.rs`, dentro de `impl Agenda`, después de `quien_agenda`:

```rust
    /// Para avisar a quien está anotando la cita.
    pub async fn faltas(
        &self,
        token: &str,
        barberia: Uuid,
        celular: &str,
    ) -> Result<u32, ErrorAcceso> {
        let m = self.identidades.miembro(token, barberia).await?;
        self.quien_agenda(&m).await?;
        let celular = leer_celular(celular.trim()).ok_or(ErrorAcceso::DatoNoValido("celular"))?;
        Ok(self.repositorio.faltas_de_celular(&m, &celular).await?)
    }
```

- [ ] **Step 5: Repositorio**

En `infrastructure/src/postgres/agenda.rs`, en el `SELECT` de `leer_citas`, después de `k.estrellas AS "estrellas?"` (con una coma):

```sql
                  faltas_de(c.cliente_id) AS "inasistencias!"
```

al armar `CitaAgenda`, después de `estrellas`:

```rust
                inasistencias: u32::try_from(f.inasistencias)
                    .map_err(|_| ilegible("inasistencias"))?,
```

y en `impl RepositorioAgenda`:

```rust
    async fn faltas_de_celular(
        &self,
        m: &Miembro,
        celular: &str,
    ) -> Result<u32, ErrorRepositorio> {
        let mut tx = abrir(self, m).await?;
        let faltas = sqlx::query_scalar!(r#"SELECT faltas_de_celular($1) AS "faltas!""#, celular)
            .fetch_one(&mut *tx)
            .await
            .map_err(fallo)?;
        u32::try_from(faltas).map_err(|_| ilegible("inasistencias"))
    }
```

- [ ] **Step 6: La ruta**

En `api/src/agenda.rs`: en `CitaAgendaRespuesta`, después de `estrellas`:

```rust
    /// Veces que el cliente no asistió en esta barbería.
    inasistencias: u32,
```

en su `From`, `inasistencias: c.inasistencias,`. Antes de `permisos`:

```rust
#[derive(Deserialize, ToSchema)]
pub struct FaltasPeticion {
    celular: String,
}

#[derive(Serialize, ToSchema)]
pub struct FaltasRespuesta {
    inasistencias: u32,
}

/// Es `POST` para que el celular no quede en los registros de acceso.
#[utoipa::path(post, path = "/v1/barberias/{id}/clientes/inasistencias",
    params(("id" = Uuid, Path)),
    request_body = FaltasPeticion, responses((status = 200, body = FaltasRespuesta)))]
pub async fn faltas(
    State(casos): Casos,
    Token(token): Token,
    Path(id): Path<Uuid>,
    Cuerpo(p): Cuerpo<FaltasPeticion>,
) -> Result<Json<FaltasRespuesta>, ErrorApi> {
    let inasistencias = casos.faltas(&token, id, &p.celular).await?;
    Ok(Json(FaltasRespuesta { inasistencias }))
}
```

En `lib.rs`, antes de `.route("/v1/barberias/{id}/citas", post(agenda::crear))`:

```rust
        .route(
            "/v1/barberias/{id}/clientes/inasistencias",
            post(agenda::faltas),
        )
```

En `openapi.rs`, después de `agenda::mover,` agregar `agenda::faltas,`.

- [ ] **Step 7: Contrato y pruebas**

Run: `ACTUALIZAR_CONTRATO=1 CARGO_BUILD_JOBS=2 cargo test -p api --test contrato`
Run: `CARGO_BUILD_JOBS=2 cargo test --locked`
Run: `cargo fmt --all -- --check && CARGO_BUILD_JOBS=2 cargo clippy --all-targets --locked -- -D warnings`
Expected: todo en verde.

- [ ] **Step 8: Commit**

```bash
git add backend/migrations/0022_inasistencias.sql backend/crates backend/openapi.json
git commit -m "feat: contar las inasistencias de un cliente"
```

---

### Task 2: La badge en la agenda, la hoja y las solicitudes

**Files:**
- Modify: `web/src/api/esquema.d.ts` (generado)
- Modify: `web/src/features/agenda/textos.ts`, `InsigniaCita.tsx`, `Columna.tsx`, `HojaCita.tsx`, `Solicitudes.tsx`, `FormCita.tsx` (solo `porSubir`)
- Modify: `web/src/features/clientes/Ficha.tsx:93`
- Test: `web/src/features/agenda/Columna.test.tsx`

**Interfaces:**
- Consumes: `CitaAgenda.inasistencias: number` (Task 1).
- Produces: `veces(n: number): string` en `textos.ts`; `InsigniaFaltas({ cita, larga? })` en `InsigniaCita.tsx`.

- [ ] **Step 1: Regenerar los tipos**

Run (desde `web/`): `npm run api:tipos`

- [ ] **Step 2: Prueba que falla**

Al final de `Columna.test.tsx`, e importar `{ InsigniaFaltas } from './InsigniaCita'`:

```tsx
test('dice cuántas veces ha faltado, solo mientras la cita sigue en pie', () => {
  const cita = (id: string, nombre: string, extra: Partial<CitaAgenda>) =>
    ({
      id,
      hora: '10:00',
      duracion_min: 30,
      estado: 'confirmada',
      nombre,
      apellido: 'Díaz',
      servicio: 'Corte',
      ...extra,
    }) as CitaAgenda;
  const citas = [
    cita('c1', 'Laura', { inasistencias: 2 }),
    cita('c2', 'Pedro', { inasistencias: 1, estado: 'completada', hora: '11:00' }),
    cita('c3', 'Marta', { inasistencias: 0, hora: '12:00' }),
  ];
  const barbero = { id: 'b1', nombre: 'Santiago', color: 0, turnos: [], permisos: [] };

  render(<Columna barbero={barbero} citas={citas} abrir={() => {}} />);

  const texto = (nombre: RegExp) => screen.getByRole('button', { name: nombre }).textContent;
  expect(texto(/Laura/)).toContain('No asistió 2');
  expect(texto(/Pedro/)).not.toContain('No asistió');
  expect(texto(/Marta/)).not.toContain('No asistió');
});

test('en la hoja la badge dice «veces»', () => {
  render(<InsigniaFaltas larga cita={{ estado: 'reservada', inasistencias: 1 }} />);
  expect(screen.getByText('No asistió 1 vez')).toBeTruthy();
});
```

Run: `npm test -- Columna`
Expected: FAIL, `InsigniaFaltas` no existe.

- [ ] **Step 3: Componente y texto**

En `textos.ts`:

```ts
export const veces = (n: number) => `${n} ${n === 1 ? 'vez' : 'veces'}`;
```

En `InsigniaCita.tsx`, importar `{ veces } from './textos'` y agregar al final:

```tsx
/** Faltas anteriores del cliente. Solo importa mientras la cita sigue en pie. */
export function InsigniaFaltas({
  cita,
  larga,
}: {
  cita: { inasistencias: number; estado: EstadoCita };
  larga?: boolean;
}) {
  // Una copia guardada antes de este dato no lo trae.
  if (!cita.inasistencias || (cita.estado !== 'reservada' && cita.estado !== 'confirmada')) {
    return null;
  }
  const cuantas = larga ? veces(cita.inasistencias) : cita.inasistencias;
  return <Marca texto={`No asistió ${cuantas}`} Icono={EyeOff} color="text-peligro" />;
}
```

- [ ] **Step 4: Ponerla en las tres pantallas**

`Columna.tsx`: importarla y, después de `<InsigniaAsiste cita={cita} />`, `<InsigniaFaltas cita={cita} />`.

`HojaCita.tsx`: importarla y, después de `<InsigniaAsiste cita={cita} />`, `<InsigniaFaltas cita={cita} larga />`.

`Solicitudes.tsx`: importarla de `./InsigniaCita` y, después del `<p className="break-words">…</p>` de cada solicitud:

```tsx
                <InsigniaFaltas cita={cita} larga />
```

`FormCita.tsx`, en el objeto `cita` de `porSubir`, después de `asiste: false,`: `inasistencias: 0,`.

`Ficha.tsx`: importar `{ veces } from '../agenda/textos'` y dejar la línea 93 así:

```tsx
    ['No asistió', inasistencias && veces(inasistencias)],
```

- [ ] **Step 5: Verificar**

Run: `npm test && npm run typecheck && npm run lint`
Expected: todo en verde.

- [ ] **Step 6: Commit**

```bash
git add web/src
git commit -m "feat: mostrar las inasistencias en la agenda"
```

---

### Task 3: El aviso al agendar

**Files:**
- Create: `web/src/features/agenda/useFaltas.ts`
- Modify: `web/src/features/agenda/textos.ts`, `FormCita.tsx`
- Modify: `web/src/api/tipos.ts`
- Modify: `docs/superpowers/specs/2026-12-31-21-cambios-cliente-design.md`, `docs/superpowers/pendientes.md`
- Test: `web/src/features/agenda/FormCita.test.tsx`

**Interfaces:**
- Consumes: la ruta de la Task 1 y `veces` de la Task 2.
- Produces: `celularValido(texto: string): boolean` en `textos.ts`; `useFaltas(barberia: string, celular: string): number`.

- [ ] **Step 1: Prueba que falla**

En `FormCita.test.tsx`, la consulta también es un `POST`: que `enviados` la deje por fuera cambiando su filtro por

```tsx
    .filter(([url, o]) => o?.method === 'POST' && !url.endsWith('/inasistencias'))
```

y agregar al final:

```tsx
test('al completar el celular dice cuántas veces ha faltado', async () => {
  const falsa = api('dueno', {
    'POST /v1/barberias/1/clientes/inasistencias': [200, { inasistencias: 2 }],
  });
  abrir();
  await screen.findByRole('heading', { name: 'Nueva cita' });

  escribir(/Celular/, '300 111');
  expect(falsa.mock.calls.some(([url]) => url.endsWith('/inasistencias'))).toBe(false);
  escribir(/Celular/, '300 111 1111');
  expect(await screen.findByText('Este cliente no asistió 2 veces.')).toBeTruthy();
  escribir(/Celular/, '300 111 111');
  expect(screen.queryByText(/no asistió/)).toBeNull();
});
```

Run: `npm test -- FormCita`
Expected: FAIL, no encuentra el texto.

- [ ] **Step 2: Mover la validación del celular**

Quitar `celularValido` y su comentario de `FormCita.tsx` y ponerla en `textos.ts`:

```ts
/** El mismo criterio del servidor: diez dígitos de Colombia, o `+` y el número completo. */
export const celularValido = (texto: string) =>
  /^(3\d{9}|\+[1-9]\d{7,14})$/.test(texto.replace(/[\s()-]/g, ''));
```

En `FormCita.tsx`, sumarla al import de `./textos`.

- [ ] **Step 3: El hook**

En `api/tipos.ts`, después de `PeticionMover`:

```ts
export type Faltas = Esquemas['FaltasRespuesta'];
```

`web/src/features/agenda/useFaltas.ts`:

```ts
import { useEffect, useState } from 'react';
import { pedir } from '../../api/cliente';
import type { Faltas } from '../../api/tipos';
import { useSesion } from '../../sesion/contexto';
import { celularValido } from './textos';

/** Cuántas veces ha faltado el cliente de ese celular. Sin señal no avisa nada. */
export function useFaltas(barberia: string, celular: string): number {
  const { auth } = useSesion();
  const numero = celular.replace(/[\s()-]/g, '');
  const [visto, setVisto] = useState({ numero: '', faltas: 0 });

  useEffect(() => {
    if (!celularValido(numero)) return;
    let vigente = true;
    auth
      .token()
      .then((token) =>
        pedir<Faltas>(`/barberias/${barberia}/clientes/inasistencias`, token, {
          metodo: 'POST',
          cuerpo: { celular: numero },
          espera: 8000,
        }),
      )
      .then(
        ({ inasistencias }) => {
          if (vigente) setVisto({ numero, faltas: inasistencias });
        },
        // Es solo un aviso: si no llega, se agenda igual.
        () => {},
      );
    return () => {
      vigente = false;
    };
  }, [auth, barberia, numero]);

  return visto.numero === numero ? visto.faltas : 0;
}
```

- [ ] **Step 4: El aviso**

En `FormCita.tsx`: agregar `EyeOff` al import de `lucide-react`, `veces` al de `./textos` e importar `{ useFaltas } from './useFaltas'`. En `Formulario`, junto a los demás hooks:

```tsx
  const faltas = useFaltas(barberia.id, original ? '' : f.celular);
```

Justo después del `<Texto etiqueta="Celular" … />`:

```tsx
            {faltas > 0 && (
              <p role="status" className="-mt-3 flex gap-1.5 text-sm font-bold text-peligro">
                <EyeOff aria-hidden size={16} className="mt-0.5 shrink-0" />
                Este cliente no asistió {veces(faltas)}.
              </p>
            )}
```

La prueba busca el texto completo en un solo nodo: si React lo parte en dos, escribirlo como plantilla: `` {`Este cliente no asistió ${veces(faltas)}.`} ``.

- [ ] **Step 5: Documentos**

En el spec 21 §2, agregar a la tabla la fila:

```markdown
| Solicitudes por confirmar | «No asistió 2 veces», que es donde se decide |
```

En `docs/superpowers/pendientes.md`, en «Antes de producción», agregar (con las columnas de esa tabla): probar a mano las inasistencias con una cuenta de barbero con permiso de agendar. Origen: spec 21, tanda 1.

- [ ] **Step 6: Verificar**

Run (desde `web/`): `npm test && npm run typecheck && npm run lint && npm run build`
Expected: todo en verde.

- [ ] **Step 7: Commit**

```bash
git add web/src docs/superpowers/specs/2026-12-31-21-cambios-cliente-design.md docs/superpowers/pendientes.md
git commit -m "feat: avisar las inasistencias al agendar"
```
