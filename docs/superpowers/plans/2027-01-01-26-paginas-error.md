# Páginas de error y 404: plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax.

**Goal:** que una dirección que no existe muestre su propia página y que un fallo al pintar muestre «Algo falló» con salida, en vez de redirigir sin avisar o dejar la página en blanco.

**Architecture:** dos componentes en `web/src/componentes/`. La ruta `*` pinta `NoEncontrada`; un límite de errores de React (`LimiteDeErrores`) envuelve `<Routes>` dentro del enrutador y se limpia cuando cambia `location.key`.

**Tech Stack:** React 19, React Router 8, Vitest, Playwright.

Spec: `docs/superpowers/specs/2027-01-01-26-paginas-error-design.md`.

## Global Constraints

- Solo `web/`: sin cambios en la API, la base de datos ni el Worker.
- Textos: «No encontramos esta página» con «Ir al inicio»; «Algo falló» con «Recargar» e «Ir al inicio».
- «Algo falló» no muestra el mensaje del error ni la traza.
- Interfaz en español, de tú; sin emojis. 360 px y controles de al menos 44 px.
- No formatear `web/` con Prettier.
- Rama `feature/paginas-error` desde `origin/develop`; se sube una sola vez. El commit de la cabeza no lleva `[skip ci]`, o GitHub se salta las pruebas.
- Cada commit termina con `Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>`.

## Archivos

| Archivo | Qué hace |
|---|---|
| `web/src/componentes/NoEncontrada.tsx` (nuevo) | La página 404, con `noindex` |
| `web/src/componentes/LimiteDeErrores.tsx` (nuevo) | El límite de errores y la pantalla «Algo falló» |
| `web/src/componentes/paginasDeError.test.tsx` (nuevo) | Pruebas de las dos pantallas, montadas con las rutas reales |
| `web/src/App.tsx` | Usa los dos componentes |
| `web/e2e/vitrina.tsx`, `web/e2e/pantallas.spec.ts` | Las dos pantallas en la revisión de tamaños |
| `docs/superpowers/pendientes.md` | El HTTP 404 aplazado |

El encabezado con la marca de la página 404 ya lo pone `ConMarca`, donde está la ruta `*`. «Algo falló» reemplaza también ese encabezado, así que trae el suyo: solo el logo, que no depende de ningún estado.

---

### Task 1: La página que no existe

**Files:**
- Create: `web/src/componentes/NoEncontrada.tsx`
- Create: `web/src/componentes/paginasDeError.test.tsx`
- Modify: `web/src/App.tsx` (import de `Navigate` y ruta `*`)

**Interfaces:**
- Consumes: `Aviso({ titulo, children })` de `componentes/Estados`; `Rutas` de `App`; `authFalsa` de `pruebas/montar`.
- Produces: `export function NoEncontrada()`.

- [ ] **Step 1: prueba que falla**, en `web/src/componentes/paginasDeError.test.tsx`:

```tsx
import { fireEvent, render, screen } from '@testing-library/react';
import { MemoryRouter, useLocation } from 'react-router';
import { expect, test } from 'vitest';
import { Rutas } from '../App';
import { authFalsa } from '../pruebas/montar';
import { ProveedorSesion } from '../sesion/contexto';

function Direccion() {
  return <p data-testid="direccion">{useLocation().pathname}</p>;
}

function abrir(ruta: string) {
  render(
    <ProveedorSesion auth={authFalsa(null)}>
      <MemoryRouter initialEntries={[ruta]}>
        <Rutas />
        <Direccion />
      </MemoryRouter>
    </ProveedorSesion>,
  );
}

const robots = () => document.querySelector('meta[name="robots"]')?.getAttribute('content');

test('una dirección desconocida muestra su página, no cambia y pide no indexarse', () => {
  abrir('/no-existe');
  expect(screen.getByRole('heading', { name: 'No encontramos esta página' })).toBeTruthy();
  expect(screen.getByTestId('direccion').textContent).toBe('/no-existe');
  expect(robots()).toBe('noindex');

  fireEvent.click(screen.getByRole('link', { name: 'Ir al inicio' }));
  expect(screen.getByTestId('direccion').textContent).toBe('/');
  expect(robots()).toBeUndefined();
});
```

- [ ] **Step 2: comprobar que falla.** En `web/`: `npx vitest run src/componentes/paginasDeError.test.tsx`. Esperado: FAIL, no encuentra el encabezado.

- [ ] **Step 3: `web/src/componentes/NoEncontrada.tsx`:**

```tsx
import { Link } from 'react-router';
import { Aviso } from './Estados';

/** La dirección se conserva para que se vea qué se abrió (spec 26). */
export function NoEncontrada() {
  return (
    <Aviso titulo="No encontramos esta página">
      {/* React lo sube al `<head>` y lo quita al salir. */}
      <meta name="robots" content="noindex" />
      <Link to="/" className="boton-principal w-full">
        Ir al inicio
      </Link>
    </Aviso>
  );
}
```

