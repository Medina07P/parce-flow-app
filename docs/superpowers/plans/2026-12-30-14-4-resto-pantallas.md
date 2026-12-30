# Spec 14, tanda 4: el resto de las pantallas

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Que las pantallas que faltan usen las mismas formas que «Más» y la agenda: tarjetas sin marco, píldoras y líneas finas.

**Architecture:** Solo `web/`. Casi todo son clases; el cambio grande es `Renglon`, que usan casi todas las listas. No cambian rutas, datos ni textos. Lo único de comportamiento: «Salir» deja de repetirse en cada pantalla.

**Tech Stack:** React, Tailwind CSS v4, lucide-react, Vitest, Playwright.

## Global Constraints

- Spec: `docs/superpowers/specs/2026-12-30-14-rediseno-panel-design.md` §3 y §10.
- «Tarjetas sin borde, radio de 22 px; en tema claro, sombra suave» (utilidad `tarjeta`).
- «Días de la semana y píldoras de hora con radio completo». «Controles de al menos 44 px».
- En tema claro el amarillo nunca es color de texto. Iconos SVG, nunca emojis.
- Las páginas del cliente no se rediseñan (§1 y §8): solo heredan lo que comparten (hojas, opciones, botones).
- En `web/` no ejecutar Prettier. Los comandos se ejecutan en `web/`.
- Misma rama `feature/rediseno-mas`: las tandas 2 a 4 van en un solo pull request, que hace el usuario.

---

### Task 1: Las listas, en tarjetas

**Files:**
- Modify: `web/src/componentes/Renglon.tsx`
- Modify (solo el `<ul>` o `<li>` de la lista): `features/catalogo/Servicios.tsx`, `features/clientes/Clientes.tsx`, `features/clientes/Ficha.tsx`, `features/equipo/Barberos.tsx`, `features/equipo/Ficha.tsx`, `features/equipo/Perfil.tsx`, `features/horario/Semana.tsx`, `features/permisos/Permisos.tsx`, `features/permisos/CitasPermiso.tsx`, `features/agenda/Solicitudes.tsx`, `features/admin/Lista.tsx` (todas bajo `web/src/`)

**Interfaces:**
- Produces: `Renglon` sigue igual por fuera (`a`, `state`, `inicio`, `children`).

- [ ] **Step 1: `Renglon.tsx`.** Reemplazar desde `const clase` hasta el final del `return`:

```tsx
  const clase = 'flex min-h-18 items-center gap-3 px-4 py-3';
  return (
    <li className="tarjeta">
      {a ? (
        <Link to={a} state={state} className={`${clase} rounded-[inherit]`}>
          {contenido}
        </Link>
      ) : (
        <div className={clase}>{contenido}</div>
      )}
    </li>
  );
```

- [ ] **Step 2: Las listas.** En cada archivo, la clase del `<ul>` que envuelve renglones pasa a `space-y-2`:

| Archivo | Hoy | Queda |
|---|---|---|
| `Servicios`, `Barberos`, `horario/Semana`, `Permisos` (dos) | `border-t-2 border-borde` | `space-y-2` |
| `equipo/Perfil` | `border-borde border-t-2` | `space-y-2` |
| `equipo/Ficha` | `border-t-2 border-borde [&>li:last-child]:border-b-0` | `space-y-2` |
| `clientes/Ficha` (`Lista`) | `border-t-2 border-borde [&>li:last-child]:border-b-0` | `space-y-2` |
| `clientes/Clientes` | `pagina === 1 ? 'border-t-2 border-borde' : undefined` | `"space-y-2"` fijo |

Las que dibujan su propio `<li>`:

| Archivo | `<ul>` | `<li>` |
|---|---|---|
| `agenda/Solicitudes` | `space-y-2` | `tarjeta space-y-2 p-4` |
| `permisos/CitasPermiso` | `space-y-2` | `tarjeta space-y-2.5 p-4` |
| `admin/Lista` | `space-y-2` | `tarjeta`; el `<Link>` suma `rounded-[inherit] px-4 py-3` en vez de `py-2` |

Si entre dos páginas de `Clientes` queda sin separación, poner `space-y-2` también en el contenedor de las páginas.

- [ ] **Step 3:** `npm test && npx playwright test pantallas.spec.ts`. Expected: PASS.

- [ ] **Step 4: Commit** `feat: las listas del panel en tarjetas`

---

### Task 2: Marcos, avisos, hojas y divisores

