# Liberar el tiempo al terminar antes: plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax.

**Goal:** que «Atendida» y «No asistió» dejen libre para el equipo el tiempo que sobró de la cita.

**Architecture:** se recorta el fin de `cita.periodo`; la restricción `cita_sin_cruce` no cambia. La regla es una función pura en `domain`. La API devuelve `ocupa_min` y la reserva en línea calcula con `duracion_min`.

**Tech Stack:** Rust (Axum, sqlx, PostgreSQL), React, Vitest, Playwright.

Spec: `docs/superpowers/specs/2027-01-01-23-liberar-tiempo-design.md`.

## Global Constraints

- Sin migración. Cada cambio debe funcionar con la versión anterior de la API.
- Fin nuevo: hora del toque redondeada hacia abajo de 5 en 5; mínimo inicio + 5; máximo inicio + duración acordada.
- Duración acordada, precio, caja, comisiones y sellos no cambian.
- En línea la cita sigue ocupando el horario acordado. Ninguna otra cita se mueve.
- Interfaz en español, de tú; iconos SVG o badges, nunca emojis; 360 px y controles de 44 px.
- Commits locales en `feature/liberar-tiempo`, sin push ni PR. No formatear `web/` con Prettier.
- Cada commit termina con `Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>`.

---

### Task 1: Regla en el dominio

**Files:**
- Modify: `backend/crates/domain/src/agendar.rs`
- Modify: `backend/crates/domain/src/lib.rs` (el `pub use agendar::{…}`)

**Interfaces:**
- Produces: `domain::minutos_ocupados(cita: (Fecha, u16), duracion: u16, ahora: (Fecha, u16), hace_min: u32) -> u16`

- [ ] **Step 1: prueba que falla**, en el `mod tests` de `agendar.rs`:

```rust
    #[test]
    fn al_marcar_ocupa_hasta_el_toque_entre_5_minutos_y_lo_acordado() {
        let dia = Fecha::desde_dias(HOY);
        // Cita de 10:00 con 30 minutos acordados.
        let ocupa = |fecha, minuto, hace| minutos_ocupados((dia, 600), 30, (fecha, minuto), hace);
        assert_eq!(ocupa(dia, 617, 0), 15, "10:17 libera desde las 10:15");
        assert_eq!(ocupa(dia, 600, 0), 5, "recién empezada");
        assert_eq!(ocupa(dia, 700, 0), 30, "después del fin");
        assert_eq!(ocupa(dia, 700, 85), 15, "se tocó a las 10:15 y subió tarde");
        assert_eq!(ocupa(dia.mas_dias(1), 300, 0), 30, "al otro día");
        assert_eq!(ocupa(dia.mas_dias(1), 5, 830), 15, "se tocó la víspera a las 10:15");
        assert_eq!(ocupa(dia, 617, u32::MAX), 5, "no desborda");
    }
```

- [ ] **Step 2:** `cargo test -p domain al_marcar` en `backend/`. Esperado: no compila, `minutos_ocupados` no existe.

- [ ] **Step 3: implementación**, en `agendar.rs` después de `en_horario`:

```rust
/// Minutos que la cita ocupa al marcar la asistencia (spec 23, §2). `hace_min` es cuánto hace
/// del toque: sin conexión, el pedido llega después.
pub fn minutos_ocupados(
    cita: (Fecha, u16),
    duracion: u16,
    ahora: (Fecha, u16),
    hace_min: u32,
) -> u16 {
    let absoluto = |(fecha, minuto): (Fecha, u16)| i64::from(fecha.dias()) * 1440 + i64::from(minuto);
    let toque = absoluto(ahora) - i64::from(hace_min);
    let ocupa = toque - toque.rem_euclid(5) - absoluto(cita);
    u16::try_from(ocupa.max(5)).map_or(duracion, |o| o.min(duracion))
}
```

Agregar `minutos_ocupados` al `pub use agendar::{…}` de `lib.rs`.

- [ ] **Step 4:** `cargo test -p domain`. Esperado: pasa.
- [ ] **Step 5:** commit `feat: regla del tiempo que ocupa una cita al marcar la asistencia`.

---

### Task 2: Guardar el fin recortado y devolverlo

**Files:**
- Modify: `backend/crates/application/src/puertos_agenda.rs` (`CitaAgenda`, `OrdenCambio`)
- Modify: `backend/crates/application/src/agenda.rs` (`cambiar`)
- Modify: `backend/crates/infrastructure/src/postgres/agenda.rs` (`leer_citas`, `cambiar_estado`)
- Modify: `backend/crates/api/src/agenda.rs` (`CambioPeticion`, `CitaAgendaRespuesta`, `cambiar_estado`)
- Test: `backend/crates/application/tests/agenda.rs`, `backend/crates/infrastructure/tests/agenda.rs`, `backend/crates/infrastructure/tests/caja.rs`

