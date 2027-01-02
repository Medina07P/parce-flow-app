# Plan del spec 32: manual de ayuda

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Sin subagentes (pedido del usuario). Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Una página `/ayuda` con respuestas paso a paso según quién la mira, con buscador y contacto de soporte.

**Architecture:** Los textos son datos TypeScript dentro de `web/`, sin API ni base. La página decide qué temas mostrar con la sesión (`/yo`). Cada respuesta es un `<details>` con dirección propia `/ayuda/{id}`.

**Tech Stack:** React, react-router, vitest, Playwright.

Spec: [2027-01-01-32-manual-ayuda-design.md](../specs/2027-01-01-32-manual-ayuda-design.md).

## Global Constraints

- Sin API, base de datos, capturas ni videos.
- Soporte: WhatsApp 301 451 8350 y, debajo, `soporte@parceflow.com`. Los ven el dueño, el barbero y quien lee cómo registrar una barbería. Al cliente se le dice que las dudas de su cita son con la barbería.
- El buscador no distingue tildes ni mayúsculas.
- Interfaz en español, de tú; iconos SVG, sin emojis; controles de al menos 44 px; 360 px primero.
- Los nombres de botones y pantallas van entre «» tal como aparecen en la aplicación.
- Rama `feature/mejoras-antes-de-publicar`. Al terminar se sube una sola vez; el último commit no lleva `[skip ci]`.

## Decisiones que el spec no fija

| Duda | Decisión |
|---|---|
| Qué temas ve quien tiene sesión | Dueño si es dueño de alguna barbería; si no, barbero si lo es; si no, cliente |
| Un enlace a una respuesta de otro público (el dueño se la envía a su barbero o a un cliente) | Se abre igual, sola, con «Ver toda la ayuda» |
| El precio del plan | No se escribe: la respuesta manda a donde la aplicación ya lo muestra |
| El enlace «Ayuda» para clientes | En el pie «Reservas con parce-flow», que sale en la reserva, la página del barbero y la cita |

## Review Focus

- Que cada paso nombre algo que de verdad existe en esa pantalla y para ese rol.
- Que un cliente sin sesión no vea el contacto de soporte salvo en «cómo registrar una barbería».

---

### Task 1: Los textos y el buscador

**Files:**
- Create: `web/src/features/ayuda/temas.ts`, `web/src/features/ayuda/buscar.ts`
- Test: `web/src/features/ayuda/ayuda.test.ts`

**Interfaces:**
- Produces: `type Publico = 'dueno' | 'barbero' | 'cliente'`; `interface Respuesta { id: string; pregunta: string; pasos: string[] }`; `interface Tema { titulo: string; respuestas: Respuesta[] }`; `TEMAS: Record<Publico, Tema[]>`; `porId(id): Respuesta | undefined`; `buscar(temas: Tema[], texto: string): Tema[]`.

- [ ] **Step 1: Pruebas que fallan**, `ayuda.test.ts`:

```ts
import { expect, test } from 'vitest';
import { buscar } from './buscar';
import { porId, TEMAS } from './temas';

const titulos = (publico: keyof typeof TEMAS) => TEMAS[publico].map((t) => t.titulo);

test('cada público tiene sus temas', () => {
  expect(titulos('dueno')).toContain('Caja');
  expect(titulos('barbero')).toContain('Mi caja');
  expect(titulos('barbero')).not.toContain('Caja');
  expect(titulos('cliente')).toContain('Reservar');
  expect(titulos('cliente')).not.toContain('Clientes');
});

test('una dirección es de una sola respuesta', () => {
  const vistas = new Map<string, unknown>();
  for (const temas of Object.values(TEMAS))
    for (const r of temas.flatMap((t) => t.respuestas)) {
      expect(r.id).toMatch(/^[a-z0-9-]+$/);
      expect(vistas.get(r.id) ?? r).toBe(r);
      vistas.set(r.id, r);
      expect(porId(r.id)).toBe(r);
    }
});

test('busca sin tildes ni mayúsculas, en la pregunta y en los pasos', () => {
  const ids = (texto: string) =>
    buscar(TEMAS.dueno, texto).flatMap((t) => t.respuestas.map((r) => r.id));
  expect(ids('FIDELIDÁD')).toContain('programa-de-fidelidad');
  expect(ids('comision')).toContain('encender-caja');
  expect(ids('zzzz')).toEqual([]);
  expect(buscar(TEMAS.dueno, '  ')).toBe(TEMAS.dueno);
});
```