- [ ] **Step 4: en `web/src/App.tsx`**, cambiar el import de la primera línea, agregar el del componente y cambiar la ruta:

```tsx
import { BrowserRouter, Outlet, Route, Routes } from 'react-router';
import { NoEncontrada } from './componentes/NoEncontrada';
```

```tsx
          <Route path="*" element={<NoEncontrada />} />
```

- [ ] **Step 5: comprobar que pasa.** `npx vitest run src/componentes/paginasDeError.test.tsx`. Esperado: 1 passed.

- [ ] **Step 6: commit.**

```bash
git add web/src/componentes/NoEncontrada.tsx web/src/componentes/paginasDeError.test.tsx web/src/App.tsx
git commit -m "feat: página propia para las direcciones que no existen" -m "Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>"
```

### Task 2: «Algo falló»

**Files:**
- Create: `web/src/componentes/LimiteDeErrores.tsx`
- Modify: `web/src/componentes/paginasDeError.test.tsx`
- Modify: `web/src/App.tsx` (función `Rutas`)

**Interfaces:**
- Consumes: `Aviso`, `Logo`, `abrir(ruta)` de la prueba de la Task 1.
- Produces: `export function LimiteDeErrores({ children }: { children: ReactNode })`; debe ir dentro de un enrutador.

- [ ] **Step 1: pruebas que fallan.** Dos pantallas reales se cambian por unas que fallan a pedido. En `paginasDeError.test.tsx`, cambiar el import de `vitest` y agregar, después de los imports:

```tsx
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
```

```tsx
const roto = vi.hoisted(() => ({ privacidad: true, inicio: false }));

vi.mock('../features/reserva/Privacidad', () => ({
  Privacidad: () => {
    if (roto.privacidad) throw new Error('detalle interno');
    return <h1>Privacidad</h1>;
  },
}));
vi.mock('../features/presentacion/Presentacion', () => ({
  Presentacion: () => {
    if (roto.inicio) throw new Error('detalle interno');
    return <h1>Presentación</h1>;
  },
}));

// React escribe en la consola los errores que el límite atrapa.
beforeEach(() => {
  vi.spyOn(console, 'error').mockImplementation(() => {});
});
afterEach(() => {
  vi.restoreAllMocks();
  roto.inicio = false;
});
```

Y al final:

```tsx
test('un fallo al pintar muestra «Algo falló» y al navegar se ve normal', async () => {
  abrir('/privacidad');
  expect(screen.getByRole('heading', { name: 'Algo falló' })).toBeTruthy();
  expect(screen.getByRole('button', { name: 'Recargar' })).toBeTruthy();
  expect(screen.getByText('parce-flow')).toBeTruthy();
  expect(screen.queryByText(/detalle interno/)).toBeNull();

  fireEvent.click(screen.getByRole('link', { name: 'Ir al inicio' }));
  expect(await screen.findByRole('heading', { name: 'Presentación' })).toBeTruthy();
});

test('«Ir al inicio» también sirve cuando lo que falló fue el inicio', async () => {
  roto.inicio = true;
  abrir('/');
  expect(await screen.findByRole('heading', { name: 'Algo falló' })).toBeTruthy();

  roto.inicio = false;
  fireEvent.click(screen.getByRole('link', { name: 'Ir al inicio' }));
  expect(await screen.findByRole('heading', { name: 'Presentación' })).toBeTruthy();
});
```

- [ ] **Step 2: comprobar que fallan.** `npx vitest run src/componentes/paginasDeError.test.tsx`. Esperado: las dos nuevas en FAIL con «detalle interno».

- [ ] **Step 3: `web/src/componentes/LimiteDeErrores.tsx`:**

```tsx
import { Component, type ReactNode } from 'react';
import { Link, useLocation } from 'react-router';
import { Aviso } from './Estados';
import { Logo } from './Logo';

/** Reemplaza toda la pantalla: no usa la sesión ni ningún otro estado que pueda estar roto. */
function AlgoFallo() {
  return (
    <div className="mx-auto max-w-md">
      <header className="p-4">
        <Logo />
      </header>
      <main className="px-4 pb-8">
        <Aviso titulo="Algo falló">
          <button
            type="button"
            className="boton-principal w-full"
            onClick={() => window.location.reload()}
          >
            Recargar
          </button>
          <Link to="/" className="boton w-full">
            Ir al inicio
          </Link>
        </Aviso>
      </main>
    </div>
  );
}

class Limite extends Component<{ visita: string; children: ReactNode }, { fallo: boolean }> {
  state = { fallo: false };

  static getDerivedStateFromError() {
    return { fallo: true };
  }

  componentDidUpdate(antes: { visita: string }, estadoAntes: { fallo: boolean }) {
    // Solo si ya estaba a la vista: si la pantalla nueva es la que falla, no se reintenta.
    if (estadoAntes.fallo && antes.visita !== this.props.visita) this.setState({ fallo: false });
  }

  render() {
    return this.state.fallo ? <AlgoFallo /> : this.props.children;
  }
}

export function LimiteDeErrores({ children }: { children: ReactNode }) {
  // `key` cambia en cada navegación, aun a la misma dirección: así «Ir al inicio» reintenta.
  return <Limite visita={useLocation().key}>{children}</Limite>;
}
```