**Interfaces:**
- Consumes: `domain::minutos_ocupados` (Task 1).
- Produces: `CitaAgenda.ocupa_min: u16`; `OrdenCambio { …, hace_min: u32, ocupa: Option<u16> }` (`None` = duración acordada); petición con `hace_min` opcional; respuesta con `ocupa_min`.

- [ ] **Step 1: pruebas que fallan.**

En `application/tests/agenda.rs`: agregar `ocupa_min: 30,` a la función `cita`; `hace_min: 0, ocupa: None,` a `orden`; al `struct Repo` el campo `ocupa: Mutex<Vec<Option<u16>>>,` con `ocupa: Mutex::default(),` en `Default`; en el mock, `cambiar_estado` recibe `orden: &OrdenCambio` y hace `self.ocupa.lock().unwrap().push(orden.ocupa);`. Prueba nueva:

```rust
#[tokio::test]
async fn al_marcar_la_asistencia_se_libera_lo_que_sobro() {
    // La cita empezó a las 10:45 y son las 11:00.
    let repo = || Repo {
        citas: vec![cita(MIA, MI_FICHA, 645, EstadoCita::Confirmada)],
        ..Repo::default()
    };
    for (hacia, hace_min, esperado) in [
        (EstadoCita::Completada, 0, Some(15)),
        (EstadoCita::NoAsistio, 5, Some(10)),
        (EstadoCita::Cancelada, 0, None),
    ] {
        let (agenda, repo) = casos(Rol::Dueno, repo());
        let marcar = OrdenCambio {
            hace_min,
            ..orden(MIA, EstadoCita::Confirmada, hacia)
        };
        agenda.cambiar("t", B, marcar).await.unwrap();
        assert_eq!(*repo.ocupa.lock().unwrap(), [esperado], "{hacia:?}");
    }
}
```

En `infrastructure/tests/agenda.rs`: `hace_min: 0, ocupa: None,` en `orden`. Lo mismo en el literal de `infrastructure/tests/caja.rs`. Prueba nueva:

```rust
#[sqlx::test(migrations = "../../migrations")]
async fn atendida_libera_el_resto_y_deshacer_lo_recupera(
    _: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = Base::nueva(opciones).await;
    ejecutar(&base.dueno, "UPDATE cita SET estado = 'confirmada'".into()).await;
    // La de Santiago va de 10:00 a 10:30 y termina a las 10:15.
    let atendida = OrdenCambio {
        ocupa: Some(15),
        ..orden(base.cita, EstadoCita::Confirmada, EstadoCita::Completada)
    };
    base.repo.cambiar_estado(&base.ana, &atendida).await.unwrap();
    let cita = base.repo.cita(&base.ana, base.cita).await.unwrap().unwrap();
    assert_eq!((cita.duracion_min, cita.ocupa_min), (30, 15));

    // En el hueco cabe un servicio de 15, no uno que llegue a las 10:35.
    let mut corta = base.nueva_cita(base.ficha, 615, None);
    corta.duracion_min = 15;
    corta.servicios[0].duracion_min = 15;
    let alta = base.repo.agendar(&base.ana, &corta).await.unwrap();
    assert!(matches!(alta, AltaPanel::Creada(_)));

    let deshacer = orden(base.cita, EstadoCita::Completada, EstadoCita::Confirmada);
    assert_eq!(
        base.repo.cambiar_estado(&base.ana, &deshacer).await.unwrap(),
        Resultado::FranjaOcupada
    );
    ejecutar(
        &base.dueno,
        format!("UPDATE cita SET estado = 'cancelada' WHERE id = '{}'", creada(alta)),
    )
    .await;
    assert_eq!(
        base.repo.cambiar_estado(&base.ana, &deshacer).await.unwrap(),
        Resultado::Hecho
    );
    let cita = base.repo.cita(&base.ana, base.cita).await.unwrap().unwrap();
    assert_eq!(cita.ocupa_min, 30);
}
```

- [ ] **Step 2:** `cargo test -p application --test agenda` y `cargo test -p infrastructure --test agenda`. Esperado: no compilan (faltan los campos). Requiere la base local (puerto 5433).

- [ ] **Step 3: implementación.**