- [ ] **Step 2:** En `web/`: `npm test -- ayuda`. Esperado: FAIL, no existen los módulos.

- [ ] **Step 3: `buscar.ts`:**

```ts
import type { Tema } from './temas';

const llano = (texto: string) =>
  texto.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().trim();

/** Las respuestas que tienen todas las palabras, en la pregunta o en los pasos. */
export function buscar(temas: Tema[], texto: string): Tema[] {
  const palabras = llano(texto).split(/\s+/).filter(Boolean);
  if (palabras.length === 0) return temas;
  return temas
    .map((tema) => ({
      ...tema,
      respuestas: tema.respuestas.filter((r) => {
        const todo = llano([tema.titulo, r.pregunta, ...r.pasos].join(' '));
        return palabras.every((p) => todo.includes(p));
      }),
    }))
    .filter((tema) => tema.respuestas.length > 0);
}
```

- [ ] **Step 4: `temas.ts`:**

```ts
/** El manual (spec 32). Al cambiar una pantalla, revisa aquí su respuesta. */
export type Publico = 'dueno' | 'barbero' | 'cliente';

export interface Respuesta {
  id: string;
  pregunta: string;
  pasos: string[];
}

export interface Tema {
  titulo: string;
  respuestas: Respuesta[];
}

const r = (id: string, pregunta: string, ...pasos: string[]): Respuesta => ({
  id,
  pregunta,
  pasos,
});
const t = (titulo: string, ...respuestas: Respuesta[]): Tema => ({ titulo, respuestas });

// Lo que sirve igual al dueño y al barbero.
const anotarCita = r(
  'anotar-una-cita',
  '¿Cómo anoto una cita?',
  'En «Agenda», toca el botón «+» o un hueco libre.',
  'Elige el servicio, el barbero, el día y la hora.',
  'Escribe el nombre. Si pones el celular, marca que el cliente autoriza guardar sus datos.',
  'Toca «Agendar cita».',
);
const cambiarCita = r(
  'cambiar-o-cancelar-una-cita',
  '¿Cómo cambio o cancelo una cita?',
  'En «Agenda», toca la cita.',
  'Para moverla, toca «Reprogramar», cambia lo que necesites y guarda.',
  'Para cancelarla, toca «Cancelar la cita» y confirma.',
  'Si la cita tiene celular, después puedes avisarle por WhatsApp.',
);
const asistencia = r(
  'marcar-si-vino',
  '¿Cómo marco si el cliente vino?',
  'En «Agenda», toca la cita cuando ya haya llegado su hora.',
  'Toca «Atendida» o «No asistió».',
  'Si te equivocaste, toca «Deshacer».',
);
const sinConexion = r(
  'sin-internet',
  '¿Qué pasa si no hay internet?',
  'La agenda guardada de la semana se sigue viendo.',
  'Las citas nuevas y la asistencia que marques quedan en el celular, con «Por subir».',
  'Suben solas al volver la señal. No cierres sesión antes: se perderían.',
  'Si algo no se pudo guardar, aparece arriba de la agenda para que elijas otra hora o lo descartes.',
);
const instalarEquipo = r(
  'instalar-la-app',
  '¿Cómo instalo la app en el celular?',
  'Toca «Instalar la app».',
  'En Android, confirma en el cuadro del navegador.',
  'En iPhone, abre la página en Safari, toca Compartir y elige «Agregar a inicio».',
);
const avisosEquipo = r(
  'avisos-de-reservas',
  '¿Cómo recibo un aviso cuando reservan?',
  'Entra a «Más».',
  'Enciende «Avisarme de las reservas» y permite las notificaciones.',
  'En iPhone, primero instala la app y actívalo desde el icono.',
);
const entrar = r(
  'entrar-a-mi-cuenta',
  '¿Cómo entro o recupero mi contraseña?',
  'En la página de entrada, usa «Continuar con Google» o tu correo y contraseña.',
  'Si creas la cuenta con correo, verifica el enlace que te llega.',
  'Si olvidaste la contraseña, toca «Recuperar contraseña».',
);

const DUENO: Tema[] = [
  t(
    'Primeros pasos',
    r(
      'empezar',
      '¿Por dónde empiezo?',
      'Crea tus servicios, con precio y duración.',
      'Crea tus barberos y marca qué servicios hace cada uno. Si tú cortas, créate tu ficha.',
      'Pon el horario de cada barbero. Sin horario no recibe reservas.',
      'Copia tu enlace de reservas en «Más», «Ajustes», y compártelo.',
    ),
    entrar,
  ),
  t(
    'Servicios y horarios',
    r(
      'crear-un-servicio',
      '¿Cómo creo o cambio un servicio?',
      'Entra a «Más», «Servicios».',
      'Toca «Nuevo servicio», o el servicio que quieres cambiar.',
      'Pon el nombre, el precio y la duración, y guarda.',
      'Si dejas de ofrecerlo, toca «Desactivar servicio»: no se borra.',
    ),
    r(
      'poner-el-horario',
      '¿Cómo pongo el horario de un barbero?',
      'Entra a «Más», «Barberos», y toca el barbero.',
      'Toca «Horario». La primera vez puedes empezar con una semana ya armada.',
      'Toca un día para cambiar la entrada, la salida o el descanso, y guarda.',
    ),
  ),
  t(
    'Barberos y permisos',
    r(
      'agregar-un-barbero',
      '¿Cómo agrego un barbero y le doy acceso?',
      'En «Más», «Barberos», toca «Nuevo barbero» y créalo. No necesita cuenta para recibir reservas.',
      'Para que entre desde su celular, abre su ficha y toca «Dar acceso» con su correo.',
      'Toca «Copiar enlace» y envíaselo. Debe entrar con ese mismo correo.',
      'En su ficha eliges si puede confirmar, ver celulares y agendar.',
    ),
    r(
      'registrar-un-permiso',
      '¿Cómo anoto un festivo, unas vacaciones o una salida?',
      'Entra a «Más», «Permisos», y toca «Registrar permiso».',
      'Elige para quién es (o «Toda la barbería») y cuánto tiempo.',
      'Los que pida un barbero salen en «Por responder».',
      'Aprobar no cancela citas: toca «Ver citas afectadas» para pasarlas a otro barbero o cancelarlas.',
    ),
  ),
  t(
    'Agenda',
    anotarCita,
    cambiarCita,
    asistencia,
    r(
      'confirmar-solicitudes',
      '¿Cómo confirmo las reservas que llegan?',
      'Solo hace falta si en «Ajustes» apagaste «Confirmar reservas sola».',
      'Entra a «Solicitudes» y toca «Confirmar» o «Cancelar la cita».',
    ),
  ),
  t(
    'Clientes',
    r(
      'fichas-de-clientes',
      '¿Dónde están mis clientes y cómo corrijo sus datos?',
      'Entra a «Más», «Clientes», y busca por nombre o celular.',
      'En la ficha ves sus visitas, y puedes anotar sus gustos o escribirle.',
      'Para corregir nombre o celular, toca «Editar».',
      'Si pide que borres sus datos, toca «Anonimizar cliente». No se puede deshacer.',
    ),
    r(
      'descargar-clientes',
      '¿Cómo descargo la lista de clientes?',
      'En «Más», «Clientes», toca «Descargar lista».',
      'El archivo tiene datos personales: guárdalo bien y no lo compartas.',
    ),
    r(
      'calificaciones',
      '¿Cómo pido y reviso las calificaciones?',
      'En «Agenda», abre una cita atendida y toca «Pedir calificación».',
      'Las ves en «Más», «Calificaciones».',
      '«Ocultar comentario» lo quita de tu página; las estrellas siguen contando.',
    ),
  ),
  t(
    'Caja',
    r(
      'encender-caja',
      '¿Cómo uso la caja y las comisiones?',
      'Entra a «Más», «Caja», y toca «Ajustes».',
      'Enciende «Usar la caja» y pon el porcentaje de cada barbero.',
      'Al marcar una cita como atendida, anota cómo pagó en «¿Cómo pagó?».',
    ),
    r(
      'pagar-a-un-barbero',
      '¿Cómo anoto un vale o un gasto y le pago a un barbero?',
      'En «Más», «Caja», toca «Vale» o «Gasto».',
      'Para pagar, toca «Pagar» junto al barbero, revisa las comisiones y vales, y toca «Confirmar pago».',
      'Un pago mal hecho se anula desde «Movimientos».',
    ),
  ),
  t(
    'Fidelidad y cumpleaños',
    r(
      'programa-de-fidelidad',
      '¿Cómo premio a quien vuelve o cumple años?',
      'Entra a «Más», «Fidelidad».',
      'Enciende el programa, elige cuántos cortes, el premio y los servicios que participan.',
      'Si quieres, agrega la cortesía de cumpleaños. Toca «Guardar programa».',
      'El premio se aplica desde la cita, en «Agenda».',
    ),
  ),
  t(
    'Mi página y enlace',
    r(
      'mi-pagina',
      '¿Cómo cambio lo que ve el cliente?',
      'Entra a «Más», «Mi página».',
      'Sube el logo y la portada, elige los colores y escribe la descripción y la dirección.',
      'Toca «Guardar página».',
    ),
    r(
      'compartir-el-enlace',
      '¿Cómo comparto mi enlace de reservas?',
      'En «Más», «Ajustes», copia el enlace o el código QR para pegar en el local.',
      'En «Más», «Mi página», puedes enviarlo por WhatsApp, copiar el texto para Instagram y ver cómo ponerlo en Google.',
    ),
  ),
  t(
    'Reportes',
    r(
      'ver-ingresos',
      '¿Cuánto ha entrado esta semana o este mes?',
      'Entra a «Más», «Reportes».',
      'Elige «Semana» o «Mes», y muévete con «Anterior» y «Siguiente».',
      'Cada cifra se compara con el período anterior.',
    ),
  ),
  t(
    'Lista de espera',
    r(
      'lista-de-espera',
      '¿Qué es «En espera»?',
      'Cuando un día está lleno, el cliente puede pedir que le avisen si se libera.',
      'En «Agenda», debajo de las citas de ese día, aparece «En espera».',
      'Si se libera un cupo, toca «WhatsApp» para escribirle. La hora no queda apartada: agéndala como cualquier cita.',
      'Toca «Quitar» cuando ya no haga falta. La lista se borra al pasar el día.',
    ),
  ),
  t(
    'Avisos',
    avisosEquipo,
    r(
      'invitar-a-volver',
      '¿Cómo invito a volver a un cliente?',
      'Entra a «Más», «Por invitar»: salen quienes aceptaron que se les recuerde y ya les toca.',
      'Escríbeles desde ahí, en el horario permitido que muestra la pantalla.',
      'Si alguien pide que no le escribas, quita sus recordatorios.',
    ),
  ),
  t('Sin conexión', sinConexion),
  t('Instalar', instalarEquipo),
  t(
    'Prueba y plan',
    r(
      'prueba-y-plan',
      '¿Cuánto dura la prueba y cómo pago?',
      'La prueba dura 7 días, sin pedir tarjeta.',
      'En «Más» ves los días que quedan y el precio.',
      'Toca «Pedir premium»: te escribimos para el pago.',
      'Si la barbería queda suspendida, escríbenos para reactivarla.',
    ),
  ),
];

const BARBERO: Tema[] = [
  t(
    'Agenda',
    anotarCita,
    cambiarCita,
    asistencia,
    r(
      'lo-que-puedo-hacer',
      '¿Por qué no veo el botón para agendar o confirmar?',
      'El dueño decide qué puede hacer cada barbero: confirmar, ver celulares y agendar.',
      'Pídele que lo active en tu ficha.',
    ),
  ),
  t(
    'Citas y clientes',
    r(
      'gustos-del-cliente',
      '¿Cómo veo cómo le gusta el corte a un cliente?',
      'En «Agenda», toca la cita.',
      'Ahí están sus gustos y, si el cliente la comparte, la foto de su corte.',
      'Toca «Anotar gustos» o «Editar nota». No anotes datos de salud.',
    ),
  ),
  t(
    'Horario',
    r(
      'mi-horario',
      '¿Dónde veo mi horario?',
      'Entra a «Más», «Mi horario».',
      'Lo cambia el dueño. Para faltar un día, pide un permiso.',
    ),
    entrar,
  ),
  t(
    'Permisos',
    r(
      'pedir-un-permiso',
      '¿Cómo pido un permiso?',
      'Entra a «Más», «Mis permisos», y toca «Pedir permiso».',
      'Elige los días o las horas y toca «Enviar solicitud».',
      'Mientras no lo aprueben, sigues recibiendo reservas. La respuesta sale ahí mismo.',
    ),
  ),
  t(
    'Mi caja',
    r(
      'mi-caja',
      '¿Cuánto me deben?',
      'Entra a «Más», «Mi caja». Aparece si la barbería usa la caja.',
      'Ves tus comisiones, tus vales y los últimos pagos.',
      'En «Mis ingresos» ves tu semana y tu mes.',
    ),
  ),
  t(
    'Perfil y portafolio',
    r(
      'mi-perfil',
      '¿Cómo pongo mi foto y mis trabajos?',
      'Entra a «Más», «Mi perfil».',
      'Sube tu foto, marca tus especialidades, agrega tus redes y toca «Guardar perfil».',
      'En «Portafolio» sube fotos o videos. Publica solo con permiso de quien aparece.',
    ),
  ),
  t('Avisos', avisosEquipo),
  t('Sin conexión', sinConexion),
  t('Instalar', instalarEquipo),
];

const CLIENTE: Tema[] = [
  t(
    'Reservar',
    r(
      'reservar',
      '¿Cómo reservo?',
      'Abre el enlace de tu barbería.',
      'Elige hasta 4 servicios, el barbero, el día y la hora.',
      'Escribe tus datos, autoriza su uso y toca «Confirmar reserva».',
      'Guarda el enlace de tu cita: con él la cambias o la cancelas.',
    ),
  ),
  t(
    'Cambiar o cancelar',
    r(
      'cambiar-mi-cita',
      '¿Cómo cambio o cancelo mi cita?',
      'Abre el enlace de tu cita.',
      'Toca «Cambiar hora» o «Cancelar mi cita».',
      'Hay un plazo que pone la barbería. Si ya pasó, escríbele.',
    ),
  ),
  t(
    'Lista de espera',
    r(
      'avisenme-si-se-libera',
      'El día está lleno, ¿qué hago?',
      'Elige ese día y toca «Avísenme si se libera».',
      'Deja tu nombre y celular.',
      'La barbería te escribirá si hay cupo. No es una reserva ni está garantizado.',
    ),
  ),
  t(
    'Avisos',
    r(
      'recordatorio-de-mi-cita',
      '¿Cómo me recuerdan la cita?',
      'Abre el enlace de tu cita.',
      'Toca «Avisarme antes de mi cita» y permite las notificaciones.',
      'Si quieres, activa también «Avísame cuando me toque volver».',
      'En iPhone, primero agrega la página a la pantalla de inicio.',
    ),
  ),
  t(
    'Mi cuenta',
    r(
      'mi-cuenta',
      '¿Para qué sirve la cuenta?',
      'Guarda tus citas y tus barberías. Es opcional.',
      'Al reservar, o desde el enlace de tu cita, toca «Guardar en mi perfil».',
      'En «Mi perfil» puedes dejar fotos de tu corte y tu cumpleaños.',
      'Ahí mismo puedes eliminar la cuenta.',
    ),
  ),
  t(
    'Premios',
    r(
      'mis-premios',
      '¿Cómo funcionan los premios?',
      'No todas las barberías tienen programa: si lo hay, se anuncia al reservar.',
      'En el enlace de tu cita ves cuántas visitas llevas.',
      'El premio lo aplica la barbería cuando te atiende.',
    ),
  ),
  t(
    'Instalar',
    r(
      'instalar-la-barberia',
      '¿Puedo dejar la barbería en mi pantalla de inicio?',
      'Abre la página de la barbería y toca «Instalar la app».',
      'En iPhone, en Safari, toca Compartir y elige «Agregar a inicio».',
    ),
  ),
  t(
    'Registrar una barbería',
    r(
      'registrar-mi-barberia',
      '¿Cómo registro mi barbería?',
      'Entra a parceflow.com y toca la opción para crear tu cuenta.',
      'Escribe el nombre, tu enlace de reservas y tu celular.',
      'Tienes 7 días gratis, sin pedir tarjeta.',
    ),
  ),
];

export const TEMAS: Record<Publico, Tema[]> = { dueno: DUENO, barbero: BARBERO, cliente: CLIENTE };

export const porId = (id: string) =>
  Object.values(TEMAS)
    .flatMap((temas) => temas.flatMap((tema) => tema.respuestas))
    .find((respuesta) => respuesta.id === id);
```