**Files:**
- Modify: `componentes/{Hoja,Confirmar,Estados}.tsx`, `features/agenda/{SinSenal,Boleta}.tsx`, `features/clientes/{Clientes,Ficha,NotaGustos}.tsx`, `features/equipo/{Ficha,Acceso,PermisosBarbero}.tsx`, `features/permisos/Permiso.tsx`, `features/admin/{Detalle,Duenos,Pago}.tsx`, `features/portafolio/Portafolio.tsx`, `features/ajustes/PaginaDeReservas.tsx`, `features/catalogo/FormServicio.tsx` (bajo `web/src/`)

Solo cambian clases.

- [ ] **Step 1: Encabezados con marco negro** (`equipo/Ficha`, `permisos/Permiso`, `admin/Detalle`):
  `flex items-center gap-4 rounded-2xl border-2 border-texto bg-superficie p-4` → `tarjeta flex items-center gap-4 p-4`.

- [ ] **Step 2: Cajas de aviso y formulario** (`Estados`, `SinSenal`, `Clientes` vacío, `Portafolio` las dos, `Pago`, `Detalle` formulario de fecha): quitar `rounded-2xl border-2 border-borde bg-superficie` (en `Portafolio` el mismo grupo en otro orden) y poner `tarjeta`. Se conservan el relleno y el espaciado. Las burbujas de nota y de WhatsApp y las cajas de enlace para copiar no cambian.

- [ ] **Step 3: Hoja.** `rounded-t-3xl border-2 border-b-0 border-texto` → `rounded-t-3xl border-t border-borde`.
  **Confirmar.** `rounded-2xl border-2 border-texto` → `rounded-[1.375rem] border border-borde`.
  **Boleta.** `border-t-2 border-texto` → `border-t border-borde shadow-[0_-2px_10px_rgb(20_20_20/0.08)]`.

- [ ] **Step 4: Divisores de sección.** `border-t-2 border-borde` → `border-t border-borde` en: `Detalle` (4), `Duenos` (2), `PaginaDeReservas`, `FormServicio`, `clientes/Ficha` (las 4 `<section>`), `NotaGustos`, `Acceso`, `equipo/Ficha` (bloque final), `PermisosBarbero`, `permisos/Permiso` (2).

- [ ] **Step 5:** `npm test && npx playwright test pantallas.spec.ts`. Expected: PASS.

- [ ] **Step 6: Commit** `feat: marcos y divisores finos en el panel`

---

### Task 3: Píldoras

**Files:**
- Create: `web/src/features/agenda/HoraPildora.tsx`, `web/src/features/agenda/HoraPildora.test.tsx`
- Modify: `features/agenda/{Boleta,Columna,FormCita,Agenda}.tsx`, `features/permisos/CitasPermiso.tsx`, `features/equipo/Especialidades.tsx`, `componentes/campos.tsx`

**Interfaces:**
- Produces: `HoraPildora({ hora, color }: { hora: string | null; color?: string })`, con `hora` en formato `HH:MM`.

- [ ] **Step 1: Prueba que falla**, `HoraPildora.test.tsx`:

```tsx
import { render } from '@testing-library/react';
import { expect, test } from 'vitest';
import { HoraPildora } from './HoraPildora';

test('dice la hora, o que todavía no hay', () => {
  expect(render(<HoraPildora hora="14:00" />).container.textContent).toBe('2:00 p. m.');
  expect(render(<HoraPildora hora={null} />).container.textContent).toBe('Sin hora');
});
```

- [ ] **Step 2:** `npx vitest run src/features/agenda/HoraPildora.test.tsx`. Expected: FAIL.

- [ ] **Step 3: `HoraPildora.tsx`**

```tsx
import { hora12 } from '../horario/horas';

/** La hora en píldora; el punto dice de qué barbero es. */
export function HoraPildora({ hora, color }: { hora: string | null; color?: string }) {
  return (
    <span className="inline-flex items-center gap-2 self-start rounded-full bg-superficie-2 px-3 py-1 text-sm font-bold whitespace-nowrap tabular-nums">
      {color && (
        <span aria-hidden="true" className="size-3 shrink-0 rounded-full" style={{ background: color }} />
      )}
      {hora ? hora12(hora) : 'Sin hora'}
    </span>
  );
}
```

- [ ] **Step 4: Usarla y borrar `Banca`.**

En `Boleta.tsx`, quitar `const [hora, ...franja]` y la importación de `hora12`, y reemplazar el bloque de la hora y el texto por:

```tsx
      <div className="flex min-h-14 min-w-0 flex-col justify-center gap-0.5">
        <HoraPildora hora={minuto === null ? null : textoHora(minuto)} color={props.color} />
        <b className="font-titulo text-[1.05rem] leading-tight font-extrabold break-words">
          {props.nombre}
        </b>
        <span className="text-sm break-words text-suave">{props.detalle}</span>
        <span className="text-sm break-words text-suave">{props.cuando}</span>
      </div>
```

