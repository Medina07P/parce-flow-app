# Apariencia de las páginas del cliente: plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Marca de parce-flow en las páginas del cliente y en la agenda, sin franja, y color de fondo propio por barbería.

**Architecture:** La marca es un pie común en el marco de las páginas del cliente. El color es una columna `fondo` en `barberia` que la API entrega; el navegador deriva de ella todos los tokens con una función pura y los pone en `<html>` mientras se ve la página.

**Tech Stack:** Rust (axum, sqlx, PostgreSQL con RLS), React, Vite, Tailwind 4, Vitest.

Spec: [15](../specs/2026-12-30-15-apariencia-cliente-design.md). Rama: `feature/apariencia-cliente`.

## Global Constraints

- Contraste mínimo de texto: 4,5 : 1.
- `fondo` es nulo o `#rrggbb` en minúsculas; nulo significa claro y oscuro.
- Solo cambian reserva, página del barbero y cita. Panel, acceso, administración y privacidad conservan sus colores.
- Iconos SVG o badges, nunca emojis.
- `web/` no tiene configuración de Prettier: no ejecutar Prettier.
- `.gitignore` modificado y `backend/.sqlx/` ya estaban: no van en los commits (usar `git add` con rutas).
- Si `cargo` no puede reemplazar `api.exe` porque hay una API corriendo, usar `CARGO_TARGET_DIR=target/otra`.
- PostgreSQL local en el puerto 5433.
- Los commits terminan con `Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>`.

---

### Task 1: Marca, franja y muestras

**Files:**
- Create: `web/src/componentes/PieDeMarca.tsx`
- Delete: `web/src/componentes/Franja.tsx`
- Modify: `web/src/App.tsx`, `web/src/App.test.tsx`, `web/src/features/agenda/Agenda.tsx:127`, `web/src/features/reserva/Reservar.tsx`, `web/src/features/barbero/PaginaBarbero.tsx`, `web/src/features/pagina/Muestras.tsx`, `web/src/features/pagina/paletas.ts`, `web/src/features/pagina/paletas.test.ts`, `web/src/index.css`

**Interfaces:**
- Produces: `PieDeMarca(): JSX.Element`; `PALETAS` sin la propiedad `franja`.

- [ ] **Step 1: Pruebas que fallan.** Reemplazar en `web/src/App.test.tsx` la prueba «las páginas del cliente conservan la franja» por:

```tsx
test('las páginas del cliente llevan el pie de parce-flow y no la franja', () => {
  montar('/privacidad', authFalsa(null));
  expect(screen.getByRole('contentinfo').textContent).toBe('Reservas con parce-flow');
  expect(document.querySelector('[data-franja]')).toBeNull();
});
```

En `web/src/features/agenda/Agenda.test.tsx`, dentro de la primera prueba, después de que cargue la agenda:

```tsx
expect(screen.getByText('parce-flow')).toBeTruthy();
expect(document.querySelector('[data-sin-marca]')).toBeNull();
```

- [ ] **Step 2:** `cd web && npm test -- App.test Agenda.test`. Esperado: FAIL.

- [ ] **Step 3: Implementar.** `PieDeMarca.tsx`:

```tsx
import { Logo } from './Logo';

/** La firma de parce-flow en las páginas del cliente. */
export function PieDeMarca() {
  return (
    <footer className="flex flex-wrap items-center justify-center gap-2 p-5 text-sm text-suave">
      Reservas con <Logo pequeno />
    </footer>
  );
}
```

En `Logo.tsx`, aceptar `{ pequeno }: { pequeno?: boolean }`: el `svg` mide `pequeno ? 16 : 22` y el nombre usa `pequeno ? 'text-sm' : 'text-lg'`.

En `App.tsx`, quitar `Franja` y renombrar el marco del cliente:

```tsx
/** Las páginas del cliente: arriba la marca de la barbería, al pie la de parce-flow. */
function DeCliente() {
  return (
    <>
      <Outlet />
      <PieDeMarca />
    </>
  );
}
```

En `ConMarca`, quitar `group-has-data-sin-marca/marco:hidden` del `header`, `has-data-sin-marca:pt-4` del `main` y la mitad del comentario sobre la agenda sin marca. En `Agenda.tsx` quitar el atributo `data-sin-marca`. En `Reservar.tsx` y `PaginaBarbero.tsx` borrar el `<footer>…Reservas con parce-flow</footer>`. Borrar `Franja.tsx`.