Antes del commit, recorrer cada respuesta contra su pantalla (`features/presentacion` para el texto del botón de registro, `features/cita` para premios y avisos) y corregir lo que no coincida.

- [ ] **Step 5:** `npm test -- ayuda`. Esperado: PASS.

- [ ] **Step 6: Commit** `feat: los textos de la ayuda y su buscador`.

---

### Task 2: La pantalla y sus entradas

**Files:**
- Create: `web/src/features/ayuda/Ayuda.tsx`
- Modify: `web/src/App.tsx`, `web/src/features/panel/Panel.tsx`, `web/src/componentes/PieDeMarca.tsx`
- Modify: `web/e2e/pantallas.spec.ts`, `CLAUDE.md`, `docs/superpowers/pendientes.md`
- Test: `web/src/features/ayuda/Ayuda.test.tsx`

**Interfaces:**
- Consumes: `TEMAS`, `porId`, `buscar` (Task 1); `/yo` con `barberias[].rol`.
- Produces: rutas `/ayuda` y `/ayuda/:id`.

- [ ] **Step 1: Pruebas que fallan**, `Ayuda.test.tsx`:

```tsx
import { fireEvent, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const yo = (rol?: 'dueno' | 'barbero') =>
  apiFalsa({
    '/v1/yo': [
      200,
      {
        correo: ANA.correo,
        es_superadmin: false,
        barberias: rol ? [{ id: '1', slug: 'el-corte', nombre: 'El Corte', rol }] : [],
      },
    ],
  });

test('sin sesión salen los temas del cliente y no el soporte', async () => {
  montar('/ayuda', authFalsa(null));
  await screen.findByRole('heading', { name: 'Reservar' });
  expect(screen.queryByRole('heading', { name: 'Caja' })).toBeNull();
  expect(screen.getByText(/son con la barbería/)).toBeTruthy();
  expect(screen.queryByRole('link', { name: /soporte@parceflow\.com/ })).toBeNull();
});

test('el dueño ve sus temas y cómo escribir a soporte', async () => {
  yo('dueno');
  montar('/ayuda', authFalsa(ANA));
  await screen.findByRole('heading', { name: 'Caja' });
  expect(
    screen.getByRole('link', { name: 'Escríbenos por WhatsApp' }).getAttribute('href'),
  ).toContain('wa.me/573014518350');
  expect(screen.getByRole('link', { name: 'soporte@parceflow.com' }).getAttribute('href')).toBe(
    'mailto:soporte@parceflow.com',
  );
});

test('el barbero ve los suyos', async () => {
  yo('barbero');
  montar('/ayuda', authFalsa(ANA));
  await screen.findByRole('heading', { name: 'Mi caja' });
  expect(screen.queryByRole('heading', { name: 'Caja' })).toBeNull();
});

test('el buscador filtra sin tildes', async () => {
  montar('/ayuda', authFalsa(null));
  fireEvent.change(await screen.findByLabelText('Buscar en la ayuda'), {
    target: { value: 'avisenme' },
  });
  expect(screen.getByText('El día está lleno, ¿qué hago?')).toBeTruthy();
  expect(screen.queryByText('¿Cómo reservo?')).toBeNull();
});

test('la dirección de una respuesta la abre, aunque sea de otro público', async () => {
  montar('/ayuda/encender-caja', authFalsa(null));
  const pregunta = await screen.findByText('¿Cómo uso la caja y las comisiones?');
  expect(pregunta.closest('details')!.open).toBe(true);
  expect(screen.getByRole('link', { name: 'Ver toda la ayuda' })).toBeTruthy();
});
```

