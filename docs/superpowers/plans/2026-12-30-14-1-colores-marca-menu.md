# Spec 14, tanda 1: colores, logo, componentes base y barra inferior

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** La aplicación se ve negra y dorada, con el logo nuevo y la barra inferior nueva, sin cambiar ninguna función.

**Architecture:** Todo el color sale de variables en `web/src/index.css`. Se separan los rellenos (`--relleno`, amarillo en el panel; el acento de la barbería en sus páginas) del texto destacado (`--acento`). La franja pasa a ser solo de las páginas del cliente.

**Tech Stack:** React, Tailwind CSS v4, lucide-react, Vitest, Playwright.

## Global Constraints

- Spec: `docs/superpowers/specs/2026-12-30-14-rediseno-panel-design.md`. Prototipo: `docs/prototipos/14/index.html`.
- En tema claro el amarillo nunca es color de texto.
- Controles de al menos 44 px. Iconos SVG, nunca emojis.
- En `web/` Prettier no tiene configuración: no ejecutarlo; escribir con el estilo del archivo.
- Rama `feature/rediseno-base` desde `origin/develop` (después de integrar `feature/spec-rediseno`, o desde ella). El usuario hace el PR.
- Los comandos se ejecutan en `web/`.
- El usar `frontend-design` e `impeccable` al implementar es regla del usuario.

---

### Task 1: Colores del panel y de los clientes

**Files:**
- Modify: `web/src/index.css`
- Modify: `web/src/componentes/campos.tsx` (interruptor)
- Modify: `docs/superpowers/specs/2026-12-30-14-rediseno-panel-design.md` (§2)
- Test: `web/src/features/pagina/paletas.test.ts`

**Interfaces:**
- Produces: variables CSS `--relleno`, `--sobre-relleno`, `--superficie-2`, `--icono-fondo`; clases de Tailwind `bg-relleno`, `border-relleno`, `text-sobre-relleno`, `bg-superficie-2`, `bg-icono-fondo`; utilidad `tarjeta`.

- [ ] **Step 1: Escribir la prueba que falla**

En `paletas.test.ts`, dentro de `variables()`, agregar el bloque de cualquier paleta antes del que excluye a chiva:

```ts
    ...bloque(':root[data-paleta]'),
    ...(paleta === 'chiva' ? {} : bloque(":root[data-paleta]:not([data-paleta='chiva'])")),
```

En la lista de pares de `'%s se lee en %s'`, agregar:

```ts
      ['--sobre-relleno', '--relleno'],
```

Al final del archivo, agregar:

```ts
test.each(['claro', 'oscuro'] as const)('el panel se lee en %s', (tema) => {
  const v = {
    ...bloque(':root'),
    ...(tema === 'oscuro' ? bloque(":root[data-tema='oscuro']") : {}),
  };
  for (const [texto, fondo] of [
    ['--texto', '--fondo'],
    ['--texto', '--superficie-2'],
    ['--suave', '--superficie'],
    ['--suave', '--superficie-2'],
    ['--acento', '--superficie'],
    ['--texto', '--icono-fondo'],
    ['--sobre-relleno', '--relleno'],
  ]) {
    const razon = contraste(color(v, texto), color(v, fondo));
    expect(razon, `${texto} sobre ${fondo}`).toBeGreaterThanOrEqual(4.5);
  }
});

test('el panel usa los colores del spec 14', () => {
  const claro = bloque(':root');
  const oscuro = bloque(":root[data-tema='oscuro']");
  expect([claro['--fondo'], claro['--acento'], claro['--relleno']]).toEqual([
    '#f4f4f2',
    '#141414',
    '#ffc21a',
  ]);
  expect([oscuro['--fondo'], oscuro['--superficie'], oscuro['--acento']]).toEqual([
    '#0b0b0c',
    '#18181a',
    '#ffc21a',
  ]);
});
```

- [ ] **Step 2: Ver que falla**

Run: `npx vitest run src/features/pagina/paletas.test.ts`
Expected: FAIL (`--relleno` y `--superficie-2` no existen).

- [ ] **Step 3: Cambiar las variables**

En `index.css`, reemplazar los dos primeros bloques `:root` (claro y oscuro) por:

