# Trabajar sin conexión (spec 07e) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Que el dueño y el barbero vean la agenda, anoten citas y marquen la asistencia sin internet, y que todo suba solo al volver la señal.

**Architecture:** La web guarda en `localStorage` una copia de lo que lee la agenda (hoy y 7 días) y una cola de cambios por subir, que se superpone a la copia al pintar. La cola se envía en orden con la misma `Idempotency-Key`, y el servidor decide. El service worker que ya existe (avisos) guarda además la aplicación para que abra sin red.

**Tech Stack:** React 19, TypeScript, Vitest + Testing Library, Vite 8, Rust (axum, sqlx). Sin dependencias nuevas.

**Spec:** `docs/superpowers/specs/2026-12-25-07e-sin-conexion-design.md`.

## Global Constraints

- Se guardan **hoy y 7 días** de agenda.
- Sin conexión solo se puede: **crear citas, «Atendida», «No asistió» y «Deshacer»**. Confirmar, cancelar, reactivar y reprogramar piden señal.
- «Gana el que llegó primero»: el segundo cambio no se aplica, se muestra y la persona decide.
- Al salir se borran los datos guardados; con cambios pendientes se **advierte** cuántos se pierden y se puede volver.
- Lo pendiente se muestra como «Por subir». Nada se borra ni se sobrescribe en silencio. Reenviar no duplica.
- Interfaz sin emojis: iconos SVG (`lucide-react`) o badges (`Marca`). Controles de 44 px como mínimo, sin desplazamiento horizontal desde 320 px.
- Antes de escribir interfaz (tareas 4 a 8): invocar las skills `frontend-design` e `impeccable`.
- En `web/` no correr Prettier (no hay configuración). Seguir el estilo del archivo.
- No incluir en los commits los cambios previos de `.gitignore` ni `backend/.sqlx/`.
- Rama `feature/sin-conexion`, desde `feature/notificaciones`. Sin pull request: va al final, con todo integrado.
- Comandos de la web desde `web/`; los de la API desde `backend/`.

## Archivos

| Archivo | Para qué |
|---|---|
| `web/src/sinConexion/almacen.ts` (nuevo) | Leer, guardar y borrar en `localStorage`; dueño de los datos |
| `web/src/sinConexion/copias.ts` (nuevo) | Qué respuestas se guardan y cómo se devuelven sin red |
| `web/src/sinConexion/cola.ts` (nuevo) | La cola: encolar, enviar, rechazos, superponer a la agenda |
| `web/src/sinConexion/useSincronizar.ts` (nuevo) | Cuándo se envía; guardar la semana |
| `web/src/sinConexion/PorSubir.tsx` (nuevo) | Lo pendiente y lo que no se pudo guardar |
| `web/public/avisos-sw.js` | Además de los avisos, guarda la aplicación |
| `web/vite.config.ts` | Genera `precache.json` al compilar |
| `backend/crates/{domain,application,api}` | Aceptar una cita anotada hasta 7 días antes |

---

### Task 1: El servidor acepta lo anotado sin conexión

Una cita anotada ayer sin señal y subida hoy no puede rechazarse por fecha pasada.

**Files:**
- Modify: `backend/crates/domain/src/agendar.rs`, `backend/crates/domain/src/lib.rs:25`
- Modify: `backend/crates/application/src/agendar.rs:24-32,91`
- Modify: `backend/crates/api/src/agenda.rs` (`NuevaCitaPeticion`, `crear`)
- Modify: `backend/openapi.json`, `web/src/api/esquema.d.ts` (generados)
- Test: `backend/crates/domain/src/agendar.rs`, `backend/crates/application/tests/agenda.rs`

**Interfaces:**
- Produces: `POST /v1/barberias/{id}/citas` acepta `sin_conexion: boolean` (opcional, `false`). Con `true`, la fecha puede ser de `hoy - 7` a `hoy + 365`. `PeticionCita` en la web gana `sin_conexion?: boolean`.

- [ ] **Step 1: Prueba de dominio**

En `mod tests` de `domain/src/agendar.rs`:

```rust
#[test]
fn lo_atrasado_se_acepta_hasta_siete_dias() {
    let hoy = Fecha::desde_iso("2026-12-26").unwrap();
    for (dias, vale) in [(-8, false), (-7, true), (0, true), (365, true), (366, false)] {
        assert_eq!(fecha_atrasada_agendable(hoy, hoy.mas_dias(dias)), vale, "{dias}");
    }
}
```

- [ ] **Step 2: Prueba de aplicación**

En `application/tests/agenda.rs`, agregar `sin_conexion: false,` al literal de `fn pedido` y al final:

```rust
#[tokio::test]
async fn lo_anotado_sin_conexion_entra_aunque_el_dia_ya_paso() {
    let ayer = Fecha::desde_dias(HOY - 1);
    let atrasada = |sin_conexion| PedidoCita {
        turno: Turno {
            fecha: ayer,
            fuera_de_horario: true,
            ..turno(MI_FICHA)
        },
        sin_conexion,
        ..pedido(MI_FICHA)
    };
    let (agenda, repo) = casos(Rol::Dueno, Repo::default());
    let error = agenda.crear("t", B, atrasada(false)).await.unwrap_err();
    assert_eq!(dato(error), "fecha");
    assert!(agenda.crear("t", B, atrasada(true)).await.is_ok());
    assert_eq!(repo.creadas.lock().unwrap().len(), 1);
}
```

- [ ] **Step 3: Ver que fallan**

Run: `cargo test -p domain -p application`
Expected: no compila (`fecha_atrasada_agendable` y `sin_conexion` no existen).

- [ ] **Step 4: Implementar**

`domain/src/agendar.rs`, debajo de `fecha_agendable`:

```rust
/// Cuánto puede tardar en subir una cita anotada sin conexión (spec 07e).
const DIAS_ATRASO: i32 = 7;

pub fn fecha_atrasada_agendable(hoy: Fecha, fecha: Fecha) -> bool {
    hoy.mas_dias(-DIAS_ATRASO) <= fecha && fecha <= hoy.mas_dias(DIAS_AGENDA)
}
```

`domain/src/lib.rs`:

```rust
pub use agendar::{
    DIAS_AGENDA, afectada, en_horario, fecha_agendable, fecha_atrasada_agendable, hora_agendable,
};
```

`application/src/agendar.rs`: en `PedidoCita`, después de `nota`:

```rust
    /// Se anotó sin conexión: el día puede haber pasado ya.
    pub sin_conexion: bool,
```

Importar `fecha_atrasada_agendable` y en `crear` reemplazar el `if !fecha_agendable(...)`:

```rust
        let vale = if p.sin_conexion {
            fecha_atrasada_agendable(m.hoy, p.turno.fecha)
        } else {
            fecha_agendable(m.hoy, p.turno.fecha)
        };
        if !vale {
            return Err(ErrorAcceso::DatoNoValido("fecha"));
        }
```

`mover` no cambia. En `api/src/agenda.rs`, al final de `NuevaCitaPeticion`:

```rust
    /// Se anotó sin conexión: se acepta hasta 7 días después.
    #[serde(default)]
    sin_conexion: bool,
```

y en `crear`, en el `PedidoCita`: `sin_conexion: p.sin_conexion,`.

- [ ] **Step 5: Regenerar el contrato y comprobar**

```bash
ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato
cargo test
cargo fmt --all -- --check && cargo clippy --all-targets -- -D warnings
cd ../web && npm run api:tipos && npm run typecheck
```

Expected: todo en verde. Las pruebas con PostgreSQL usan el puerto 5433 (`backend/.env`). Si `api.exe` está en uso, usar `CARGO_TARGET_DIR` en otra carpeta.

- [ ] **Step 6: Commit**

```bash
git add backend/crates backend/openapi.json web/src/api/esquema.d.ts
git commit -m "feat: aceptar citas anotadas sin conexión hasta siete días después"
```

---

### Task 2: Copia de lo que se lee

**Files:**
- Create: `web/src/sinConexion/almacen.ts`, `web/src/sinConexion/copias.ts`
- Modify: `web/src/api/cliente.ts`, `web/src/api/useRecurso.ts`, `web/src/sesion/contexto.tsx`
- Test: `web/src/sinConexion/copias.test.ts`

