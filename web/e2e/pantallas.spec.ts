import { expect, test, type Page } from '@playwright/test';
import { fingirApi, type Caso } from './datos';

/** Desde el celular más angosto hasta el computador, también en horizontal. */
const TAMANOS = [
  [320, 568],
  [360, 740],
  [430, 932],
  [667, 375],
  [768, 1024],
  [1280, 800],
];

interface Pantalla {
  ruta: string;
  caso?: Caso;
  sinSesion?: boolean;
  /** Una pantalla que se rompe al pintarse. */
  falla?: boolean;
  /** Toques para llegar a lo que no se ve al entrar. */
  antes?: (page: Page) => Promise<void>;
}

const B = '/b/compadres';

async function reservaCompleta(page: Page) {
  const tocar = (nombre: string) =>
    page.locator(`label:has(input[name=${nombre}])`).first().click();
  await tocar('servicio');
  await tocar('barbero');
  await tocar('dia');
  await tocar('hora');
}

/** Sin horas: el formulario de la lista de espera, con un nombre largo. */
async function diaLleno(page: Page) {
  const tocar = (nombre: string) =>
    page.locator(`label:has(input[name=${nombre}])`).first().click();
  await tocar('servicio');
  await tocar('barbero');
  await tocar('dia');
  await page.getByRole('button', { name: 'Avísenme si se libera' }).click();
  await page.getByLabel('Nombre', { exact: true }).fill('Maximiliano José Rodríguez Bustamante');
}

const agregarVideo = (page: Page) => page.getByRole('button', { name: 'Agregar video' }).click();

const abrirCita = (page: Page) => page.getByRole('button', { name: /Por confirmar/ }).click();

async function pedirCancelar(page: Page) {
  await abrirCita(page);
  await page.getByRole('button', { name: 'Cancelar la cita' }).click();
}

const pedirCancelarCita = (page: Page) =>
  page.getByRole('button', { name: 'Cancelar mi cita' }).click();

const desdeHueco = (page: Page) =>
  page
    .getByRole('link', { name: /Agendar, libre/ })
    .first()
    .click();

/** Todo elegido y escrito largo: la boleta con su texto más alto. */
async function citaLlena(page: Page) {
  await page.locator('label:has(input[name=servicio])').first().click();
  const barbero = page.locator('label:has(input[name=barbero])');
  if (await barbero.count()) await barbero.first().click();
  await page.getByLabel('Nombre').fill('Maximiliano José');
  await page.getByLabel(/Celular/).fill('3000000000');
  await page.getByLabel('Otra hora').fill('12:30');
}

async function sinLlenar(page: Page) {
  await page.getByRole('button', { name: 'Agendar cita' }).click();
  await expect(page.getByText('Elige un servicio.')).toBeVisible();
}

/** Los clientes sugeridos, abiertos bajo el nombre. */
async function buscarCliente(page: Page) {
  await page.getByLabel('Nombre').fill('cam');
  await expect(page.getByRole('list', { name: 'Clientes registrados' })).toBeVisible();
}

/** La hoja para avisar sale al guardar un cambio. */
async function reprogramar(page: Page) {
  await page.getByLabel('Otra hora').fill('15:00');
  await page.getByRole('button', { name: /Guardar cambio|de todas formas/ }).click();
  await expect(page.getByRole('heading', { name: /Avísale a/ })).toBeVisible();
}

/** La hoja de una cita del permiso: la primera no tiene a quién pasar; la segunda sí. */
async function pasar(page: Page, fila: number) {
  await page.getByRole('button', { name: 'Pasar a otro barbero' }).nth(fila).click();
}
const sinNadie = async (page: Page) => {
  await pasar(page, 0);
  await expect(page.getByText(/Nadie que haga/)).toBeVisible();
};
const conBarberos = async (page: Page) => {
  await pasar(page, 1);
  await expect(page.getByText(/Libre a esa hora/).first()).toBeVisible();
};
async function resuelta(page: Page) {
  await conBarberos(page);
  await page.getByRole('button', { name: /Libre a esa hora/ }).click();
  await page.getByRole('button', { name: 'Ahora no' }).click();
  await expect(page.getByText(/^Pasó a/)).toBeVisible();
}

const editarNota = (page: Page) => page.getByRole('button', { name: 'Editar nota' }).click();

async function notaEnLaCita(page: Page) {
  await abrirCita(page);
  await expect(page.getByRole('button', { name: 'Editar nota' })).toBeVisible();
}

async function editarEnLaCita(page: Page) {
  await abrirCita(page);
  await editarNota(page);
}

const tocar = (nombre: string) => (page: Page) =>
  page.getByRole('button', { name: nombre }).click();

/** Primera vez: el permiso, y luego el video que pide subir su portada. */
async function videoDeInstagram(page: Page) {
  await tocar('Agregar video')(page);
  await page.getByRole('checkbox').check();
  await tocar('Continuar')(page);
  await page.getByLabel('Enlace del video').fill('https://instagram.com/reel/abc');
  await expect(page.getByText(/no entrega la portada/)).toBeVisible();
}