En `paletas.ts` quitar `franja` de las ocho entradas y el comentario sobre la franja. En `Muestras.tsx`, sustituir el `<span aria-hidden>` de las rayas y el recuadro del `Check` por un solo recuadro:

```tsx
<span className="flex items-center justify-between gap-1.5 peer-checked:[&_svg]:visible">
  <span aria-hidden className="grid size-9 shrink-0 place-items-center rounded-lg text-white" style={{ background: acento }}>
    <Check size={18} className="invisible" />
  </span>
  <span className="flex-1">{nombre}</span>
</span>
```

En `paletas.test.ts` borrar la prueba «la muestra de $id es la franja que se pinta». En `index.css` quitar de las reglas `data-paleta` las declaraciones `--chiva-azul`, `--chiva-rojo` y `--chiva-verde` (`--chiva-amarillo` la usan las iniciales) y corregir el comentario del bloque («solo cambia el acento»).

- [ ] **Step 4:** `cd web && npm test && npm run typecheck && npm run lint`. Esperado: PASS.
- [ ] **Step 5:** `git add web && git commit -m "feat: marca de parce-flow en las páginas del cliente y la agenda, sin franja"`

---

### Task 2: La columna `fondo` y la API

**Files:**
- Create: `backend/migrations/0013_fondo.sql`
- Modify: `backend/crates/domain/src/{pagina.rs,lib.rs}`, `backend/crates/application/src/{puertos_pagina.rs,pagina.rs,reservas.rs,enlace.rs}`, `backend/crates/infrastructure/src/postgres/{pagina.rs,publico.rs,enlace.rs}`, `backend/crates/api/src/{pagina.rs,publico.rs,enlace.rs}`, `backend/openapi.json`, `web/src/api/esquema.d.ts`
- Test: `backend/crates/api/tests/{pagina.rs,publico.rs}`, `backend/crates/infrastructure/tests/esquema_pagina.rs`, y las literales en `application/tests/{pagina.rs,enlace.rs}` e `infrastructure/tests/pagina.rs`

**Interfaces:**
- Produces: `domain::leer_fondo(&str) -> Option<Option<String>>`; `DatosPagina.fondo: Option<String>`; `CitaEnlace.fondo: Option<String>`; `fondo: string | null` en `PaginaRespuesta`, `PortadaRespuesta` y `EnlaceRespuesta`; `fondo` opcional en `PaginaPeticion`.

- [ ] **Step 1: Pruebas que fallan.**

En `api/tests/pagina.rs`: añadir `"fondo": "#1A2B3C"` a `datos()`; en `el_dueno_guarda_y_lee_su_pagina`, `assert_eq!(pagina["fondo"], "#1a2b3c");`; en `dice_que_dato_no_sirvio`:

```rust
let mut pedido = datos();
pedido["fondo"] = json!("rojo");
let cuerpo = Body::from(pedido.to_string());
let (estado, respuesta) = pedir(&app, Method::PATCH, &ruta, ANA, cuerpo).await;
assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);
assert_eq!(respuesta["campo"], "fondo");
```

En `api/tests/publico.rs`, `el_cliente_ve_la_marca_de_la_barberia`: al inicio `assert_eq!(portada["fondo"], Value::Null);`; añadir `fondo = '#102030'` al `UPDATE`, `("fondo", "#102030")` a la lista y, ya suspendida, `assert_eq!(portada["fondo"], "#102030");`.

En `infrastructure/tests/esquema_pagina.rs`, en `la_base_rechaza_lo_que_no_cabe`, añadir a la lista `"fondo = 'rojo'".to_owned()`, y sumar `fondo` al `SELECT` de `el_publico_la_lee_y_no_la_escribe`.

En `domain/src/pagina.rs`:

```rust
#[test]
fn el_fondo_es_un_color_o_nada() {
    assert_eq!(leer_fondo(""), Some(None));
    assert_eq!(leer_fondo(" #1A2b3C "), Some(Some("#1a2b3c".into())));
    for malo in ["rojo", "#123", "123456", "#12345g", "#1234567", "#ñññ"] {
        assert_eq!(leer_fondo(malo), None, "{malo}");
    }
}
```

- [ ] **Step 2:** `cd backend && cargo test -p domain`. Esperado: FAIL, `leer_fondo` no existe.