**Interfaces:**
- Produces:
  - `almacen.ts`: `leer<T>(clave: string): T | undefined`, `guardar(clave: string, valor: unknown): void`, `quitar(clave: string): void`, `claves(): string[]`, `borrarDatos(): void`, `asegurarDueno(correo: string): void`.
  - `copias.ts`: `hoyLocal(): string`, `guardarCopia(ruta: string, datos: unknown): void`, `leerCopia<T>(ruta: string): T | undefined`, `olvidarCopia(ruta: string): void`, `ponerEnCopia(barberia: string, cita: CitaAgenda): void`.
  - `Opciones.espera?: number` (milisegundos) en `pedir`.

- [ ] **Step 1: Pruebas**

`web/src/sinConexion/copias.test.ts`:

```ts
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import type { CitaAgenda, DiaAgenda } from '../api/tipos';
import { asegurarDueno, borrarDatos } from './almacen';
import { guardarCopia, leerCopia, ponerEnCopia } from './copias';

const RUTA = '/barberias/1/agenda';
const dia = (fecha: string) =>
  ({ fecha, hoy: '2026-12-30', ahora: '08:00', citas: [] }) as unknown as DiaAgenda;

beforeEach(() => {
  vi.useFakeTimers();
  vi.setSystemTime(new Date(2026, 11, 31, 14, 7));
});
afterEach(() => vi.useRealTimers());

test('el día guardado se lee con la fecha y la hora del celular', () => {
  guardarCopia(RUTA, dia('2026-12-31'));
  for (const ruta of [RUTA, `${RUTA}?fecha=2026-12-31`]) {
    expect(leerCopia<DiaAgenda>(ruta)).toMatchObject({
      fecha: '2026-12-31',
      hoy: '2026-12-31',
      ahora: '14:07',
    });
  }
  expect(leerCopia(`${RUTA}?fecha=2027-01-05`)).toBeUndefined();
});

test('solo se guarda lo que la agenda necesita', () => {
  for (const ruta of ['/yo', '/barberias/1', '/barberias/1/servicios', '/barberias/1/barberos']) {
    guardarCopia(ruta, { ruta });
    expect(leerCopia(ruta)).toEqual({ ruta });
  }
  guardarCopia('/barberias/1/clientes', []);
  expect(leerCopia('/barberias/1/clientes')).toBeUndefined();
});

test('los días viejos se van', () => {
  guardarCopia(RUTA, dia('2026-12-29'));
  guardarCopia(RUTA, dia('2026-12-31'));
  expect(leerCopia(`${RUTA}?fecha=2026-12-29`)).toBeUndefined();
});

test('una cita que ya subió queda en el día guardado', () => {
  guardarCopia(RUTA, dia('2026-12-31'));
  const cita = { id: 'c1', fecha: '2026-12-31', hora: '10:00' } as CitaAgenda;
  ponerEnCopia('1', cita);
  ponerEnCopia('1', { ...cita, hora: '11:00' });
  expect(leerCopia<DiaAgenda>(RUTA)?.citas).toEqual([{ ...cita, hora: '11:00' }]);
});

test('otra cuenta no ve lo guardado, y salir lo borra', () => {
  asegurarDueno('ana@b.co');
  guardarCopia('/yo', { a: 1 });
  asegurarDueno('ana@b.co');
  expect(leerCopia('/yo')).toEqual({ a: 1 });
  asegurarDueno('luis@b.co');
  expect(leerCopia('/yo')).toBeUndefined();
  localStorage.setItem('parce:tema', 'oscuro');
  guardarCopia('/yo', { a: 2 });
  borrarDatos();
  expect(leerCopia('/yo')).toBeUndefined();
  expect(localStorage.getItem('parce:tema')).toBe('oscuro');
});
```

- [ ] **Step 2:** Run: `npx vitest run src/sinConexion` — Expected: FAIL, no existen los módulos.

- [ ] **Step 3: `almacen.ts`**

```ts
/** Lo que queda en el celular para trabajar sin conexión (spec 07e). Se borra al salir. */
const PREFIJO = 'parce:sc:';
const DUENO = 'dueno';

export function leer<T>(clave: string): T | undefined {
  const texto = localStorage.getItem(PREFIJO + clave);
  if (texto === null) return undefined;
  try {
    return JSON.parse(texto) as T;
  } catch {
    return undefined;
  }
}

export function guardar(clave: string, valor: unknown) {
  try {
    localStorage.setItem(PREFIJO + clave, JSON.stringify(valor));
  } catch {
    // Sin espacio se sigue trabajando en línea.
  }
}

export const quitar = (clave: string) => localStorage.removeItem(PREFIJO + clave);

export const claves = () =>
  Object.keys(localStorage)
    .filter((clave) => clave.startsWith(PREFIJO))
    .map((clave) => clave.slice(PREFIJO.length));

export const borrarDatos = () => claves().forEach(quitar);

/** Si entra otra persona en el mismo celular, no hereda nada. */
export function asegurarDueno(correo: string) {
  const antes = leer<string>(DUENO);
  if (antes && antes !== correo) borrarDatos();
  guardar(DUENO, correo);
}
```

- [ ] **Step 4: `copias.ts`**

```ts
import type { CitaAgenda, DiaAgenda } from '../api/tipos';
import { otroDia } from '../features/agenda/textos';
import { claves, guardar, leer, quitar } from './almacen';

const AGENDA = /^(\/barberias\/[^/]+\/agenda)(?:\?fecha=(\d{4}-\d\d-\d\d))?$/;
const OTRAS = /^\/yo$|^\/barberias\/[^/?]+(\/servicios|\/barberos)?$/;

const dos = (n: number) => String(n).padStart(2, '0');

/** El día y la hora del celular, que está donde la barbería. */
export function hoyLocal(ahora = new Date()) {
  return `${ahora.getFullYear()}-${dos(ahora.getMonth() + 1)}-${dos(ahora.getDate())}`;
}

const ahoraLocal = (d = new Date()) => `${dos(d.getHours())}:${dos(d.getMinutes())}`;

const claveDia = (base: string, fecha: string) => `copia:${base}?fecha=${fecha}`;

/** `undefined` si esa respuesta no se guarda. */
function clave(ruta: string) {
  const [, base, fecha] = AGENDA.exec(ruta) ?? [];
  if (base) return claveDia(base, fecha ?? hoyLocal());
  return OTRAS.test(ruta) ? `copia:${ruta}` : undefined;
}

export function guardarCopia(ruta: string, datos: unknown) {
  const [, base] = AGENDA.exec(ruta) ?? [];
  if (!base) {
    const otra = clave(ruta);
    if (otra) guardar(otra, datos);
    return;
  }
  guardar(claveDia(base, (datos as DiaAgenda).fecha), datos);
  const limite = otroDia(hoyLocal(), -1);
  claves()
    .filter((c) => c.startsWith(`copia:${base}?fecha=`) && c.slice(-10) < limite)
    .forEach(quitar);
}

export function leerCopia<T>(ruta: string): T | undefined {
  const c = clave(ruta);
  const datos = c === undefined ? undefined : leer<T>(c);
  if (datos === undefined || !AGENDA.test(ruta)) return datos;
  // «Hoy» y «ahora» son de cuando se guardó: se ponen al día.
  return { ...datos, hoy: hoyLocal(), ahora: ahoraLocal() };
}

export function olvidarCopia(ruta: string) {
  const c = clave(ruta);
  if (c) quitar(c);
}

/** Lo que acaba de subir no debe desaparecer si la señal se va antes de volver a leer. */
export function ponerEnCopia(barberia: string, cita: CitaAgenda) {
  const c = claveDia(`/barberias/${barberia}/agenda`, cita.fecha);
  const dia = leer<DiaAgenda>(c);
  if (!dia) return;
  const citas = [...dia.citas.filter((x) => x.id !== cita.id), cita];
  citas.sort((a, b) => a.hora.localeCompare(b.hora));
  guardar(c, { ...dia, citas });
}
```