const abrirAtendida = async (page: Page) => {
  await page.getByRole('button', { name: /Atendida/ }).first().click();
  await expect(page.getByRole('link', { name: 'Pedir calificación' })).toBeVisible();
};

const PANTALLAS: Pantalla[] = [
  { ruta: '/entrar', sinSesion: true },
  { ruta: '/ayuda', sinSesion: true },
  { ruta: '/ayuda' },
  { ruta: '/ayuda/encender-caja' },
  { ruta: '/ayuda/registrar-mi-barberia', sinSesion: true },
  { ruta: '/' },
  { ruta: '/', caso: 'sin-barberia' },
  { ruta: '/crear', caso: 'sin-barberia' },
  { ruta: `${B}/panel` },
  { ruta: `${B}/panel`, caso: 'sin-configurar' },
  { ruta: `${B}/panel`, caso: 'barbero' },
  { ruta: `${B}/panel`, antes: abrirCita },
  { ruta: `${B}/panel`, antes: pedirCancelar },
  { ruta: `${B}/citas/nueva` },
  { ruta: `${B}/citas/nueva`, caso: 'barbero' },
  { ruta: `${B}/citas/nueva`, antes: citaLlena },
  { ruta: `${B}/citas/nueva`, caso: 'barbero', antes: citaLlena },
  { ruta: `${B}/citas/nueva`, antes: sinLlenar },
  { ruta: `${B}/citas/nueva`, antes: buscarCliente },
  { ruta: `${B}/panel`, antes: desdeHueco },
  { ruta: `${B}/citas/c2?fecha=2026-12-26` },
  { ruta: `${B}/citas/c2?fecha=2026-12-26`, caso: 'barbero' },
  { ruta: `${B}/citas/c2?fecha=2026-12-26`, antes: reprogramar },
  { ruta: `${B}/citas/no-esta?fecha=2026-12-26` },
  { ruta: `${B}/solicitudes` },
  { ruta: `${B}/mas` },
  { ruta: `${B}/mas`, caso: 'barbero' },
  { ruta: `${B}/clientes` },
  { ruta: `${B}/clientes`, caso: 'sin-configurar' },
  { ruta: `${B}/clientes`, antes: tocar('Descargar lista') },
  { ruta: `${B}/clientes/k1` },
  {
    ruta: `${B}/clientes/k1`,
    antes: (page: Page) => page.getByRole('button', { name: 'Anonimizar cliente' }).click(),
  },
  { ruta: `${B}/clientes/k1`, antes: editarNota },
  {
    ruta: `${B}/clientes/k1`,
    antes: (page: Page) => page.getByRole('button', { name: 'Editar', exact: true }).click(),
  },
  { ruta: `${B}/panel`, caso: 'barbero', antes: notaEnLaCita },
  { ruta: `${B}/panel`, caso: 'barbero', antes: editarEnLaCita },
  { ruta: `${B}/servicios` },
  { ruta: `${B}/servicios/nuevo` },
  { ruta: `${B}/servicios/s1` },
  { ruta: `${B}/ajustes` },
  { ruta: `${B}/mi-pagina` },
  { ruta: `${B}/barberos` },
  { ruta: `${B}/barberos/nuevo` },
  { ruta: `${B}/barberos/b1` },
  { ruta: `${B}/barberos/b1/perfil` },
  { ruta: `${B}/barberos/b1/perfil/portafolio` },
  { ruta: `${B}/barberos/b1/perfil/portafolio`, antes: tocar('Quitar publicación 1') },
  { ruta: `${B}/barberos/b1/perfil/portafolio`, antes: tocar('Agregar video') },
  { ruta: `${B}/perfil/portafolio`, caso: 'barbero' },
  { ruta: `${B}/perfil/portafolio`, caso: 'barbero', antes: tocar('Subir foto') },
  { ruta: `${B}/perfil/portafolio`, caso: 'barbero', antes: videoDeInstagram },
  { ruta: `${B}/barberos/b1/horario` },
  { ruta: `${B}/barberos/b1/horario/0` },
  { ruta: `${B}/horario`, caso: 'barbero' },
  { ruta: `${B}/permisos` },
  { ruta: `${B}/permisos`, caso: 'barbero' },
  { ruta: `${B}/permisos/nuevo` },
  { ruta: `${B}/permisos/p1` },
  { ruta: `${B}/permisos/p1/citas` },
  { ruta: `${B}/permisos/p2/citas` },
  { ruta: `${B}/permisos/p1/citas`, antes: conBarberos },
  { ruta: `${B}/permisos/p1/citas`, antes: sinNadie },
  { ruta: `${B}/permisos/p1/citas`, antes: resuelta },
  { ruta: `${B}/perfil`, caso: 'barbero' },
  { ruta: '/admin' },
  { ruta: '/admin/barberias/nueva' },
  { ruta: '/admin/barberias/1' },
  { ruta: '/admin/errores' },
  { ruta: '/admin/errores', antes: (page: Page) => page.getByText('Ver traza').click() },
  { ruta: B, sinSesion: true },
  // Sin nada publicado: como estaba antes de «Mi página».
  { ruta: B, sinSesion: true, caso: 'sin-configurar' },
  { ruta: B, sinSesion: true, antes: reservaCompleta },
  { ruta: B, sinSesion: true, caso: 'dia-lleno', antes: diaLleno },
  { ruta: `${B}/con/maximiliano`, sinSesion: true },
  { ruta: `${B}/con/maximiliano?trabajo=t1`, sinSesion: true },
  { ruta: `${B}/con/maximiliano?trabajo=t2`, sinSesion: true },
  { ruta: `${B}/barberos/b1/perfil/portafolio`, antes: agregarVideo },
  { ruta: `${B}/con/nadie`, sinSesion: true },
  { ruta: `${B}?barbero=maximiliano`, sinSesion: true },
  { ruta: '/c#abc', sinSesion: true },
  { ruta: '/c#abc', sinSesion: true, antes: pedirCancelarCita },
  { ruta: '/c#atendida', sinSesion: true },
  { ruta: '/c#hecha', sinSesion: true },
  { ruta: '/c', sinSesion: true },
  { ruta: `${B}/calificaciones` },
  { ruta: `${B}/calificaciones`, caso: 'barbero' },
  { ruta: `${B}/panel`, antes: abrirAtendida },
  { ruta: '/privacidad', sinSesion: true },
  { ruta: '/', sinSesion: true },
  { ruta: '/mi', sinSesion: true },
  { ruta: '/mi' },
  { ruta: '/mi', caso: 'sin-configurar' },
  { ruta: '/mi', antes: tocar('Eliminar mi cuenta') },
  { ruta: '/mi/guardar#abc', sinSesion: true },
  { ruta: `${B}/reportes` },
  { ruta: `${B}/reportes`, caso: 'barbero' },
  { ruta: `${B}/reportes?periodo=mes` },
  { ruta: '/no-existe', sinSesion: true },
  { ruta: '/no-existe' },
  { ruta: '/', falla: true },
];