El comentario de `color` pasa a `/** El del barbero; sin él la píldora va sin punto. */`.

En `CitasPermiso.tsx`, el mismo patrón: `<div className="flex min-h-14 min-w-0 flex-col gap-0.5">`, con `<HoraPildora hora={cita.hora} color={colorDe(color)} />` antes del nombre, en lugar de `<Banca …>` y del `<span>` envolvente. Importar `colorDe` de `../agenda/Columna`.

En `Columna.tsx`, borrar `Banca`.

- [ ] **Step 5: Radio completo.**
  - `campos.tsx` (`Opcion`): `rounded-2xl` → `rounded-full`, y `px-3` → `px-4`. Si una opción de varias líneas (servicio, barbero) queda recortada por el radio, `rounded-[1.375rem]` para todas.
  - `FormCita.tsx`, botones de hora: `rounded-2xl` → `rounded-full`.
  - `Especialidades.tsx` (`CHIP`): `rounded-2xl` → `rounded-full`.
  - `Agenda.tsx`, flechas de día: `className="boton w-12 shrink-0 px-0"` → `className="boton w-12 shrink-0 rounded-full px-0"`.

El color de lo elegido no cambia.

- [ ] **Step 6:** `npm test && npm run typecheck && npm run lint && npx playwright test pantallas.spec.ts`. Expected: PASS. Si alguna prueba buscaba la hora sin espacio antes de «p. m.», ajustarla al texto nuevo.

- [ ] **Step 7: Commit** `feat: horas y opciones en píldora`

---

### Task 4: «Salir» en su sitio y el icono de «Más»

**Files:**
- Modify: `web/src/App.tsx`, `web/src/features/panel/Panel.tsx`, `web/src/componentes/MenuPanel.tsx`
- Test: `web/e2e/pantallas.spec.ts`

- [ ] **Step 1: Prueba que falla**, al final de `pantallas.spec.ts`:

```ts
test('«Salir» sale en «Más» y donde no hay menú, no en cada pantalla', async ({ page }) => {
  await fingirApi(page, 'dueno');
  const ir = (ruta: string) => page.goto(`/e2e/vitrina.html?ruta=${encodeURIComponent(ruta)}`);
  const salir = page.getByRole('button', { name: 'Salir' });

  await ir(`${B}/servicios`);
  await expect(page.getByRole('navigation', { name: 'Panel' })).toBeVisible();
  await expect(salir).toBeHidden();
  await ir(`${B}/mas`);
  await expect(salir).toBeVisible();
  await ir('/admin');
  await expect(salir).toBeVisible();
});
```

- [ ] **Step 2:** `npx playwright test pantallas.spec.ts -g Salir`. Expected: FAIL en `/servicios`.

- [ ] **Step 3:** En `Panel.tsx`, las dos `<section className="space-y-3">` de `DelDueno` y `DelBarbero` suman `data-mas`. En `App.tsx`, al `<main>` agregar `has-data-menu:not-has-data-mas:*:data-salir:hidden` (se conserva la regla de `data-agenda`, que cubre los formularios sin menú) y el comentario queda:

```tsx
      {/* La agenda pide más ancho y el menú del panel, espacio abajo. Con menú, «Salir» está solo
          en «Más»; y la agenda no lleva marca, para dejar su sitio a las citas. */}
```

- [ ] **Step 4:** En `MenuPanel.tsx`, el icono de «Más» pasa de `List` a `LayoutGrid`, como en el prototipo.

- [ ] **Step 5:** `npm test && npx playwright test pantallas.spec.ts`. Expected: PASS.

- [ ] **Step 6: Commit** `feat: «Salir» solo en «Más» y su icono en mosaico`

---

### Task 5: Revisión final

- [ ] **Step 1:** `npm test && npm run typecheck && npm run lint && npm run build && npx playwright test pantallas.spec.ts`. Expected: en verde.
- [ ] **Step 2:** Capturas de todas las pantallas del panel y de administración a 360 px, claro y oscuro. Revisar también la cita del cliente y la reserva: comparten hojas y opciones.
- [ ] **Step 3:** Detector de `impeccable` sobre `src/`. Expected: sin hallazgos nuevos.
- [ ] **Step 4:** Subir la rama y dar al usuario el título y la descripción del pull request hacia `develop` (tandas 2 a 4).

## Fuera de esta tanda

- Rediseño de las páginas del cliente (spec §8).
- Las iniciales distintas entre la reserva y «Mi perfil»: es de las páginas del cliente.