- [ ] **Step 5: Conectar**

`cliente.ts`: en `Opciones` agregar

```ts
  /** Cuántos milisegundos esperar antes de darlo por sin conexión. */
  espera?: number;
```

desestructurar `espera` y pasar a `fetch`: `signal: espera ? AbortSignal.timeout(espera) : undefined,`.

`useRecurso.ts`: importar de `../sinConexion/copias` y cambiar el efecto:

```ts
    // Con una copia a mano no se espera a una señal que no llega.
    const espera = leerCopia(ruta) === undefined ? undefined : 8000;
    auth
      .token()
      .then((token) => pedir<T>(ruta, token, { espera }))
      .then(
        (datos) => {
          guardarCopia(ruta, datos);
          if (vigente) setGuardado({ ruta, recurso: { estado: 'listo', datos } });
        },
        (error: unknown) => {
          if (!vigente) return;
          const codigo = error instanceof ErrorApi ? error.codigo : 'sin_conexion';
          if (['no_encontrada', 'sin_permiso', 'barberia_suspendida'].includes(codigo)) {
            olvidarCopia(ruta);
          }
          const copia = codigo === 'sin_conexion' ? leerCopia<T>(ruta) : undefined;
          // Si falla una actualización callada, queda a la vista lo que ya había.
          setGuardado((antes) =>
            intento.callado && antes.ruta === ruta && antes.recurso.estado === 'listo'
              ? antes
              : {
                  ruta,
                  recurso:
                    copia === undefined
                      ? { estado: 'error', codigo }
                      : { estado: 'listo', datos: copia },
                },
          );
        },
      );
```

`contexto.tsx`:

```ts
  useEffect(
    () =>
      auth.observar((nuevo) => {
        if (nuevo) asegurarDueno(nuevo.correo);
        setUsuario(nuevo);
      }),
    [auth],
  );
```

- [ ] **Step 6: Prueba de la pantalla**

Agregar a `copias.test.ts`:

```ts
test('la copia llega a la pantalla cuando no hay red', async () => {
  vi.useRealTimers();
  guardarCopia('/barberias/1/barberos', [{ id: 'b1' }]);
  vi.stubGlobal('fetch', vi.fn(async () => Promise.reject(new TypeError('sin red'))));
  const auth = authFalsa(ANA);
  const { result } = renderHook(() => useRecurso('/barberias/1/barberos'), {
    wrapper: ({ children }) => createElement(ProveedorSesion, { auth, children }),
  });
  await waitFor(() =>
    expect(result.current[0]).toEqual({ estado: 'listo', datos: [{ id: 'b1' }] }),
  );
});
```

con los imports `renderHook, waitFor` de `@testing-library/react`, `createElement` de `react`, `useRecurso`, `ProveedorSesion` y `{ ANA, authFalsa }` de `../pruebas/montar`. `ANA` ya es el dueño de los datos al montar, así que no borra la copia.

- [ ] **Step 7:** Run: `npx vitest run && npm run typecheck && npm run lint` — Expected: PASS.

- [ ] **Step 8: Commit**

```bash
git add web/src
git commit -m "feat: copia de la agenda en el celular para leerla sin conexión"
```

---

### Task 3: La cola

**Files:**
- Create: `web/src/sinConexion/cola.ts`
- Test: `web/src/sinConexion/cola.test.ts`

**Interfaces:**
- Consumes: `leer`, `guardar` (almacen), `ponerEnCopia` (copias), `pedir`/`ErrorApi`/`Opciones`.
- Produces:
  - `type Pendiente = { clave; barberia; cita: CitaAgenda; rechazo?: { codigo: string; campo?: string } } & ({ tipo: 'crear'; cuerpo: PeticionCita } | { tipo: 'estado'; hacia: EstadoCita })`
  - `idLocal(clave): string`, `esLocal(id): boolean`
  - `puedeSinConexion(desde: EstadoCita, hacia: EstadoCita): boolean`
  - `leerCola(): Pendiente[]`, `useCola(): Pendiente[]`, `suscribirCola(f): () => void`
  - `encolar(p: Pendiente, enLugarDe?: string): void`
  - `resolver(clave: string, subida: CitaAgenda): void` (quita una alta rechazada y pasa sus cambios a la cita ya subida)
  - `descartar(clave: string): void`
  - `sincronizar(enviar: (ruta: string, opciones: Opciones) => Promise<CitaAgenda>): Promise<number>` (cuántos subieron)
  - `type CitaVista = CitaAgenda & { por_subir?: boolean }`
  - `conPendientes(dia: DiaAgenda, barberia: string, cola: Pendiente[]): DiaAgenda`

- [ ] **Step 1: Pruebas**

```ts
import { expect, test, vi } from 'vitest';
import { ErrorApi } from '../api/cliente';
import type { CitaAgenda, DiaAgenda } from '../api/tipos';
import { conPendientes, descartar, encolar, idLocal, leerCola, sincronizar } from './cola';
import type { Pendiente } from './cola';

const cita = (id: string, estado = 'confirmada', hora = '10:00') =>
  ({ id, fecha: '2026-12-31', hora, precio: 20000, estado }) as CitaAgenda;

const alta = (clave: string): Pendiente => ({
  tipo: 'crear',
  clave,
  barberia: '1',
  cita: cita(idLocal(clave)),
  cuerpo: { barbero_id: 'b1' } as never,
});

const marca = (clave: string, c: CitaAgenda, hacia = 'completada'): Pendiente => ({
  tipo: 'estado',
  clave,
  barberia: '1',
  cita: c,
  hacia: hacia as never,
});

test('sube en orden y lo marcado sobre una cita nueva usa el id que dio el servidor', async () => {
  encolar(alta('k1'));
  encolar(marca('k2', cita(idLocal('k1'))));
  const enviar = vi.fn(async () => cita('real'));
  expect(await sincronizar(enviar)).toBe(2);
  expect(enviar.mock.calls).toEqual([
    [
      '/barberias/1/citas',
      expect.objectContaining({
        cuerpo: { barbero_id: 'b1', sin_conexion: true },
        cabeceras: { 'Idempotency-Key': 'k1' },
      }),
    ],
    [
      '/barberias/1/citas/real/estado',
      expect.objectContaining({
        cuerpo: { estado: 'completada', estado_visto: 'confirmada' },
        cabeceras: { 'Idempotency-Key': 'k2' },
      }),
    ],
  ]);
  expect(leerCola()).toEqual([]);
});

test('sin red se detiene y conserva todo', async () => {
  encolar(marca('k1', cita('c1')));
  for (const fallo of [new TypeError('sin red'), new ErrorApi('no_disponible')]) {
    expect(await sincronizar(vi.fn(async () => Promise.reject(fallo)))).toBe(0);
  }
  expect(leerCola()[0].rechazo).toBeUndefined();
});

test('lo rechazado queda a la vista, frena lo suyo y deja seguir lo demás', async () => {
  encolar(alta('k1'));
  encolar(marca('k2', cita(idLocal('k1'))));
  encolar(marca('k3', cita('c9')));
  const enviar = vi.fn(async (ruta: string) => {
    if (ruta.endsWith('/citas')) throw new ErrorApi('franja_ocupada');
    return cita('c9', 'completada');
  });
  expect(await sincronizar(enviar)).toBe(1);
  expect(enviar).toHaveBeenCalledTimes(2);
  expect(leerCola().map((p) => [p.clave, p.rechazo?.codigo])).toEqual([
    ['k1', 'franja_ocupada'],
    ['k2', undefined],
  ]);
  descartar('k1');
  expect(leerCola()).toEqual([]);
});

test('la agenda muestra lo pendiente como «por subir» y rehace el resumen', () => {
  const dia = {
    fecha: '2026-12-31',
    citas: [cita('c1', 'confirmada', '11:00')],
    resumen: { citas: 1, por_confirmar: 0, atendidas: 0, ingresos: 0 },
  } as unknown as DiaAgenda;
  const vista = conPendientes(dia, '1', [alta('k1'), marca('k2', cita('c1'))]);
  expect(vista.citas.map((c) => [c.id, c.estado, 'por_subir' in c])).toEqual([
    ['local:k1', 'confirmada', true],
    ['c1', 'completada', true],
  ]);
  expect(vista.resumen).toEqual({ citas: 2, por_confirmar: 0, atendidas: 1, ingresos: 20000 });
  expect(conPendientes(dia, '2', [alta('k1')])).toBe(dia);
});
```