- [ ] **Step 2:** `npm test -- Ayuda`. Esperado: FAIL, sale «No encontramos esta página».

- [ ] **Step 3: `Ayuda.tsx`:**

```tsx
import { ChevronDown, Mail, MessageCircle } from 'lucide-react';
import { useState } from 'react';
import { Link, useNavigate, useParams } from 'react-router';
import type { Yo } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { enlaceE164 } from '../../api/whatsapp';
import { CopiarEnlace } from '../../componentes/CopiarEnlace';
import { Cargando } from '../../componentes/Estados';
import { useSesion } from '../../sesion/contexto';
import { buscar } from './buscar';
import { porId, TEMAS, type Publico, type Respuesta } from './temas';

const SOPORTE = 'soporte@parceflow.com';
const WHATSAPP = '+573014518350';

export function Ayuda() {
  // Sin sesión no se pregunta nada al servidor.
  return useSesion().usuario ? <ConSesion /> : <Manual publico="cliente" />;
}

function ConSesion() {
  const [yo] = useRecurso<Yo>('/yo');
  if (yo.estado === 'cargando') return <Cargando />;
  // Si no se puede saber quién es, la ayuda del cliente igual sirve.
  const roles = yo.estado === 'listo' ? yo.datos.barberias.map((b) => b.rol) : [];
  const publico = roles.includes('dueno')
    ? 'dueno'
    : roles.includes('barbero')
      ? 'barbero'
      : 'cliente';
  return <Manual publico={publico} />;
}

function Manual({ publico }: { publico: Publico }) {
  const { id } = useParams();
  const ir = useNavigate();
  const [texto, setTexto] = useState('');
  const propios = TEMAS[publico];
  const pedida = id ? porId(id) : undefined;
  const ajena =
    pedida && !propios.some((tema) => tema.respuestas.includes(pedida)) ? pedida : undefined;
  const temas = buscar(propios, texto);

  const pregunta = (respuesta: Respuesta) => (
    <details
      key={respuesta.id}
      open={respuesta.id === id}
      className="group rounded-2xl border-2 border-borde bg-superficie"
    >
      <summary
        className="flex min-h-12 cursor-pointer list-none items-center gap-2 px-3.5 py-2 font-bold"
        onClick={(e) => {
          // La dirección manda: así la respuesta abierta se puede copiar.
          e.preventDefault();
          void ir(respuesta.id === id ? '/ayuda' : `/ayuda/${respuesta.id}`, { replace: true });
        }}
      >
        <span className="min-w-0 flex-1">{respuesta.pregunta}</span>
        <ChevronDown aria-hidden size={18} className="shrink-0 group-open:rotate-180" />
      </summary>
      <div className="space-y-3 px-3.5 pb-3.5">
        <ol className="list-decimal space-y-1 pl-5">
          {respuesta.pasos.map((paso) => (
            <li key={paso}>{paso}</li>
          ))}
        </ol>
        <CopiarEnlace texto="Copiar enlace a esta respuesta" ruta={`/ayuda/${respuesta.id}`} />
      </div>
    </details>
  );

  return (
    <section className="space-y-5">
      <h1 className="text-2xl">Ayuda</h1>
      {ajena ? (
        <>
          {pregunta(ajena)}
          <Link to="/ayuda" className="inline-flex min-h-11 items-center font-bold text-acento">
            Ver toda la ayuda
          </Link>
        </>
      ) : (
        <>
          <label className="block font-bold">
            Buscar en la ayuda
            <input
              type="search"
              className="campo mt-1 block"
              value={texto}
              onChange={(e) => setTexto(e.target.value)}
            />
          </label>
          {temas.length === 0 && <p>No encontramos nada con esas palabras.</p>}
          {temas.map((tema) => (
            <section key={tema.titulo} className="space-y-2">
              <h2 className="text-xl">{tema.titulo}</h2>
              {tema.respuestas.map(pregunta)}
            </section>
          ))}
        </>
      )}
      <Contacto soporte={publico !== 'cliente' || id === 'registrar-mi-barberia'} />
    </section>
  );
}

function Contacto({ soporte }: { soporte: boolean }) {
  if (!soporte) {
    return <p className="text-suave">Las dudas sobre tu cita son con la barbería: escríbele.</p>;
  }
  return (
    <div className="space-y-2">
      <h2 className="text-xl">¿No lo encontraste?</h2>
      <a
        className="boton-principal w-full"
        href={enlaceE164(WHATSAPP, 'Hola, necesito ayuda con parce-flow.')}
        target="_blank"
        rel="noopener noreferrer"
      >
        <MessageCircle aria-hidden size={18} />
        Escríbenos por WhatsApp
      </a>
      <p className="flex min-h-11 items-center justify-center gap-2">
        <Mail aria-hidden size={18} />
        <a className="font-bold break-all text-acento underline" href={`mailto:${SOPORTE}`}>
          {SOPORTE}
        </a>
      </p>
    </div>
  );
}
```