`puertos_agenda.rs`, en `CitaAgenda` después de `duracion_min`:

```rust
    /// Lo que ocupa de verdad: menos que la duración si se marcó la asistencia antes del fin.
    pub ocupa_min: u16,
```

y en `OrdenCambio` después de `clave`:

```rust
    /// Cuántos minutos hace del toque; sin conexión llega tarde.
    pub hace_min: u32,
    /// Minutos que queda ocupando; `None`, la duración acordada. Lo pone el caso de uso.
    pub ocupa: Option<u16>,
```

`application/src/agenda.rs`, importar `minutos_ocupados` y, en `cambiar`, justo antes de llamar al repositorio:

```rust
        let marca = matches!(
            orden.hacia,
            EstadoCita::Completada | EstadoCita::NoAsistio
        );
        let ocupa = marca.then(|| {
            minutos_ocupados(
                (cita.fecha, cita.minuto),
                cita.duracion_min,
                (m.hoy, m.minuto),
                orden.hace_min,
            )
        });
        let orden = OrdenCambio { ocupa, ..orden };
```

`postgres/agenda.rs`, en el `SELECT` de `leer_citas` después de `c.duracion_min,`:

```sql
                  (extract(epoch FROM upper(c.periodo) - lower(c.periodo)) / 60)::int
                    AS "ocupa!",
```

en el `CitaAgenda { … }`: `ocupa_min: minuto(f.ocupa)?,` y el `UPDATE` de `cambiar_estado`:

```rust
        let cambio = sqlx::query!(
            "UPDATE cita SET estado = $4, cancelada_por = $5,
                 periodo = tstzrange(lower(periodo),
                   lower(periodo) + make_interval(mins => coalesce($6::int, duracion_min::int)))
             WHERE barberia_id = $1 AND id = $2 AND estado = $3",
            m.barberia_id,
            orden.cita,
            orden.visto.codigo(),
            orden.hacia.codigo(),
            quien,
            orden.ocupa.map(i32::from)
        )
```

`api/src/agenda.rs`: en `CambioPeticion`

```rust
    /// Cuántos minutos hace del toque, si el pedido esperó sin conexión.
    #[serde(default)]
    hace_min: u32,
```

en el `OrdenCambio` de `cambiar_estado`: `hace_min: p.hace_min, ocupa: None,`; en `CitaAgendaRespuesta` después de `duracion_min`:

```rust
    /// Lo que ocupa de verdad en la agenda.
    ocupa_min: u16,
```

y en el `From`: `ocupa_min: c.ocupa_min,`.

- [ ] **Step 4:** `ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato` en `backend/`, `npm run api:tipos` en `web/`, y `cargo test --locked`. Esperado: todo pasa.
- [ ] **Step 5:** commit `feat: al marcar la asistencia la cita deja libre lo que sobró`.

---

### Task 3: La reserva en línea conserva el horario acordado

**Files:**
- Modify: `backend/crates/infrastructure/src/postgres/publico.rs` (`ocupacion`)
- Test: `backend/crates/infrastructure/tests/reservas.rs`

- [ ] **Step 1: prueba que falla:**

```rust
#[sqlx::test(migrations = "../../migrations")]
async fn en_linea_una_atendida_antes_sigue_ocupando_lo_acordado(
    _grupo: PgPoolOptions,
    opciones: PgConnectOptions,
) {
    let base = Base::nueva(opciones).await;
    base.crear(&base.cita(600, "+573000000001")).await;
    for estado in ["completada", "no_asistio"] {
        ejecutar(
            &base.dueno,
            format!(
                "UPDATE cita SET estado = '{estado}',
                     periodo = tstzrange(lower(periodo), lower(periodo) + interval '15 minutes')"
            ),
        )
        .await;
        assert_eq!(base.ocupacion().await.ocupados, [(600, 630)], "{estado}");
    }
}
```

- [ ] **Step 2:** `cargo test -p infrastructure --test reservas en_linea_una`. Esperado: falla con `[(600, 615)]`.
- [ ] **Step 3:** en la consulta de `ocupacion`, cambiar la expresión de `"hasta!"` por:

```sql
                      least(1440, extract(epoch FROM
                        (CASE WHEN estado IN ('completada', 'no_asistio')
                              THEN lower(periodo) + make_interval(mins => duracion_min::int)
                              ELSE upper(periodo) END
                         AT TIME ZONE $4) - $3::text::date::timestamp) / 60)::int
                        AS "hasta!"
```

- [ ] **Step 4:** `cargo fmt --all -- --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`.
- [ ] **Step 5:** commit `feat: la reserva en línea no ofrece el tiempo liberado`.