- [ ] **Step 2:** Run: `npx vitest run src/sinConexion/cola.test.ts` — Expected: FAIL.

- [ ] **Step 3: `cola.ts`**

```ts
import { useSyncExternalStore } from 'react';
import { ErrorApi, type Opciones } from '../api/cliente';
import type { CitaAgenda, DiaAgenda, EstadoCita, PeticionCita } from '../api/tipos';
import { guardar, leer } from './almacen';
import { ponerEnCopia } from './copias';

/** Lo hecho sin conexión, en el orden en que se creó (spec 07e). */
const COLA = 'cola';

export type Pendiente = {
  clave: string;
  barberia: string;
  /** Al crear, la cita provisional; al marcar, como se veía antes. */
  cita: CitaAgenda;
  /** El servidor no lo aceptó: espera a que la persona decida. */
  rechazo?: { codigo: string; campo?: string };
} & ({ tipo: 'crear'; cuerpo: PeticionCita } | { tipo: 'estado'; hacia: EstadoCita });

export type CitaVista = CitaAgenda & { por_subir?: boolean };

export const idLocal = (clave: string) => `local:${clave}`;
export const esLocal = (id: string) => id.startsWith('local:');

const marcada = (e: EstadoCita) => e === 'completada' || e === 'no_asistio';

/** La asistencia y deshacerla. Lo demás pide señal. */
export const puedeSinConexion = (desde: EstadoCita, hacia: EstadoCita) =>
  marcada(hacia) || (hacia === 'confirmada' && marcada(desde));

const oyentes = new Set<() => void>();
export function suscribirCola(alCambiar: () => void) {
  oyentes.add(alCambiar);
  return () => void oyentes.delete(alCambiar);
}

const VACIA: Pendiente[] = [];
let memoria: { texto: string; cola: Pendiente[] } = { texto: '[]', cola: VACIA };

/** Devuelve el mismo arreglo mientras no cambie, como pide `useSyncExternalStore`. */
export function leerCola(): Pendiente[] {
  const cola = leer<Pendiente[]>(COLA) ?? VACIA;
  const texto = JSON.stringify(cola);
  if (texto !== memoria.texto) memoria = { texto, cola };
  return memoria.cola;
}

function escribir(cola: Pendiente[]) {
  guardar(COLA, cola);
  oyentes.forEach((f) => f());
}

export const useCola = () => useSyncExternalStore(suscribirCola, leerCola);

/** Con `enLugarDe`, reemplaza una alta rechazada en su mismo puesto. */
export function encolar(nuevo: Pendiente, enLugarDe?: string) {
  const cola = leerCola();
  if (!enLugarDe) return escribir([...cola, nuevo]);
  const viejo = idLocal(enLugarDe);
  escribir(
    cola.map((p) => {
      if (p.clave === enLugarDe) return nuevo;
      return p.cita.id === viejo ? { ...p, cita: { ...p.cita, id: nuevo.cita.id } } : p;
    }),
  );
}

export function descartar(clave: string) {
  const suyos = idLocal(clave);
  escribir(leerCola().filter((p) => p.clave !== clave && p.cita.id !== suyos));
}

/** La alta ya está en el servidor: lo que colgaba de ella pasa a la cita real. */
export function resolver(clave: string, subida: CitaAgenda) {
  const viejo = idLocal(clave);
  escribir(
    leerCola()
      .filter((p) => p.clave !== clave)
      .map((p) => (p.cita.id === viejo ? { ...p, cita: { ...p.cita, id: subida.id } } : p)),
  );
}

function peticion(p: Pendiente): [string, Opciones] {
  const citas = `/barberias/${p.barberia}/citas`;
  const comun = {
    metodo: 'POST' as const,
    cabeceras: { 'Idempotency-Key': p.clave },
    espera: 15000,
  };
  return p.tipo === 'crear'
    ? [citas, { ...comun, cuerpo: { ...p.cuerpo, sin_conexion: true } }]
    : [
        `${citas}/${p.cita.id}/estado`,
        { ...comun, cuerpo: { estado: p.hacia, estado_visto: p.cita.estado } },
      ];
}

/** Con estos se vuelve a intentar; con los demás, el servidor ya decidió. */
const PASAJEROS = [
  'sin_conexion',
  'no_disponible',
  'sin_sesion',
  'correo_sin_verificar',
  'demasiadas_peticiones',
  'barberia_suspendida',
];

type Enviar = (ruta: string, opciones: Opciones) => Promise<CitaAgenda>;

async function vaciar(enviar: Enviar) {
  let subidos = 0;
  for (;;) {
    const cola = leerCola();
    const frenadas = new Set(cola.filter((p) => p.rechazo).map((p) => p.cita.id));
    const p = cola.find((x) => !frenadas.has(x.cita.id));
    if (!p) return subidos;
    let quedo: CitaAgenda;
    try {
      quedo = await enviar(...peticion(p));
    } catch (e) {
      if (!(e instanceof ErrorApi) || PASAJEROS.includes(e.codigo)) return subidos;
      const rechazo = { codigo: e.codigo, campo: e.campo };
      escribir(leerCola().map((x) => (x.clave === p.clave ? { ...x, rechazo } : x)));
      continue;
    }
    subidos += 1;
    ponerEnCopia(p.barberia, quedo);
    if (p.tipo === 'crear') resolver(p.clave, quedo);
    else escribir(leerCola().filter((x) => x.clave !== p.clave));
  }
}

let corriendo: Promise<number> | null = null;

/** Un envío a la vez, también entre pestañas. */
export function sincronizar(enviar: Enviar): Promise<number> {
  const candado = (navigator as Partial<Navigator>).locks;
  corriendo ??= (
    candado ? candado.request('parce-cola', () => vaciar(enviar)) : vaciar(enviar)
  ).finally(() => (corriendo = null));
  return corriendo;
}

/** El día como se ve con lo que falta por subir. */
export function conPendientes(dia: DiaAgenda, barberia: string, cola: Pendiente[]): DiaAgenda {
  const citas = new Map<string, CitaVista>(dia.citas.map((c) => [c.id, c]));
  let cambio = false;
  for (const p of cola) {
    if (p.barberia !== barberia || p.rechazo) continue;
    const base = p.tipo === 'crear' ? p.cita : citas.get(p.cita.id);
    if (!base || base.fecha !== dia.fecha) continue;
    const estado = p.tipo === 'crear' ? base.estado : p.hacia;
    citas.set(base.id, { ...base, estado, por_subir: true });
    cambio = true;
  }
  if (!cambio) return dia;
  const lista = [...citas.values()].sort((a, b) => a.hora.localeCompare(b.hora));
  const cuantas = (estado: EstadoCita) => lista.filter((c) => c.estado === estado);
  const atendidas = cuantas('completada');
  return {
    ...dia,
    citas: lista,
    resumen: {
      citas: lista.length - cuantas('cancelada').length,
      por_confirmar: cuantas('reservada').length,
      atendidas: atendidas.length,
      ingresos:
        dia.resumen.ingresos == null
          ? dia.resumen.ingresos
          : atendidas.reduce((suma, c) => suma + c.precio, 0),
    },
  };
}
```