- [ ] **Step 4: Rutas y entradas.** En `App.tsx`, dentro del grupo de `ConMarca`, junto a `/entrar` (sin `Protegida`):

```tsx
      <Route path="/ayuda/:id?" element={<Ayuda />} />
```

En `PieDeMarca.tsx`:

```tsx
import { Link } from 'react-router';
import { Logo } from './Logo';

/** La firma de parce-flow en las páginas del cliente. */
export function PieDeMarca() {
  return (
    <footer className="flex flex-wrap items-center justify-center gap-x-2 gap-y-1 p-5 text-sm text-suave">
      Reservas con <Logo pequeno />
      <Link to="/ayuda" className="inline-flex min-h-11 items-center px-2 font-bold text-acento">
        Ayuda
      </Link>
    </footer>
  );
}
```

En `Panel.tsx`, en los dos `Mosaico` (dueño y barbero), al final:

```tsx
        <Baldosa a="/ayuda" Icono={CircleHelp} titulo="Ayuda" detalle="Cómo se hace" />
```

con `CircleHelp` en el import de `lucide-react`.

- [ ] **Step 5:** `npm test`, `npm run lint`. Esperado: PASS.

- [ ] **Step 6: Playwright.** En `pantallas.spec.ts`:

```ts
  { ruta: '/ayuda', sinSesion: true },
  { ruta: '/ayuda' },
  { ruta: '/ayuda/encender-caja' },
  { ruta: '/ayuda/registrar-mi-barberia', sinSesion: true },
```

- [ ] **Step 7:** En `CLAUDE.md`, en «Reglas del producto»:

```markdown
- Al cambiar una pantalla se revisa su respuesta en `web/src/features/ayuda/temas.ts`.
```

En `pendientes.md`, en «Siguiente»:

```markdown
| Probar que `soporte@parceflow.com` recibe correo | Spec 32: ya está creado en Email Routing; falta el envío de prueba antes de publicar |
| Leer la ayuda en el celular | Spec 32: que cada paso coincida con lo que se ve |
```

- [ ] **Step 8:** En `web/`: `npm run lint`, `npm test`, `npm run build`, `npx playwright test e2e/pantallas.spec.ts`. Esperado: PASS.

- [ ] **Step 9: Commit** `feat: la página de ayuda` (sin `[skip ci]`: es el último de la rama).

- [ ] **Step 10:** `git fetch`, comprobar que `develop` no avanzó, correr también `cargo fmt`, `clippy` y `cargo test --locked` en `backend/`, subir la rama una vez y entregar el título y la descripción del PR.