- [ ] **Step 3: Implementar.**

`0013_fondo.sql`:

```sql
-- El color de fondo propio de las páginas del cliente (spec 15). Nulo: claro y oscuro.
ALTER TABLE barberia ADD COLUMN fondo text CHECK (fondo ~ '^#[0-9a-f]{6}$');
GRANT UPDATE (fondo) ON barberia TO parce_app;
GRANT SELECT (fondo) ON barberia TO parce_publico;
```

`domain/src/pagina.rs` (y exportar `leer_fondo` en `lib.rs`, junto a `leer_mapa`):

```rust
/// `Some(None)` si está vacío; `None` si no es `#rrggbb`.
pub fn leer_fondo(texto: &str) -> Option<Option<String>> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Some(None);
    }
    let cifras = texto.strip_prefix('#')?;
    (cifras.len() == 6 && cifras.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| Some(texto.to_ascii_lowercase()))
}
```

- `puertos_pagina.rs`: `pub fondo: Option<String>,` en `DatosPagina`.
- `application/pagina.rs`, en `limpiar`: `fondo: leer_fondo(d.fondo.as_deref().unwrap_or_default()).ok_or(ErrorAcceso::DatoNoValido("fondo"))?,`
- `reservas.rs`, portada sin reservas: `fondo: local.pagina.datos.fondo,` junto a `paleta`.
- `application/enlace.rs`: `pub fondo: Option<String>,` en `CitaEnlace`.
- `postgres/pagina.rs`: `fondo` en el `SELECT`, `fondo: f.fondo`, `fondo = $10` en el `UPDATE` con `d.fondo`.
- `postgres/publico.rs`: `fondo` en el `SELECT` de `local` y `fondo: f.fondo`.
- `postgres/enlace.rs`: `n.fondo` en el `SELECT` y `fondo: f.fondo`.
- `api/pagina.rs`: `fondo: Option<String>` en `PaginaRespuesta` y `PaginaPeticion`, y en las dos conversiones.
- `api/publico.rs` y `api/enlace.rs`: `fondo: Option<String>` en la respuesta y en su `From`.
- En las literales de prueba de `application` e `infrastructure`: `fondo: None`.

- [ ] **Step 4:** En `backend/`:

```bash
sqlx migrate run
ACTUALIZAR_CONTRATO=1 cargo test -p api --test contrato
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt
cd ../web && npm run api:tipos && npm run typecheck
```

Esperado: todo PASS.

- [ ] **Step 5:** `git add backend/migrations backend/crates backend/openapi.json web/src/api/esquema.d.ts && git commit -m "feat: la barbería guarda su color de fondo"`

---

### Task 3: Los colores derivados del fondo

**Files:**
- Create: `web/src/features/pagina/fondo.ts`, `web/src/features/pagina/fondo.test.ts`
- Modify: `web/src/features/pagina/paletas.ts`, `web/src/features/pagina/paletas.test.ts`

**Interfaces:**
- Produces: `contraste(a: string, b: string): number`; `coloresDeFondo(fondo: string, paleta: string): { tema: 'claro' | 'oscuro'; variables: Record<string, string> }`; cada entrada de `PALETAS` con `acento`, `sobre`, `acentoOscuro`, `sobreOscuro`.

- [ ] **Step 1: Pruebas que fallan.** `fondo.test.ts`:

```ts
import { expect, test } from 'vitest';
import { coloresDeFondo, contraste } from './fondo';
import { PALETAS } from './paletas';

const NIVELES = ['00', '33', '66', '76', '99', 'cc', 'ff'];
const FONDOS = NIVELES.flatMap((r) => NIVELES.flatMap((g) => NIVELES.map((b) => `#${r}${g}${b}`)));

test('sobre cualquier fondo todo se lee con las ocho paletas', () => {
  const fallos: string[] = [];
  for (const fondo of FONDOS) {
    for (const { id } of PALETAS) {
      const v = coloresDeFondo(fondo, id).variables;
      const pares = [
        ...['--texto', '--suave', '--acento', '--bien', '--peligro', '--alerta'].flatMap((t) =>
          ['--fondo', '--superficie', '--superficie-2'].map((f) => [t, f]),
        ),
        ['--sobre-acento', '--acento'],
        ['--sobre-relleno', '--relleno'],
        ['--marca-texto', '--marca-fondo'],
        ['--texto', '--icono-fondo'],
      ];
      for (const [t, f] of pares) {
        if (contraste(v[t], v[f]) < 4.5) fallos.push(`${fondo} ${id} ${t}/${f}`);
      }
    }
  }
  expect(fallos).toEqual([]);
});