- [ ] **Step 4:** Run: `npx vitest run src/sinConexion && npm run typecheck && npm run lint` — Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add web/src/sinConexion
git commit -m "feat: cola de cambios por subir"
```

---

### Task 4: Marcar la asistencia sin conexión

**Files:**
- Create: `web/src/sinConexion/useSincronizar.ts`
- Modify: `web/src/features/agenda/useCambiarCita.ts`, `Agenda.tsx`, `Columna.tsx`, `HojaCita.tsx`, `InsigniaCita.tsx`, `web/src/features/panel/Protegida.tsx`
- Test: `web/src/features/agenda/SinConexion.test.tsx`

**Interfaces:**
- Consumes: todo `cola.ts`.
- Produces: `useSincronizar(): void`; evento de ventana `COLA_SUBIDA = 'parce:subida'`; `<InsigniaPorSubir />`.

- [ ] **Step 1: Prueba**

`SinConexion.test.tsx`, con un `api(extra)` igual al de `Agenda.test.tsx` en rol `dueno` (copiar `CORTE`, `cita` y `api` de ese archivo):

```tsx
// La API falsa responde con el 26 de diciembre: el celular tiene que estar en ese día,
// o la copia se daría por vieja.
beforeEach(() => {
  vi.useFakeTimers({ toFake: ['Date'] });
  vi.setSystemTime(new Date(2026, 11, 26, 11, 0));
});
afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

const sinRed = () => {
  throw new TypeError('sin red');
};

test('sin red, «Atendida» queda por subir y sube al volver', async () => {
  const fetchFalso = api();
  montar('/b/el-corte/panel', authFalsa(ANA));
  const boton = await screen.findByRole('button', { name: /Julián Rojas/ });

  const conRed = fetchFalso.getMockImplementation()!;
  fetchFalso.mockImplementation(async () => sinRed());
  vi.spyOn(navigator, 'onLine', 'get').mockReturnValue(false);
  fireEvent.click(boton);
  fireEvent.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Atendida' }));

  await screen.findByText('Guardado en el celular. Falta subirlo.');
  expect(screen.getByRole('button', { name: /Julián Rojas/ }).textContent).toContain('Por subir');
  expect(leerCola()).toHaveLength(1);

  fetchFalso.mockImplementation(async (url, opciones) =>
    url === '/v1/barberias/1/citas/c2/estado'
      ? new Response(JSON.stringify(cita('c2', '11:30', 'Julián', 'completada')))
      : conRed(url, opciones),
  );
  vi.restoreAllMocks();
  fireEvent(window, new Event('online'));
  await waitFor(() => expect(leerCola()).toEqual([]));
});
```

Las citas de esa prueba tienen fecha `2026-12-26` y la hora es `11:00`; la cita de Julián es a las `11:30`, así que en este archivo cambiarla a `10:30` para que «Atendida» esté disponible.

- [ ] **Step 2:** Run: `npx vitest run src/features/agenda/SinConexion.test.tsx` — Expected: FAIL (no aparece el aviso).

- [ ] **Step 3: `useSincronizar.ts`**

```ts
import { useEffect } from 'react';
import { pedir } from '../api/cliente';
import type { CitaAgenda } from '../api/tipos';
import { CITAS_CAMBIARON } from '../componentes/MenuPanel';
import { useSesion } from '../sesion/contexto';
import { leerCola, sincronizar, suscribirCola } from './cola';

/** La agenda vuelve a leer cuando algo pendiente ya subió. */
export const COLA_SUBIDA = 'parce:subida';

/** Envía lo pendiente al abrir, al volver la señal, al volver a la app y cada medio minuto. */
export function useSincronizar() {
  const { auth } = useSesion();
  useEffect(() => {
    const subir = () => {
      if (!leerCola().length) return;
      void sincronizar(async (ruta, opciones) =>
        pedir<CitaAgenda>(ruta, await auth.token(), opciones),
      ).then((subidos) => {
        if (!subidos) return;
        window.dispatchEvent(new Event(COLA_SUBIDA));
        window.dispatchEvent(new Event(CITAS_CAMBIARON));
      });
    };
    subir();
    const dejar = suscribirCola(subir);
    window.addEventListener('online', subir);
    document.addEventListener('visibilitychange', subir);
    const reloj = setInterval(subir, 30_000);
    return () => {
      dejar();
      window.removeEventListener('online', subir);
      document.removeEventListener('visibilitychange', subir);
      clearInterval(reloj);
    };
  }, [auth]);
}
```

En `Protegida.tsx`, llamar `useSincronizar();` antes de los `return` (el hook no hace nada sin cola; sin sesión, `auth.token()` falla y se detiene).

- [ ] **Step 4: `useCambiarCita.ts`**

Agregar `const AVISO_GUARDADO = 'Guardado en el celular. Falta subirlo.';` y cambiar el cuerpo de `cambiar`:

```ts
    const orden = `${cita.id}:${cita.estado}:${hacia}`;
    const clave = claves.current.get(orden) ?? claveNueva();
    claves.current.set(orden, clave);
    const sePuede = puedeSinConexion(cita.estado, hacia);
    const aLaCola = () => {
      // Se guarda como se veía, sin la marca de pantalla.
      const { por_subir: _, ...vista } = cita as CitaVista;
      encolar({ tipo: 'estado', clave, barberia, cita: vista, hacia });
      claves.current.delete(orden);
      return AVISO_GUARDADO;
    };
    // Si ya hay algo suyo por subir, este va detrás para no adelantarse.
    const detras =
      esLocal(cita.id) || leerCola().some((p) => p.barberia === barberia && p.cita.id === cita.id);
    if (sePuede && detras) return aLaCola();

    let motivo: ErrorApi | undefined;
    const quedo = await enviar<CitaAgenda>(
      `/barberias/${barberia}/citas/${cita.id}/estado`,
      {
        metodo: 'POST',
        cuerpo: { estado: hacia, estado_visto: cita.estado },
        cabeceras: { 'Idempotency-Key': clave },
        espera: 15000,
      },
      (fallo) => {
        motivo = fallo;
        alFallar?.(fallo);
      },
    );
    if (!quedo) {
      if (!sePuede || motivo?.codigo !== 'sin_conexion') return null;
      olvidar();
      return aLaCola();
    }
```

El resto queda igual. Si eslint se queja de `_`, usar `delete` sobre una copia.

- [ ] **Step 5: Agenda y marcas**

`InsigniaCita.tsx`:

```tsx
/** Hecho sin conexión: el servidor todavía no lo ha aceptado. */
export function InsigniaPorSubir() {
  return <Marca texto="Por subir" Icono={CloudUpload} color="insignia-aviso" />;
}
```

`Columna.tsx`, en `Renglon`, junto a las otras insignias: `{(cita as CitaVista).por_subir && <InsigniaPorSubir />}`. Lo mismo en `HojaCita.tsx` bajo `<InsigniaCita>`.

`HojaCita.tsx`: `const local = esLocal(cita.id);` y:
- `const cancelar = local ? undefined : disponibles.find(...)`, dejando `'cancelada'` fuera de `resto` (filtrar `a.hacia !== 'cancelada'`);
- el enlace «Reprogramar» con `abierta && !local && props.reprogramar`.

`Agenda.tsx`, en `Dia`:

```ts
  const cola = useCola();
  useEffect(() => {
    window.addEventListener(COLA_SUBIDA, recargar);
    return () => window.removeEventListener(COLA_SUBIDA, recargar);
  }, [recargar]);