/** Lo que se sale de la pantalla o quedó muy pequeño para el dedo. */
function revisar() {
  const ancho = document.documentElement.clientWidth;
  const fallas: string[] = [];
  const nombre = (e: Element) =>
    `${e.tagName.toLowerCase()} «${(e.textContent || e.getAttribute('aria-label') || '').trim().slice(0, 40)}»`;
  if (document.documentElement.scrollWidth > ancho) fallas.push('la página se desplaza de lado');
  for (const e of document.querySelectorAll('#raiz *')) {
    // Lo que se desliza de lado a propósito, y el dibujo de los SVG.
    if (e.closest('.overflow-x-auto, svg')) continue;
    const caja = e.getBoundingClientRect();
    if (caja.width && (caja.right > ancho + 1 || caja.left < -1))
      fallas.push(`se sale: ${nombre(e)}`);
  }
  const tocables =
    'button, a, select, textarea, input:not([type=radio]):not([type=checkbox]), label:has(input[type=radio]), label:has(input[type=checkbox])';
  for (const e of document.querySelectorAll<HTMLElement>(tocables)) {
    // Un enlace dentro de una frase no es un botón.
    if (e.tagName === 'A' && getComputedStyle(e).display === 'inline') continue;
    const { width, height } = e.getBoundingClientRect();
    if (width && height && (width < 43.5 || height < 43.5)) {
      fallas.push(`pequeño (${Math.round(width)}×${Math.round(height)}): ${nombre(e)}`);
    }
  }
  return [...new Set(fallas)].slice(0, 6);
}

for (const [i, pantalla] of PANTALLAS.entries()) {
  const { ruta, caso = 'dueno', sinSesion, antes, falla } = pantalla;
  test(`${i + 1}. ${ruta} (${caso}${antes ? ', completa' : ''}${falla ? ', falla' : ''}) cabe en todas las pantallas`, async ({
    page,
  }) => {
    test.setTimeout(90_000);
    await fingirApi(page, caso);
    const fallas: string[] = [];
    // La letra grande es la del teléfono de quien ve poco.
    for (const letra of [16, 20]) {
      for (const [width, height] of TAMANOS) {
        await page.setViewportSize({ width, height });
        await page.goto(
          `/e2e/vitrina.html?ruta=${encodeURIComponent(ruta)}${sinSesion ? '&sin-sesion' : ''}${falla ? '&falla' : ''}`,
        );
        await page.addStyleTag({ content: `html { font-size: ${letra}px }` });
        await expect(page.locator('#raiz h1, #raiz h2').first()).toBeVisible();
        await expect(page.getByRole('status', { name: /cargando/i })).toHaveCount(0);
        await antes?.(page);
        for (const falla of await page.evaluate(revisar)) {
          fallas.push(`${width}×${height} letra ${letra}: ${falla}`);
        }
      }
    }
    expect(fallas).toEqual([]);
  });
}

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