test('el tema sigue al color del texto', () => {
  expect(coloresDeFondo('#000000', 'chiva').tema).toBe('oscuro');
  expect(coloresDeFondo('#ffffff', 'chiva').tema).toBe('claro');
});

test('las tarjetas se distinguen incluso sobre negro y blanco puros', () => {
  for (const fondo of ['#000000', '#ffffff']) {
    expect(coloresDeFondo(fondo, 'chiva').variables['--superficie']).not.toBe(fondo);
  }
});

test('usa el acento de la paleta cuando se lee', () => {
  expect(coloresDeFondo('#ffffff', 'mora').variables['--acento']).toBe('#6b2f9c');
  expect(coloresDeFondo('#6b2f9c', 'mora').variables['--acento']).toBe('#ffffff');
});
```

En `paletas.test.ts` sustituir «el punto de $id usa su acento claro» por:

```ts
test.each(PALETAS)('$id repite los acentos de la hoja de estilos', (p) => {
  const claro = variables(p.id, false);
  const oscuro = variables(p.id, true);
  expect([color(claro, '--acento'), color(claro, '--sobre-acento')]).toEqual([p.acento, p.sobre]);
  expect([color(oscuro, '--acento'), color(oscuro, '--sobre-acento')]).toEqual([
    p.acentoOscuro,
    p.sobreOscuro,
  ]);
});
```

- [ ] **Step 2:** `cd web && npm test -- pagina/`. Esperado: FAIL.

- [ ] **Step 3: Implementar.** En `paletas.ts`, cada entrada queda `{ id, nombre, acento, sobre, acentoOscuro, sobreOscuro }`:

| id | acento | sobre | acentoOscuro | sobreOscuro |
|---|---|---|---|---|
| chiva | #1f3fb8 | #ffffff | #ffc21a | #16130a |
| cafetal | #146c43 | #ffffff | #6fdca6 | #0c2417 |
| guayacan | #855600 | #ffffff | #ffd34d | #231a00 |
| caribe | #00647a | #ffffff | #6bdcec | #05242b |
| mora | #6b2f9c | #ffffff | #cfaaf7 | #221036 |
| corozo | #a81f2d | #ffffff | #ffa0a6 | #2b080c |
| orquidea | #a02269 | #ffffff | #ffa3ce | #2e081c |
| carbon | #2b2f38 | #ffffff | #e6e9f0 | #16181d |

`fondo.ts`:

```ts
/** Los colores de una página del cliente a partir de su fondo (spec 15, §3). Sin efectos. */
import { PALETAS } from './paletas';

const NEGRO = '#000000';
const BLANCO = '#ffffff';
const MINIMO = 4.5;

const canales = (hex: string) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));