- [ ] **Step 4: en `web/src/App.tsx`**, importar y envolver las rutas. Los dos avisos quedan fuera:

```tsx
import { LimiteDeErrores } from './componentes/LimiteDeErrores';
```

```tsx
export function Rutas() {
  return (
    <>
      <AvisoSinConexion />
      <AvisoInstalar />
      <LimiteDeErrores>
        <Routes>
          {/* las rutas de siempre, sin cambios salvo un nivel más de sangría */}
        </Routes>
      </LimiteDeErrores>
    </>
  );
}
```

- [ ] **Step 5: comprobar que pasan.** `npx vitest run src/componentes/paginasDeError.test.tsx`. Esperado: 3 passed.

- [ ] **Step 6: commit.**

```bash
git add web/src/componentes/LimiteDeErrores.tsx web/src/componentes/paginasDeError.test.tsx web/src/App.tsx
git commit -m "feat: pantalla «Algo falló» cuando una pantalla no se puede pintar" -m "Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>"
```

### Task 3: Tamaños, pendientes y verificación

**Files:**
- Modify: `web/e2e/vitrina.tsx`
- Modify: `web/e2e/pantallas.spec.ts`
- Modify: `docs/superpowers/pendientes.md`

**Interfaces:**
- Consumes: `LimiteDeErrores`.
- Produces: el parámetro `falla` de la vitrina y `Pantalla.falla?: boolean`.

- [ ] **Step 1: en `web/e2e/vitrina.tsx`**, importar y pintar la pantalla de fallo a pedido:

```tsx
import { LimiteDeErrores } from '../src/componentes/LimiteDeErrores';
```

```tsx
/** Una pantalla que no se puede pintar, para revisar «Algo falló». */
function Rota(): never {
  throw new Error('Fallo de prueba');
}
```

```tsx
    <MemoryRouter initialEntries={[parametros.get('ruta') ?? '/']}>
      {parametros.has('falla') ? (
        <LimiteDeErrores>
          <Rota />
        </LimiteDeErrores>
      ) : (
        <Rutas />
      )}
    </MemoryRouter>
```

- [ ] **Step 2: en `web/e2e/pantallas.spec.ts`**, cuatro cambios.

En `interface Pantalla`:

```ts
  /** Una pantalla que se rompe al pintarse. */
  falla?: boolean;
```

Al final de `PANTALLAS`, para no correr la numeración de las demás:

```ts
  { ruta: '/no-existe', sinSesion: true },
  { ruta: '/no-existe' },
  { ruta: '/', falla: true },
```

En el bucle:

```ts
  const { ruta, caso = 'dueno', sinSesion, antes, falla } = pantalla;
  test(`${i + 1}. ${ruta} (${caso}${antes ? ', completa' : ''}${falla ? ', falla' : ''}) cabe en todas las pantallas`, async ({
```

Y en el `page.goto`:

```ts
        await page.goto(
          `/e2e/vitrina.html?ruta=${encodeURIComponent(ruta)}${sinSesion ? '&sin-sesion' : ''}${falla ? '&falla' : ''}`,
        );
```

- [ ] **Step 3: revisar los tamaños.** `npx playwright test e2e/pantallas.spec.ts`. Esperado: todas pasan.

- [ ] **Step 4: en `docs/superpowers/pendientes.md`**, agregar en la tabla de «Siguiente»:

```markdown
| Responder con HTTP 404 en las direcciones que no existen | Spec 26: la página se muestra, pero el Worker sigue contestando 200 |
```

- [ ] **Step 5: verificación completa.** En `web/`: `npm run lint`, `npm test`, `npm run build`. Esperado: los tres sin errores. `backend/` no cambia.

- [ ] **Step 6: commit**, sin `[skip ci]` porque es la cabeza de la rama.

```bash
git add web/e2e/vitrina.tsx web/e2e/pantallas.spec.ts docs/superpowers/pendientes.md
git commit -m "test: revisar en todos los tamaños las páginas de error" -m "Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>"
```

- [ ] **Step 7: subir una vez** (`git push -u origin feature/paginas-error`) y entregar el título y la descripción del pull request.