```

antes de los `return`; después, `const datos = conPendientes(dia.datos, barberia.id, cola);`, y en `gustos` pasar `undefined` si `esLocal(cita.id)`. Las variables `cita`, `movida` y `resumen` salen de `datos`.

- [ ] **Step 6:** Run: `npx vitest run && npm run typecheck && npm run lint` — Expected: PASS.

- [ ] **Step 7: Commit**

```bash
git add web/src
git commit -m "feat: marcar la asistencia sin conexión"
```

---

### Task 5: Anotar una cita sin conexión

**Files:**
- Modify: `web/src/features/agenda/FormCita.tsx`
- Test: `web/src/features/agenda/SinConexion.test.tsx`

**Interfaces:**
- Consumes: `encolar`, `idLocal`, `leerCola`, `resolver`, `conPendientes`, `useCola`.
- Produces: la ruta `/b/{slug}/citas/nueva?pendiente={clave}&fecha=…` llena el formulario con una alta rechazada y la reemplaza al guardar.

- [ ] **Step 1: Prueba**

```tsx
test('sin red, una cita nueva queda por subir en la agenda', async () => {
  const fetchFalso = api({
    '/v1/barberias/1/servicios': [
      200,
      [{ id: 's1', nombre: 'Corte', activo: true, duracion_min: 30, precio: 20000 }],
    ],
    '/v1/barberias/1/barberos': [
      200,
      [{ id: 'b1', nombre: 'Santiago', activo: true, color: 0, servicios: ['s1'], horario: [{}] }],
    ],
  });
  montar('/b/el-corte/citas/nueva?barbero=b1&hora=14:00', authFalsa(ANA));
  fireEvent.click(await screen.findByRole('radio', { name: /Corte/ }));
  fireEvent.change(screen.getByLabelText('Nombre'), { target: { value: 'Pedro' } });
  fireEvent.change(screen.getByLabelText(/^Celular/), { target: { value: '300 111 2233' } });
  fireEvent.click(screen.getByLabelText('El cliente autoriza guardar sus datos'));
  fetchFalso.mockImplementation(async () => sinRed());
  fireEvent.click(screen.getByRole('button', { name: 'Agendar cita' }));

  await screen.findByText('Guardada en el celular. Falta subirla.');
  const [p] = leerCola();
  expect(p.cita).toMatchObject({ nombre: 'Pedro', celular: '+573001112233', hora: '14:00' });
  expect(screen.getByRole('button', { name: /Pedro/ }).textContent).toContain('Por subir');
});
```

- [ ] **Step 2:** Run: `npx vitest run src/features/agenda/SinConexion.test.tsx` — Expected: FAIL.

- [ ] **Step 3: Implementar**

En `FormCita.tsx`:

1. En `Cargada`, leer `const cola = useCola();` junto a los demás hooks y el pendiente:

```ts
  const pendiente = cid
    ? undefined
    : cola.find((p) => p.clave === busqueda.get('pendiente') && p.tipo === 'crear');
```

pasar al `Formulario` `dia={conPendientes(dia.datos, barberia.id, cola)}` y `pendiente={pendiente}`.

2. `inicial` recibe el pendiente y, si lo hay, devuelve:

```ts
  if (pendiente?.tipo === 'crear') {
    const c = pendiente.cuerpo;
    return {
      servicio: c.servicio_id,
      barbero: c.barbero_id,
      minuto: null,
      nombre: c.nombre,
      apellido: c.apellido ?? '',
      celular: c.celular ?? '',
      autoriza: c.autoriza ?? false,
      nota: c.nota ?? '',
    };
  }
```

3. Antes de `enviar` en `guardar`, para una cita nueva que reintenta una rechazada, `(cuerpo as PeticionCita).sin_conexion = true` cuando `pendiente` exista (la fecha puede haber pasado).

4. Agregar `espera: 15000` a las opciones y capturar el motivo dentro de la función de fallo. Después de `enviar`:

```ts
    if (!quedo) {
      if (original || motivo?.codigo !== 'sin_conexion') return;
      olvidar();
      const { nombre, apellido, nota } = cuerpo as PeticionCita;
      const celular = f.celular.replace(/[\s()-]/g, '');
      encolar(
        {
          tipo: 'crear',
          clave,
          barberia: barberia.id,
          cuerpo: cuerpo as PeticionCita,
          cita: {
            id: idLocal(clave),
            barbero_id: turno.barbero_id,
            servicio_id: turno.servicio_id,
            fecha,
            hora: turno.hora,
            duracion_min: servicio!.duracion_min,
            servicio: servicio!.nombre,
            precio: servicio!.precio,
            nombre,
            apellido: apellido ?? '',
            nota: nota ?? '',
            celular: celular && (celular.startsWith('+') ? celular : `+57${celular}`),
            estado: 'confirmada',
            en_permiso: false,
            asiste: false,
          },
        },
        pendiente?.clave,
      );
      return volver({ aviso: 'Guardada en el celular. Falta subirla.', barbero: turno.barbero_id });
    }
    if (pendiente) resolver(pendiente.clave, quedo);
```

donde `volver(llegada: Llegada)` es `navegar(`/b/${barberia.slug}/panel?fecha=${fecha}`, { replace: true, state: llegada })`, usado también por el camino en línea. Si `celular` queda `''`, dejar el campo fuera (`|| undefined`).

5. Sin señal solo hay 7 días guardados: `const tope = otroDia(hoy, navigator.onLine ? DIAS_AGENDA : 7);` y usarlo en `elegirDia` y en el `max` del campo de fecha.

- [ ] **Step 4:** Run: `npx vitest run && npm run typecheck && npm run lint` — Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add web/src/features/agenda
git commit -m "feat: anotar citas sin conexión"
```

---

### Task 6: Lo que no se pudo guardar

**Files:**
- Create: `web/src/sinConexion/PorSubir.tsx`
- Modify: `web/src/features/agenda/Agenda.tsx`
- Test: `web/src/features/agenda/SinConexion.test.tsx`

**Interfaces:**
- Produces: `<PorSubir barberia={id} slug={slug} />`.

- [ ] **Step 1: Prueba**

```tsx
test('lo que el servidor rechazó se muestra y se puede reintentar o descartar', async () => {
  encolar({
    tipo: 'crear',
    clave: 'k1',
    barberia: '1',
    cuerpo: {} as never,
    cita: cita('local:k1', '14:00', 'Pedro', 'confirmada') as never,
    rechazo: { codigo: 'franja_ocupada' },
  });
  api();
  montar('/b/el-corte/panel', authFalsa(ANA));

  await screen.findByText('Esa hora ya la tomaron.');
  expect(screen.getByRole('link', { name: 'Elegir otra hora' }).getAttribute('href')).toBe(
    '/b/el-corte/citas/nueva?pendiente=k1&fecha=2026-12-26',
  );
  fireEvent.click(screen.getByRole('button', { name: 'Descartar' }));
  fireEvent.click(screen.getByRole('button', { name: 'Sí, descartar' }));
  expect(leerCola()).toEqual([]);
});
```

La prueba llama `asegurarDueno` implícitamente al montar; la cola sembrada se conserva porque no había dueño anterior.

- [ ] **Step 2:** Run: `npx vitest run src/features/agenda/SinConexion.test.tsx` — Expected: FAIL.

- [ ] **Step 3: `PorSubir.tsx`**

```tsx
import { CircleAlert, CloudUpload } from 'lucide-react';
import { useState } from 'react';
import { Link } from 'react-router';
import { Confirmar } from '../componentes/Confirmar';
import { hora12 } from '../features/horario/horas';
import { tituloDia } from '../features/agenda/textos';
import { descartar, useCola, type Pendiente } from './cola';
import { hoyLocal } from './copias';

const MOTIVOS: Record<string, string> = {
  franja_ocupada: 'Esa hora ya la tomaron.',
  fuera_de_horario: 'Esa hora quedó fuera del horario.',
  cita_cambio: 'La cita ya había cambiado.',
  sin_permiso: 'Ya no tienes permiso para este cambio.',
  dato_no_valido: 'El servicio, el barbero o la fecha ya no sirven.',
};

const QUE = { completada: 'Atendida', no_asistio: 'No asistió', confirmada: 'Deshacer' };

/** Cuánto falta por subir y lo que hay que resolver a mano. */
export function PorSubir({ barberia, slug }: { barberia: string; slug: string }) {
  const suyos = useCola().filter((p) => p.barberia === barberia);
  const [quitando, setQuitando] = useState<Pendiente>();
  if (!suyos.length) return null;
  const rechazados = suyos.filter((p) => p.rechazo);
  const esperan = suyos.length - rechazados.length;
  return (
    <div className="max-w-md space-y-3">
      {esperan > 0 && (
        <p role="status" className="flex items-center gap-2 font-bold text-alerta">
          <CloudUpload aria-hidden size={18} />
          {esperan === 1 ? '1 cambio por subir' : `${esperan} cambios por subir`}
        </p>
      )}
      {rechazados.map((p) => (
        <div key={p.clave} role="alert" className="tarjeta space-y-2 p-4">
          <p className="flex items-center gap-2 font-bold text-peligro">
            <CircleAlert aria-hidden size={18} />
            No se guardó
          </p>
          <p className="break-words">
            <b>
              {p.cita.nombre} {p.cita.apellido}
            </b>
            {`, ${tituloDia(p.cita.fecha, hoyLocal())}, ${hora12(p.cita.hora)}`}
            {p.tipo === 'estado' && ` · ${QUE[p.hacia as keyof typeof QUE]}`}
          </p>
          <p>{MOTIVOS[p.rechazo!.codigo] ?? 'No se pudo guardar.'}</p>
          {p.tipo === 'crear' && (
            <Link
              to={`/b/${slug}/citas/nueva?pendiente=${p.clave}&fecha=${p.cita.fecha}`}
              className="boton-principal w-full"
            >
              Elegir otra hora
            </Link>
          )}
          <button type="button" className="boton w-full" onClick={() => setQuitando(p)}>
            Descartar
          </button>
        </div>
      ))}
      {quitando && (
        <Confirmar
          titulo="Descartar el cambio"
          detalle="No se guardará. Lo que marcaste sobre esta cita también se descarta."
          si="Sí, descartar"
          confirmar={() => {
            descartar(quitando.clave);
            setQuitando(undefined);
          }}
          volver={() => setQuitando(undefined)}
        />
      )}
    </div>
  );
}
```