function luminancia(hex: string) {
  const [r, g, b] = canales(hex).map((v) => {
    const c = v / 255;
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export function contraste(a: string, b: string) {
  const [alta, baja] = [luminancia(a), luminancia(b)].sort((x, y) => y - x);
  return (alta + 0.05) / (baja + 0.05);
}

/** `parte` va de 0 (todo `a`) a 1 (todo `b`). */
function mezclar(a: string, b: string, parte: number) {
  const otros = canales(b);
  return `#${canales(a)
    .map((v, i) => Math.round(v + (otros[i] - v) * parte).toString(16).padStart(2, '0'))
    .join('')}`;
}

export function coloresDeFondo(fondo: string, paleta: string) {
  const texto = contraste(fondo, BLANCO) >= contraste(fondo, NEGRO) ? BLANCO : NEGRO;
  const oscuro = texto === BLANCO;
  const contrario = oscuro ? NEGRO : BLANCO;
  // Las tarjetas van hacia el texto mientras se siga leyendo; si no, hacia el lado contrario.
  const superficie = (parte: number) => {
    const hacia = mezclar(fondo, texto, parte);
    return contraste(texto, hacia) >= MINIMO ? hacia : mezclar(fondo, contrario, parte);
  };
  const superficies = [superficie(0.08), superficie(0.14)];
  const siSeLee = (color: string) =>
    [fondo, ...superficies].every((f) => contraste(color, f) >= MINIMO) ? color : texto;

  const p = PALETAS.find((x) => x.id === paleta) ?? PALETAS[0];
  const deLaPaleta = oscuro ? p.acentoOscuro : p.acento;
  const acento = siSeLee(deLaPaleta);
  const sobre = acento === deLaPaleta ? (oscuro ? p.sobreOscuro : p.sobre) : contrario;
  const marca = p.id === 'chiva' ? ['#ffc21a', '#16130a'] : [acento, sobre];

  return {
    tema: oscuro ? ('oscuro' as const) : ('claro' as const),
    variables: {
      '--fondo': fondo,
      '--texto': texto,
      '--superficie': superficies[0],
      '--superficie-2': superficies[1],
      '--icono-fondo': superficies[1],
      '--borde': mezclar(fondo, texto, 0.22),
      '--suave': siSeLee(mezclar(texto, fondo, 0.25)),
      '--acento': acento,
      '--sobre-acento': sobre,
      '--relleno': acento,
      '--sobre-relleno': sobre,
      '--marca-fondo': marca[0],
      '--marca-texto': marca[1],
      '--bien': siSeLee(oscuro ? '#6fdca6' : '#146c43'),
      '--alerta': siSeLee(oscuro ? '#ffc763' : '#141414'),
      '--peligro': siSeLee(oscuro ? '#ff9a9f' : '#b3232f'),
    },
  };
}
```

- [ ] **Step 4:** `cd web && npm test && npm run typecheck && npm run lint`. Esperado: PASS. Si la rejilla encuentra un par bajo 4,5, corregir la regla, no la prueba.
- [ ] **Step 5:** `git add web/src && git commit -m "feat: colores derivados del fondo de la barbería"`

---

### Task 4: Pintar el fondo y elegirlo

**Files:**
- Create: `web/src/features/pagina/ElegirFondo.tsx`
- Modify: `web/src/features/pagina/{usePaleta.ts,MiPagina.tsx,MiPagina.test.tsx}`, `web/src/features/reserva/{Encabezado.tsx,Reservar.tsx,Reservar.test.tsx}`, `web/src/features/barbero/PaginaBarbero.tsx`, `web/src/features/cita/Cita.tsx`, `web/src/componentes/Mensaje.tsx`, `web/e2e/datos.ts`, `docs/superpowers/specs/2026-12-25-plan-maestro-design.md`

**Interfaces:**
- Consumes: `coloresDeFondo` (Task 3), `fondo` de la API (Task 2).
- Produces: `usePaleta(paleta?: string, fondo?: string | null)`; `Encabezado({ nombre, logo, fondo })`; `ElegirFondo({ valor, cambiar }: { valor: string; cambiar: (fondo: string) => void })`, donde `''` es claro y oscuro.

- [ ] **Step 1: Pruebas que fallan.** En `Reservar.test.tsx`, junto a «muestra la página de la barbería con su paleta», copiar su preparación con `fondo: '#102030'` en los datos y comprobar:

```tsx
const raiz = document.documentElement;
await waitFor(() => expect(raiz.style.getPropertyValue('--fondo')).toBe('#102030'));
expect(raiz.dataset.tema).toBe('oscuro');
expect(screen.queryByRole('group', { name: 'Tema' })).toBeNull();
cleanup();
expect(raiz.style.getPropertyValue('--fondo')).toBe('');
expect(raiz.dataset.tema).toBe('claro');
```

En `MiPagina.test.tsx`: `fondo: null` en `PAGINA`, `fondo: null` en el cuerpo esperado de la primera prueba, y:

```tsx
test('el dueño pone su color de fondo y puede volver a claro y oscuro', async () => {
  const falsa = api({ [`PATCH ${RUTA}`]: [200, PAGINA] });
  montar('/b/el-corte/mi-pagina', authFalsa(ANA));

  fireEvent.click(await screen.findByRole('radio', { name: 'Mi color' }));
  fireEvent.change(screen.getByLabelText('Color de fondo'), { target: { value: '#102030' } });
  fireEvent.click(screen.getByRole('button', { name: 'Guardar página' }));
  await screen.findByText('Página guardada.');
  const [, opciones] = falsa.mock.calls.find(([, o]) => o?.method === 'PATCH')!;
  expect(JSON.parse(opciones!.body as string).fondo).toBe('#102030');

  fireEvent.click(screen.getByRole('radio', { name: 'Claro y oscuro' }));
  expect(screen.queryByLabelText('Color de fondo')).toBeNull();
});
```

- [ ] **Step 2:** `cd web && npm test -- Reservar MiPagina`. Esperado: FAIL.

- [ ] **Step 3: Implementar.** `usePaleta.ts`:

```ts
import { useEffect } from 'react';
import { aplicarTema, leerTema } from '../../tema/tema';
import { coloresDeFondo } from './fondo';

/** Pinta los colores de la barbería mientras se ve su página; al salir, vuelven los de la persona. */
export function usePaleta(paleta?: string, fondo?: string | null) {
  useEffect(() => {
    if (!paleta) return;
    const raiz = document.documentElement;
    raiz.dataset.paleta = paleta;
    const propio = fondo && /^#[0-9a-f]{6}$/.test(fondo) ? coloresDeFondo(fondo, paleta) : null;
    if (propio) {
      raiz.dataset.tema = propio.tema;
      for (const [nombre, valor] of Object.entries(propio.variables)) {
        raiz.style.setProperty(nombre, valor);
      }
    }
    return () => {
      delete raiz.dataset.paleta;
      if (!propio) return;
      for (const nombre of Object.keys(propio.variables)) raiz.style.removeProperty(nombre);
      aplicarTema(leerTema());
    };
  }, [paleta, fondo]);
}
```

En `index.css`, los tokens de `body` ya salen de estas variables; no cambia.

`Encabezado.tsx`: prop `fondo?: string | null` y `{!fondo && <ControlTema />}`. En `Reservar.tsx`, `PaginaBarbero.tsx` y `Cita.tsx`: `usePaleta(datos?.paleta, datos?.fondo)` y `fondo={datos?.fondo}` en `Encabezado`.

`ElegirFondo.tsx`:

```tsx
const INICIAL = '#1f2a44';

/** Claro y oscuro, o un color propio. `''` significa claro y oscuro. */
export function ElegirFondo({ valor, cambiar }: { valor: string; cambiar: (fondo: string) => void }) {
  return (
    <fieldset className="space-y-2">
      <legend className="font-bold">Fondo de tu página</legend>
      {[
        { nombre: 'Claro y oscuro', propio: false },
        { nombre: 'Mi color', propio: true },
      ].map(({ nombre, propio }) => (
        <label key={nombre} className="flex min-h-11 cursor-pointer items-center gap-3">
          <input
            type="radio"
            name="fondo"
            className="size-5 accent-(--relleno)"
            checked={Boolean(valor) === propio}
            onChange={() => cambiar(propio ? INICIAL : '')}
          />
          {nombre}
        </label>
      ))}
      {valor && (
        <label className="flex items-center gap-3 font-bold">
          Color de fondo
          <input
            type="color"
            className="h-12 w-20 cursor-pointer rounded-xl border-2 border-borde bg-superficie p-1"
            value={valor}
            onChange={(e) => cambiar(e.target.value)}
          />
        </label>
      )}
    </fieldset>
  );
}
```

En `MiPagina.tsx`: `fondo: inicial.fondo ?? ''` en el estado, `fondo: oNada(datos.fondo)` en el cuerpo y, tras `Muestras`, `<ElegirFondo valor={datos.fondo} cambiar={(fondo) => cambiar({ fondo })} />`.

En `Mensaje.tsx`, junto a `paleta`: `fondo: 'Ese color no sirve. Elige otro.',`.

En `e2e/datos.ts`: `fondo: null` donde va `paleta` en los tres juegos de datos.

- [ ] **Step 4:** `cd web && npm test && npm run typecheck && npm run lint && npx playwright test pantallas`. Esperado: PASS.
- [ ] **Step 5: Revisión en el navegador.** En http://localhost:5173, con la API recompilada y reiniciada: poner un fondo oscuro, uno claro y uno de tono medio en «Mi página» y revisar reserva, barbero y cita a 360 px; volver al panel y comprobar que sigue con su tema.
- [ ] **Step 6:** En el plan maestro, cambiar «(en revisión; antes de producción)» del spec 15 por «(aprobado; antes de producción)», y en el spec 15 el estado por «aprobado el 2026-12-30». `git add web docs && git commit -m "feat: el dueño elige el color de fondo de su página"`