```css
/* Spec 14: negro y dorado. Las paletas de las barberías van más abajo y solo tocan sus páginas. */
:root {
  color-scheme: light;
  --fondo: #f4f4f2;
  --superficie: #ffffff;
  --superficie-2: #ebebe8;
  --texto: #141414;
  --suave: #55555a;
  --borde: #dadad5;
  --acento: #141414;
  --sobre-acento: #ffffff;
  --relleno: #ffc21a;
  --sobre-relleno: #16130a;
  --icono-fondo: #ffefc2;
  --bien: #146c43;
  --alerta: #8a4b00;
  --peligro: #b3232f;
  --chiva-amarillo: #ffc21a;
  --chiva-rojo: #e0393e;
  --chiva-verde: #168a5f;
  --chiva-azul: #1f3fb8;
}

:root[data-tema='oscuro'] {
  color-scheme: dark;
  --fondo: #0b0b0c;
  --superficie: #18181a;
  --superficie-2: #242427;
  --texto: #f6f6f4;
  --suave: #adadb2;
  --borde: #333337;
  --acento: #ffc21a;
  --sobre-acento: #16130a;
  --icono-fondo: #242427;
  --bien: #6fdca6;
  --alerta: #ffc763;
  --peligro: #ff9a9f;
  --chiva-azul: #6d8bff;
}
```

En `@theme inline`, agregar:

```css
  --color-superficie-2: var(--superficie-2);
  --color-relleno: var(--relleno);
  --color-sobre-relleno: var(--sobre-relleno);
  --color-icono-fondo: var(--icono-fondo);
```

Reemplazar `boton-principal` y agregar `tarjeta` después:

```css
@utility boton-principal {
  @apply boton border-relleno bg-relleno text-sobre-relleno;
}

@utility tarjeta {
  @apply rounded-[1.375rem] bg-superficie shadow-[0_1px_3px_rgb(20_20_20/0.1)];
}
```

En `interruptor`, cambiar `checked:bg-acento` por `checked:bg-relleno` y `checked:after:bg-sobre-acento` por `checked:after:bg-sobre-relleno` (se conserva `checked:border-acento`). Hacer el mismo cambio en la clase del `input` de `Interruptor` en `componentes/campos.tsx`.

Debajo del comentario del spec 13, cambiar `--marca-texto: #16213a` por `--marca-texto: #16130a` y agregar, antes de `:root[data-paleta='cafetal']`:

```css
/* En sus páginas, los botones van con el color de la barbería, no con el amarillo del panel. */
:root[data-paleta] { --relleno: var(--acento); --sobre-relleno: var(--sobre-acento); }
:root[data-paleta='chiva'] { --acento:#1f3fb8; --sobre-acento:#ffffff; }
:root[data-paleta='chiva'][data-tema='oscuro'] { --acento:#ffc21a; --sobre-acento:#16130a; }
```

- [ ] **Step 4: Ver que pasa**

Run: `npx vitest run src/features/pagina/paletas.test.ts`
Expected: PASS.

- [ ] **Step 5: Anotar los nombres en el spec**

En §2 del spec 14, renombrar en la tabla `--marca-fondo` a `--relleno` y `--marca-texto` a `--sobre-relleno`, y agregar al final de la lista: «En las páginas del cliente, `--relleno` es el acento de la barbería».

- [ ] **Step 6: Commit**

```bash
git add src/index.css src/componentes/campos.tsx src/features/pagina/paletas.test.ts ../docs/superpowers/specs/2026-12-30-14-rediseno-panel-design.md
git commit -m "feat: colores negro y dorado del panel"
```

---

### Task 2: Logo, y la franja solo para los clientes

**Files:**
- Create: `web/src/componentes/Logo.tsx`
- Create: `web/src/App.test.tsx`
- Modify: `web/src/App.tsx`

**Interfaces:**
- Consumes: ninguna.
- Produces: `Logo(): JSX.Element`; `Franja` marcada con `data-franja`.

- [ ] **Step 1: Escribir la prueba que falla** (`web/src/App.test.tsx`)

```tsx
import { screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { authFalsa, montar } from './pruebas/montar';

test('el acceso lleva el logo de parce-flow y no la franja', () => {
  montar('/entrar', authFalsa(null));
  expect(screen.getByText('parce-flow')).toBeTruthy();
  expect(document.querySelector('[data-franja]')).toBeNull();
});

test('las páginas del cliente conservan la franja', () => {
  montar('/privacidad', authFalsa(null));
  expect(document.querySelector('[data-franja]')).not.toBeNull();
});
```

- [ ] **Step 2: Ver que falla**

Run: `npx vitest run src/App.test.tsx`
Expected: FAIL (el texto está partido en tres nodos y la franja no tiene `data-franja`).

- [ ] **Step 3: Implementar**

`web/src/componentes/Logo.tsx`:

```tsx
/** La marca de parce-flow: tres barras de la chiva. No cambia con la paleta de ninguna barbería. */
export function Logo() {
  return (
    <span className="flex items-center gap-2">
      <svg aria-hidden="true" width="22" height="22" viewBox="0 0 22 22">
        <rect x="1" y="3" width="20" height="4" rx="2" fill="#ffc21a" />
        <rect x="1" y="9" width="14" height="4" rx="2" fill="#6d8bff" />
        <rect x="1" y="15" width="8" height="4" rx="2" fill="#e0393e" />
      </svg>
      <span className="font-titulo text-lg font-extrabold tracking-tight">parce-flow</span>
    </span>
  );
}
```

En `componentes/Franja.tsx`, agregar `data-franja` al `<svg>`.

En `App.tsx`: importar `Logo`; en `ConMarca`, reemplazar el `<span>` de `parce-flow` por `<Logo />`; quitar `<Franja />` de `Rutas`; agregar el marco de los clientes y agrupar sus cuatro rutas:

```tsx
/** Las páginas del cliente llevan la franja con los colores de su barbería. */
function ConFranja() {
  return (
    <>
      <Franja />
      <Outlet />
    </>
  );
}
```

```tsx
        <Route element={<ConFranja />}>
          <Route path="/b/:slug" element={<Reservar />} />
          <Route path="/b/:slug/con/:barbero" element={<PaginaBarbero />} />
          <Route path="/c" element={<Cita />} />
          <Route path="/privacidad" element={<Privacidad />} />
        </Route>
```

- [ ] **Step 4: Ver que pasa todo**

Run: `npm test`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src/componentes/Logo.tsx src/componentes/Franja.tsx src/App.tsx src/App.test.tsx
git commit -m "feat: logo nuevo y franja solo en las páginas del cliente"
```

---

### Task 3: Barra inferior, control de tema y tarjetas de barbería

**Files:**
- Modify: `web/src/componentes/MenuPanel.tsx`
- Modify: `web/src/tema/ControlTema.tsx`
- Modify: `web/src/features/panel/Inicio.tsx`

**Interfaces:**
- Consumes: `bg-relleno`, `border-relleno`, `bg-superficie-2`, `tarjeta` (Task 1).
- Produces: ninguna. Los nombres accesibles y `aria-current`/`aria-pressed` no cambian, así que las pruebas actuales son la red.

Solo cambian clases; no se escribe prueba nueva.

- [ ] **Step 1: Barra inferior** (`MenuPanel.tsx`)

Clase del `<nav>`:

```tsx
      className="fixed inset-x-0 bottom-0 z-10 border-t border-borde bg-superficie pb-[env(safe-area-inset-bottom)]"
```

Clase del `<Link>`:

```tsx
              className="-mt-px flex min-h-16 flex-col items-center justify-center gap-1 border-t-3 border-transparent text-sm font-bold text-suave aria-[current=page]:border-relleno aria-[current=page]:text-texto"
```

Icono: `size={24}`.

- [ ] **Step 2: Control de tema más discreto** (`ControlTema.tsx`)

```tsx
    <div role="group" aria-label="Tema" className="flex rounded-full bg-superficie p-0.5">
```

Clase de cada botón:

```tsx
          className="grid size-11 cursor-pointer place-items-center rounded-full text-suave aria-pressed:bg-superficie-2 aria-pressed:text-texto"
```

- [ ] **Step 3: Tarjetas en «Elige una barbería»** (`Inicio.tsx`)

Clase del `<Link>`:

```tsx
          className="tarjeta flex items-center gap-4 p-4"
```

- [ ] **Step 4: Comprobar**

Run: `npm test && npm run typecheck && npm run lint && npm run build`
Expected: todo en verde.

- [ ] **Step 5: Revisar las pantallas**

Run: `npx playwright test pantallas.spec.ts`
Expected: PASS en los seis tamaños (nada se desplaza de lado ni se sale).

Luego abrir con `npm run dev` «Entrar», «Más», la agenda, los permisos de un barbero y una página de reservas con paleta chiva y con otra, en tema claro y oscuro. Comprobar: ningún texto amarillo en claro, el foco del teclado se ve, los botones del cliente van con el color de su barbería.

- [ ] **Step 6: Detector de diseño**

Run: `node C:\Users\jarol\.claude\plugins\cache\impeccable\impeccable\4.0.4\skills\impeccable\scripts/detect.mjs --json src/componentes src/tema src/App.tsx src/index.css`
Corregir lo que sea un defecto real.

- [ ] **Step 7: Commit**

```bash
git add src/componentes/MenuPanel.tsx src/tema/ControlTema.tsx src/features/panel/Inicio.tsx
git commit -m "feat: barra inferior y control de tema nuevos"
```

## Lo que queda para las tandas siguientes

- Tanda 2: «Más» del dueño y del barbero, con el total de clientes.
- Tanda 3: agenda, incluido ocultar el encabezado en ella.
- Tanda 4: repaso del resto de pantallas.