En `Agenda.tsx`, en `Dia`, encima del encabezado del día: `<PorSubir barberia={barberia.id} slug={barberia.slug} />`.

`descartar` de un cambio de estado rechazado quita solo ese; los siguientes sobre la misma cita quedan libres y el servidor los juzga.

- [ ] **Step 4:** Run: `npx vitest run && npm run typecheck && npm run lint` — Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add web/src
git commit -m "feat: mostrar y resolver lo que no se pudo guardar"
```

---

### Task 7: La semana guardada y los avisos de pantalla

**Files:**
- Modify: `web/src/sinConexion/useSincronizar.ts`, `web/src/componentes/Estados.tsx`, `web/src/features/agenda/Agenda.tsx`
- Test: `web/src/features/agenda/SinConexion.test.tsx`

**Interfaces:**
- Produces: `useGuardarSemana(barberia: string): void`, `useConectado(): boolean`.

- [ ] **Step 1: Pruebas**

```tsx
test('al abrir la agenda se guardan los siete días siguientes', async () => {
  const fetchFalso = api();
  montar('/b/el-corte/panel', authFalsa(ANA));
  await waitFor(() => {
    const fechas = fetchFalso.mock.calls.map(([url]) => url).filter((u) => u.includes('?fecha='));
    expect(new Set(fechas).size).toBe(8);
  });
});

test('sin red y sin copia de ese día, se puede volver a hoy', async () => {
  const fetchFalso = api();
  montar('/b/el-corte/panel', authFalsa(ANA));
  await screen.findByRole('button', { name: /Julián Rojas/ });
  fetchFalso.mockImplementation(async () => sinRed());
  vi.spyOn(navigator, 'onLine', 'get').mockReturnValue(false);
  fireEvent(window, new Event('offline'));
  expect(screen.getByText(/las citas nuevas y la asistencia suben/)).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Día siguiente' }));
  fireEvent.click(await screen.findByRole('button', { name: 'Volver a hoy' }));
  await screen.findByRole('button', { name: /Julián Rojas/ });
});
```

- [ ] **Step 2:** Run: `npx vitest run src/features/agenda/SinConexion.test.tsx` — Expected: FAIL.

- [ ] **Step 3: Implementar**

En `useSincronizar.ts`:

```ts
const CADA = 10 * 60_000;

/** Hoy y los siete días siguientes, para tenerlos si se va la señal. */
export function useGuardarSemana(barberia: string) {
  const { auth } = useSesion();
  useEffect(() => {
    const marca = `semana:${barberia}`;
    const traer = async () => {
      if (!navigator.onLine || Date.now() - (leer<number>(marca) ?? 0) < CADA) return;
      guardar(marca, Date.now());
      const base = `/barberias/${barberia}`;
      const hoy = hoyLocal();
      const rutas = [`${base}/servicios`, `${base}/barberos`].concat(
        Array.from({ length: 8 }, (_, n) => `${base}/agenda?fecha=${otroDia(hoy, n)}`),
      );
      const token = await auth.token();
      for (const ruta of rutas) guardarCopia(ruta, await pedir(ruta, token));
    };
    // Si algo falla se reintenta a la siguiente vez; lo guardado sirve igual.
    const probar = () => void traer().catch(() => quitar(marca));
    probar();
    window.addEventListener('online', probar);
    return () => window.removeEventListener('online', probar);
  }, [auth, barberia]);
}
```

En `Estados.tsx`, extraer el hook y adaptar el aviso:

```tsx
export const useConectado = () => useSyncExternalStore(suscribir, () => navigator.onLine);

const PANEL = /^\/b\/[^/]+\/(panel|citas|solicitudes|mas)/;

export function AvisoSinConexion() {
  const conectado = useConectado();
  const { pathname } = useLocation();
  if (conectado) return null;
  return (
    <p role="status" className="flex items-center gap-2 bg-superficie p-3 text-alerta">
      <WifiOff aria-hidden size={18} className="shrink-0" />
      {PANEL.test(pathname)
        ? 'Sin conexión. Ves lo guardado; las citas nuevas y la asistencia suben al volver la señal.'
        : 'Sin conexión. Lo que escribiste se conserva.'}
    </p>
  );
}
```

En `Agenda.tsx`, `Dia`: `useGuardarSemana(barberia.id);`, `const conectado = useConectado();`, mostrar `SinSenal` solo con `sinSenal && conectado`, y en el error:

```tsx
  if (dia.estado === 'error') {
    return (
      <div className="space-y-3">
        <AvisoError codigo={dia.codigo} reintentar={reintentar} />
        {pedida && (
          <button type="button" className="boton w-full" onClick={() => setBusqueda({}, { replace: true })}>
            Volver a hoy
          </button>
        )}
      </div>
    );
  }
```

- [ ] **Step 4:** Run: `npx vitest run && npm run typecheck && npm run lint` — Expected: PASS. Si una prueba existente cuenta llamadas a `fetch`, ajustarla para ignorar las de `?fecha=`.

- [ ] **Step 5: Commit**

```bash
git add web/src
git commit -m "feat: guardar la semana y avisar qué funciona sin conexión"
```

---

### Task 8: Salir con cambios pendientes

**Files:**
- Modify: `web/src/features/panel/Protegida.tsx`
- Test: `web/src/features/agenda/SinConexion.test.tsx`

- [ ] **Step 1: Prueba**

```tsx
test('salir con cambios pendientes avisa y, al confirmar, borra lo guardado', async () => {
  encolar({
    tipo: 'estado',
    clave: 'k1',
    barberia: '1',
    cita: cita('c2', '10:30', 'Julián', 'confirmada') as never,
    hacia: 'completada',
  });
  const auth = authFalsa(ANA);
  api();
  montar('/b/el-corte/mas', auth);
  fireEvent.click(await screen.findByRole('button', { name: 'Salir' }));
  expect(screen.getByText(/se pierde 1 cambio/)).toBeTruthy();
  expect(auth.salir).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole('button', { name: 'Salir y perderlo' }));
  await waitFor(() => expect(auth.salir).toHaveBeenCalled());
  expect(leerCola()).toEqual([]);
});
```

- [ ] **Step 2:** Run — Expected: FAIL.

- [ ] **Step 3: Implementar**

`Protegida.tsx`:

```tsx
  const cola = useCola();
  const [preguntando, setPreguntando] = useState(false);
```

(antes de los `return`) y:

```tsx
  const salir = () =>
    // Este celular deja de recibir los avisos y olvida la agenda antes de cerrar la sesión.
    void olvidarAvisosEquipo(() => auth.token()).finally(() => {
      borrarDatos();
      return auth.salir();
    });
  const n = cola.length;