---

### Task 4: La agenda muestra el fin real y el hueco

**Files:**
- Modify: `web/src/features/agenda/textos.ts`, `agendar.ts`, `Columna.tsx`
- Modify: `web/src/componentes/Mensaje.tsx:83`
- Test: `web/src/features/agenda/textos.test.ts`, `agendar.test.ts`

**Interfaces:**
- Consumes: `CitaAgenda.ocupa_min` (Task 2).
- Produces: `ocupa(cita): number` en `textos.ts`.

- [ ] **Step 1: pruebas que fallan.** En `textos.test.ts`:

```ts
test('lo liberado al terminar antes se muestra desde 10 minutos', () => {
  const atendida = { ...cita('10:00', 30, 'completada'), ocupa_min: 15 };
  // De 10:15 a 10:30 hay un hueco corto, pero salió de terminar antes.
  expect(tramos([atendida, cita('10:30', 30)])).toEqual([
    [540, 600],
    [615, 630],
    [660, 720],
    [840, 1140],
  ]);
});
```

En `agendar.test.ts`:

```ts
test('el tiempo liberado admite otra cita', () => {
  const citas = [{ ...cita('c1', '10:00', 30, 'completada'), ocupa_min: 15 }];
  expect(problema(santiago, citas, minutos('10:15'), 15)).toBeNull();
  expect(problema(santiago, citas, minutos('10:10'), 15)).not.toBeNull();
});
```

- [ ] **Step 2:** `npx vitest run src/features/agenda/textos.test.ts src/features/agenda/agendar.test.ts`. Esperado: fallan.
- [ ] **Step 3: implementación.** En `textos.ts`:

```ts
/** Lo que salió de terminar antes se muestra aunque sea corto. */
const HUECO_LIBERADO = 10;

/** Lo que la cita ocupa de verdad; una copia guardada antes del dato trae solo la duración. */
export const ocupa = (c: Pick<CitaAgenda, 'duracion_min' | 'ocupa_min'>) =>
  c.ocupa_min ?? c.duracion_min;
```

`huecos` pasa a recibir `Pick<CitaAgenda, 'hora' | 'duracion_min' | 'ocupa_min' | 'estado'>[]` y queda así por dentro:

```ts
    const libres: Hueco[] = [];
    let minimo = HUECO_MINIMO;
    const cortar = (hasta: number) => {
      if (hasta - desde >= minimo) libres.push({ desde, hasta });
    };
    for (const cita of ordenadas) {
      const inicio = minutos(cita.hora);
      const dura = cita.estado === 'cancelada' ? 0 : ocupa(cita);
      if (inicio >= fin || inicio + dura < desde) continue;
      cortar(inicio);
      if (inicio + dura >= desde) {
        const liberada = cita.estado !== 'cancelada' && dura < cita.duracion_min;
        minimo = liberada ? HUECO_LIBERADO : HUECO_MINIMO;
      }
      desde = Math.max(desde, inicio + dura);
    }
    cortar(fin);
    return libres;
```

En `agendar.ts`, importar `ocupa` y usarlo en el cruce (`minutos(c.hora) + ocupa(c)`) y en el mensaje (`reloj(desde + ocupa(cruce))`). En `Columna.tsx`, `const fin = inicio + ocupa(cita);`.

En `Mensaje.tsx`: `franja_ocupada: 'Esa hora ya está ocupada. Mueve primero la otra cita.',` (sirve para reactivar y para deshacer).

- [ ] **Step 4:** `npm run lint` y `npm test` en `web/`. Esperado: pasan. Si un objeto de prueba falla por tipos al compilar, se le agrega `ocupa_min` igual a `duracion_min`.
- [ ] **Step 5:** commit `feat: la agenda muestra el fin real y el hueco liberado`.

---

### Task 5: Sin conexión

**Files:**
- Modify: `web/src/sinConexion/cola.ts`, `web/src/features/agenda/useCambiarCita.ts`
- Test: `web/src/sinConexion/cola.test.ts`

**Interfaces:**
- Consumes: `hace_min` (Task 2), `ocupa` y `minutos` (Task 4).
- Produces: `Pendiente` de tipo `estado` con `tocado?: number` (milisegundos).

- [ ] **Step 1: pruebas que fallan**, en `cola.test.ts`:

```ts
test('lo marcado sin conexión dice cuántos minutos hace del toque', async () => {
  vi.useFakeTimers({ toFake: ['Date'] });
  vi.setSystemTime(new Date(2026, 11, 31, 10, 47));
  const tocado = new Date(2026, 11, 31, 10, 17).getTime();
  encolar({ ...marca('k1', cita('c1')), tocado } as Pendiente);
  const enviar = vi.fn<(ruta: string, opciones: Opciones) => Promise<CitaAgenda>>(async () =>
    cita('c1', 'completada'),
  );
  await sincronizar(enviar);
  expect(enviar.mock.calls[0][1].cuerpo).toEqual({
    estado: 'completada',
    estado_visto: 'confirmada',
    hace_min: 30,
  });
  vi.useRealTimers();
});

test('mientras sube, la agenda ya muestra el fin real', () => {
  const tocado = new Date(2026, 11, 31, 10, 17).getTime();
  const base = { ...cita('c1'), duracion_min: 30, ocupa_min: 30 };
  const dia = { fecha: '2026-12-31', citas: [base], resumen: {}, caja: false } as never;
  const vista = conPendientes(dia, '1', [{ ...marca('k1', base), tocado } as Pendiente]);
  expect(vista.citas[0].ocupa_min).toBe(15);
});
```

- [ ] **Step 2:** `npx vitest run src/sinConexion/cola.test.ts`. Esperado: fallan.
- [ ] **Step 3: implementación.** En `cola.ts`:

El tipo: `| { tipo: 'estado'; hacia: EstadoCita; tocado?: number }`.

En `peticion`, el caso `estado`:

```ts
  const hace = p.tipo === 'estado' && p.tocado ? Math.floor((Date.now() - p.tocado) / 60000) : 0;
  return p.tipo === 'crear'
    ? [citas, { ...comun, cuerpo: { ...p.cuerpo, sin_conexion: true } }]
    : [
        `${citas}/${p.cita.id}/estado`,
        {
          ...comun,
          cuerpo: {
            estado: p.hacia,
            estado_visto: p.cita.estado,
            ...(hace > 0 && { hace_min: hace }),
          },
        },
      ];
```

Antes de `despues`:

```ts
/** Provisional, con el reloj del celular; al subir, el servidor decide. */
function ocupaAlTocar(c: CitaAgenda, tocado: number) {
  const d = new Date(tocado);
  const fecha = [d.getFullYear(), d.getMonth() + 1, d.getDate()]
    .map((n) => String(n).padStart(2, '0'))
    .join('-');
  if (fecha !== c.fecha) return c.duracion_min;
  const toque = Math.floor((d.getHours() * 60 + d.getMinutes()) / 5) * 5;
  return Math.min(c.duracion_min, Math.max(5, toque - minutos(c.hora)));
}
```

y en `despues`:

```ts
  const en_caja = p.hacia === 'completada' && caja;
  const ocupa_min =
    marcada(p.hacia) && p.tocado ? ocupaAlTocar(base, p.tocado) : base.duracion_min;
  return {
    estado: p.hacia,
    en_caja,
    medio_pago: en_caja ? base.medio_pago : undefined,
    ocupa_min,
  };
```

Importar `minutos` desde `../features/agenda/textos`.

En `useCambiarCita.ts`: `encolar({ tipo: 'estado', clave, barberia, cita: vista, hacia, tocado: Date.now() });`.

- [ ] **Step 4:** `npm run lint`, `npm test`, `npm run build`. Esperado: pasan.
- [ ] **Step 5:** commit `feat: lo marcado sin conexión libera desde la hora del toque`.

---

### Task 6: Comprobación y documentación

**Files:**
- Modify: `docs/superpowers/specs/2027-01-01-23-liberar-tiempo-design.md` (§4 y §5)
- Modify: `docs/superpowers/pendientes.md`

- [ ] **Step 1:** en el spec, §4: el dato opcional es «cuántos minutos hace del toque» (no depende del reloj ni de la zona del celular). En §5: el hueco liberado se muestra desde 10 minutos; los demás, desde 20.
- [ ] **Step 2:** en `pendientes.md`, anotar con origen «spec 23»: ofrecer en línea el tiempo liberado; empezar una cita antes de su hora; probar en celular marcar «Atendida» antes del fin, con y sin señal.
- [ ] **Step 3:** `npx playwright test e2e/pantallas.spec.ts` en `web/`. Esperado: pasa.
- [ ] **Step 4:** prueba a mano en local: cita de 30 minutos ya empezada, «Atendida», ver el hueco, anotar otra con «Ahora», intentar «Deshacer» y ver el mensaje.
- [ ] **Step 5:** commit `docs: spec 23 al día y pendientes [skip ci]`.