```

El botón usa `onClick={() => (n ? setPreguntando(true) : salir())}` y debajo:

```tsx
      {preguntando && (
        <Confirmar
          titulo="Hay cambios sin subir"
          detalle={
            n === 1 ? 'Si sales ahora se pierde 1 cambio.' : `Si sales ahora se pierden ${n} cambios.`
          }
          si={n === 1 ? 'Salir y perderlo' : 'Salir y perderlos'}
          no="Quedarme"
          confirmar={salir}
          volver={() => setPreguntando(false)}
        />
      )}
```

- [ ] **Step 4:** Run: `npx vitest run && npm run typecheck && npm run lint` — Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add web/src
git commit -m "feat: advertir antes de salir con cambios sin subir"
```

---

### Task 9: Que la aplicación abra sin red

**Files:**
- Modify: `web/public/avisos-sw.js`, `web/vite.config.ts`, `web/src/features/panel/Protegida.tsx`
- Test: `web/src/avisosSw.test.ts`

**Interfaces:**
- Produces: `/precache.json` (lista de rutas) en la compilación; caché `app`.

- [ ] **Step 1: Pruebas**

En `avisosSw.test.ts`:

```ts
function cargarApp(lista: string[], guardadas: string[]) {
  const oyentes: Record<string, Oyente> = {};
  const self = {
    addEventListener: (t: string, o: Oyente) => (oyentes[t] = o),
    location: { origin: 'https://parceflow.com' },
    skipWaiting: vi.fn(),
    clients: { claim: vi.fn() },
  };
  const cache = {
    keys: async () => guardadas.map((u) => ({ url: `https://parceflow.com${u}` })),
    addAll: vi.fn(async (_: string[]) => {}),
    delete: vi.fn(async (_: string) => true),
  };
  const caches = {
    open: async () => cache,
    match: vi.fn(async (p: unknown) => (p === '/' ? new Response('app') : undefined)),
  };
  const red = vi.fn(async () => new Response(JSON.stringify(lista)));
  new Function('self', 'caches', 'fetch', codigo)(self, caches, red);
  return { oyentes, cache, red };
}

test('al instalarse guarda lo nuevo y borra lo que ya no se publica', async () => {
  const { oyentes, cache } = cargarApp(['/', '/assets/b.js'], ['/', '/assets/a.js']);
  let pendiente: Promise<unknown> = Promise.resolve();
  oyentes.install({ waitUntil: (p: Promise<unknown>) => (pendiente = p) });
  await pendiente;
  expect(cache.addAll).toHaveBeenCalledWith(['/', '/assets/b.js']);
  expect(cache.delete).toHaveBeenCalledWith('/assets/a.js');
});

test('sin red, una pantalla se abre con la guardada', async () => {
  const { oyentes, red } = cargarApp([], []);
  red.mockRejectedValue(new TypeError('sin red'));
  let respuesta: Promise<Response> | undefined;
  oyentes.fetch({
    request: { method: 'GET', mode: 'navigate', url: 'https://parceflow.com/b/x/panel' },
    respondWith: (p: Promise<Response>) => (respuesta = p),
    waitUntil: () => {},
  });
  expect(await (await respuesta!).text()).toBe('app');
});

test('la API y lo ajeno no se tocan', () => {
  const { oyentes } = cargarApp([], []);
  for (const url of ['https://parceflow.com/v1/yo', 'https://otro.com/x']) {
    const respondWith = vi.fn();
    oyentes.fetch({ request: { method: 'GET', mode: 'cors', url }, respondWith });
    expect(respondWith).not.toHaveBeenCalled();
  }
});
```

- [ ] **Step 2:** Run: `npx vitest run src/avisosSw.test.ts` — Expected: FAIL.

- [ ] **Step 3: Service worker**

En `avisos-sw.js`, cambiar el comentario inicial por `/* Recibe los avisos y guarda la aplicación para abrirla sin conexión (spec 07e). */` y agregar:

```js
const APP = 'app';

async function ponerAlDia() {
  const respuesta = await fetch('/precache.json', { cache: 'no-store' });
  if (!respuesta.ok) return;
  const lista = await respuesta.json();
  const cache = await caches.open(APP);
  const hay = (await cache.keys()).map((p) => new URL(p.url).pathname);
  // La página se vuelve a pedir siempre; los archivos con huella no cambian.
  await cache.addAll(lista.filter((ruta) => ruta === '/' || !hay.includes(ruta)));
  await Promise.all(hay.filter((ruta) => !lista.includes(ruta)).map((ruta) => cache.delete(ruta)));
}

self.addEventListener('install', (evento) => {
  evento.waitUntil(ponerAlDia().then(() => self.skipWaiting()));
});

self.addEventListener('activate', (evento) => evento.waitUntil(self.clients.claim()));

self.addEventListener('fetch', (evento) => {
  const { request } = evento;
  const url = new URL(request.url);
  if (request.method !== 'GET' || url.origin !== self.location.origin) return;
  if (url.pathname.startsWith('/v1/')) return;
  // Con red manda la red; la copia es solo para cuando no la hay.
  if (request.mode === 'navigate') {
    evento.respondWith(
      fetch(request).then(
        (respuesta) => {
          evento.waitUntil(ponerAlDia().catch(() => {}));
          return respuesta;
        },
        async () => (await caches.match('/', { cacheName: APP })) ?? Response.error(),
      ),
    );
    return;
  }
  evento.respondWith(
    caches.match(request, { cacheName: APP }).then((copia) => copia ?? fetch(request)),
  );
});
```

- [ ] **Step 4: `precache.json` y registro**

`vite.config.ts`:

```ts
/** La lista de archivos que el service worker guarda (spec 07e). */
const precache = (): Plugin => ({
  name: 'precache',
  apply: 'build',
  generateBundle(_, archivos) {
    const lista = Object.keys(archivos)
      .filter((nombre) => nombre.startsWith('assets/') && !nombre.endsWith('.map'))
      .map((nombre) => `/${nombre}`);
    this.emitFile({
      type: 'asset',
      fileName: 'precache.json',
      source: JSON.stringify(['/', ...lista]),
    });
  },
});
```

con `import { loadEnv, type Plugin } from 'vite';` y `plugins: [react(), tailwindcss(), precache()]`.

`Protegida.tsx`:

```ts
  useEffect(() => {
    // Solo compilada: en desarrollo no existe la lista y estorbaría la recarga.
    if (import.meta.env.PROD) void navigator.serviceWorker?.register('/avisos-sw.js');
  }, []);
```

- [ ] **Step 5: Comprobar**

```bash
npx vitest run && npm run typecheck && npm run lint && npm run build
node -e "console.log(require('./dist/precache.json'))"
npx wrangler@4 deploy --dry-run --env produccion
```

Expected: pruebas en verde y la lista con `/` y los archivos de `assets/`.

- [ ] **Step 6: Prueba a mano en el navegador**

Con la API local en marcha: `npx vite preview` (usa el mismo proxy de `/v1`), entrar, abrir la agenda, esperar unos segundos, cortar la red en DevTools y: recargar (abre), marcar «Atendida», anotar una cita, volver a conectar y ver que suben. Anotar lo que no se haya podido probar.

- [ ] **Step 7: Commit**

```bash
git add web/public/avisos-sw.js web/vite.config.ts web/src
git commit -m "feat: la aplicación abre sin conexión"
```

---

### Task 10: Documentación

**Files:**
- Modify: `docs/superpowers/pendientes.md`

- [ ] **Step 1:** En «Antes de producción», cambiar la fila «Trabajar sin conexión» por: `| Probar sin conexión en un Android y en un iPhone instalado: abrir sin red, marcar la asistencia, anotar una cita, que suban al volver y que un choque de hora se pueda resolver | Spec 07e, programado |`. En «Después del MVP», agregar: `| Confirmar, cancelar y reprogramar sin conexión. Se dejó fuera el 2026-12-30 | Si en el piloto hace falta | Spec 07e |`.

- [ ] **Step 2: Verificación final**

Run: `cargo test` (en `backend/`) y `npm run lint && npm test && npm run build` (en `web/`). Revisar las pantallas nuevas a 320, 360, 430 y 768 px.

- [ ] **Step 3: Commit y subir**

```bash
git add docs
git commit -m "docs: trabajar sin conexión, lo que falta probar"
git push -u origin feature/sin-conexion
```
