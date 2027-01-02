import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, test } from 'vitest';
import { apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const BASE = '/v1/publico/barberias/el-corte';
const JUAN = {
  id: 'b1',
  nombre: 'Juan',
  identificador: 'juan',
  color: 0,
  descripcion: 'Degradados.',
  especialidades: ['Barba'],
  instagram: 'https://instagram.com/juan',
  tiktok: null,
  youtube: null,
  facebook: null,
  foto: null,
  servicios: ['s1'],
  promedio: null,
  calificaciones: 0,
};
const PORTADA = {
  nombre: 'El Corte',
  whatsapp: null,
  moneda: 'COP',
  hoy: '2026-12-30',
  recibe_reservas: true,
  servicios: [{ id: 's1', nombre: 'Corte', duracion_min: 30, precio: 20000 }],
  barberos: [JUAN],
};

test('muestra el perfil y lleva a reservar con él', async () => {
  apiFalsa({ [BASE]: [200, PORTADA] });
  montar('/b/el-corte/con/juan', authFalsa(null));

  await screen.findByRole('heading', { name: 'Juan' });
  expect(screen.getByText('Barba')).toBeTruthy();
  const instagram = screen.getByRole('link', { name: 'Instagram' });
  expect(instagram.getAttribute('href')).toBe('https://instagram.com/juan');
  expect(instagram.getAttribute('rel')).toContain('noopener');
  expect(screen.queryByRole('link', { name: 'TikTok' })).toBeNull();
  const reservar = screen.getByRole('link', { name: 'Reservar con Juan' });
  expect(reservar.getAttribute('href')).toBe('/b/el-corte?barbero=juan');
});

test.each([
  ['un barbero que no está', '/b/el-corte/con/nadie', PORTADA],
  ['una barbería que no recibe', '/b/el-corte/con/juan', { ...PORTADA, recibe_reservas: false }],
])('no muestra nada de %s', async (_, ruta, portada) => {
  apiFalsa({ [BASE]: [200, portada] });
  montar(ruta, authFalsa(null));

  await screen.findByRole('heading', { name: 'Esta página no está disponible' });
  expect(screen.queryByText('Degradados.')).toBeNull();
});

const TRABAJOS = `${BASE}/barberos/juan`;
const VIDEO = {
  id: 'v1',
  red: 'tiktok',
  enlace: 'https://tiktok.com/@juan/video/1',
  reproductor: 'https://www.tiktok.com/player/v1/1',
  portada: '/v1/fotos/v.jpg',
  texto: 'Así quedó el diseño',
};
const FOTO = { id: 'f1', red: null, enlace: null, portada: '/v1/fotos/f.jpg', texto: '' };

test('muestra sus trabajos y abre cada uno', async () => {
  apiFalsa({ [BASE]: [200, PORTADA], [TRABAJOS]: [200, { publicaciones: [VIDEO, FOTO] }] });
  montar('/b/el-corte/con/juan', authFalsa(null));

  await screen.findByRole('heading', { name: 'Sus trabajos' });
  expect(screen.getByRole('button', { name: 'Foto' })).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Video en TikTok: Así quedó el diseño' }));

  expect(screen.getByRole('heading', { name: 'Trabajo de Juan' })).toBeTruthy();
  const ver = screen.getByRole('link', { name: 'Abrir en TikTok' });
  expect(ver.getAttribute('href')).toBe(VIDEO.enlace);
  expect(ver.getAttribute('target')).toBe('_blank');
  expect(ver.getAttribute('rel')).toBe('noopener noreferrer');
  expect(screen.getByText('Así quedó el diseño')).toBeTruthy();
  const reservar = screen.getByRole('link', { name: 'Reservar con Juan' });
  expect(reservar.getAttribute('href')).toBe('/b/el-corte?barbero=juan');

  fireEvent.click(screen.getByRole('link', { name: 'Juan' }));
  expect(screen.getByRole('heading', { name: 'Sus trabajos' })).toBeTruthy();
});

test('un trabajo que no existe muestra la página', async () => {
  apiFalsa({ [BASE]: [200, PORTADA], [TRABAJOS]: [200, { publicaciones: [FOTO] }] });
  montar('/b/el-corte/con/juan?trabajo=no-esta', authFalsa(null));
  await screen.findByRole('heading', { name: 'Sus trabajos' });
});

test.each([
  ['no hay publicaciones', [200, { publicaciones: [] }]],
  ['falla la consulta', [503, { codigo: 'no_disponible' }]],
] as [string, [number, unknown]][])('sin sección de trabajos si %s', async (_, respuesta) => {
  const falsa = apiFalsa({ [BASE]: [200, PORTADA], [TRABAJOS]: respuesta });
  montar('/b/el-corte/con/juan', authFalsa(null));

  await screen.findByRole('heading', { name: 'Juan' });
  await waitFor(() => expect(falsa.mock.calls.some(([url]) => url === TRABAJOS)).toBe(true));
  expect(screen.queryByRole('heading', { name: 'Sus trabajos' })).toBeNull();
});

test('sin horario muestra su perfil y sus trabajos, sin ofrecer reservar con él', async () => {
  apiFalsa({
    [BASE]: [200, { ...PORTADA, barberos: [{ ...JUAN, servicios: [] }] }],
    [TRABAJOS]: [200, { publicaciones: [FOTO] }],
  });
  montar('/b/el-corte/con/juan', authFalsa(null));

  await screen.findByRole('heading', { name: 'Sus trabajos' });
  expect(screen.getByText('Juan todavía no recibe reservas en línea.')).toBeTruthy();
  expect(screen.queryByRole('link', { name: 'Reservar con Juan' })).toBeNull();

  fireEvent.click(screen.getByRole('button', { name: 'Foto' }));
  expect(screen.getByRole('heading', { name: 'Trabajo de Juan' })).toBeTruthy();
  expect(screen.queryByRole('link', { name: 'Reservar con Juan' })).toBeNull();
});

test('lleva el logo y la paleta de la barbería', async () => {
  apiFalsa({ [BASE]: [200, { ...PORTADA, logo: 'l.jpg', paleta: 'corozo' }] });
  montar('/b/el-corte/con/juan', authFalsa(null));

  await screen.findByRole('heading', { name: 'Juan' });
  expect(document.querySelector('img[src="/v1/fotos/l.jpg"]')).not.toBeNull();
  await waitFor(() => expect(document.documentElement.dataset.paleta).toBe('corozo'));
});

const OPINIONES = `${BASE}/barberos/juan/calificaciones`;
const opinion = (nombre: string, mes: string) => ({
  estrellas: 5,
  nombre,
  comentario: `Comentario de ${nombre}`,
  mes,
});

test('muestra el promedio y los comentarios, y trae más', async () => {
  const una = { promedio: 4.8, total: 23, hay_mas: true, lista: [opinion('Mateo', '2026-12')] };
  const otra = { ...una, hay_mas: false, lista: [opinion('Ana', '2025-11')] };
  apiFalsa({
    [BASE]: [200, PORTADA],
    [OPINIONES]: [200, una],
    [`${OPINIONES}?pagina=1`]: [200, otra],
  });
  montar('/b/el-corte/con/juan', authFalsa(null));

  await screen.findByText('4,8');
  screen.getByText('23 calificaciones');
  screen.getByText('Mateo · diciembre');
  fireEvent.click(screen.getByRole('button', { name: 'Ver más' }));
  await screen.findByText('Ana · noviembre de 2025');
  screen.getByText('Comentario de Mateo');
  expect(screen.queryByRole('button', { name: 'Ver más' })).toBeNull();
});

test('sin calificaciones lo dice', async () => {
  apiFalsa({
    [BASE]: [200, PORTADA],
    [OPINIONES]: [200, { promedio: null, total: 0, hay_mas: false, lista: [] }],
  });
  montar('/b/el-corte/con/juan', authFalsa(null));

  await screen.findByText('Sin calificaciones todavía.');
});

test('lleva la portada de la barbería', async () => {
  apiFalsa({ [BASE]: [200, { ...PORTADA, portada: 'p.jpg' }] });
  montar('/b/el-corte/con/juan', authFalsa(null));

  await screen.findByRole('heading', { name: 'Juan' });
  expect(document.querySelector('img[src="/v1/fotos/p.jpg"]')).not.toBeNull();
});

const abrirTrabajo = async (id: string) => {
  apiFalsa({ [BASE]: [200, PORTADA], [TRABAJOS]: [200, { publicaciones: [VIDEO, FOTO] }] });
  montar(`/b/el-corte/con/juan?trabajo=${id}`, authFalsa(null));
  await screen.findByRole('heading', { name: 'Trabajo de Juan' });
};
const reproductor = () => document.querySelector('iframe');
const flecha = (nombre: 'Anterior' | 'Siguiente') =>
  screen.getByRole('button', { name: nombre }) as HTMLButtonElement;

test('el reproductor se carga al tocar y se quita al pasar de pieza', async () => {
  await abrirTrabajo('v1');
  expect(reproductor()).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'Reproducir' }));
  expect(reproductor()!.getAttribute('src')).toBe(VIDEO.reproductor);
  expect(reproductor()!.getAttribute('sandbox')).toContain('allow-scripts');

  fireEvent.click(flecha('Siguiente'));
  expect(reproductor()).toBeNull();
  expect(screen.queryByRole('button', { name: 'Reproducir' })).toBeNull();
  fireEvent.click(flecha('Anterior'));
  expect(reproductor()).toBeNull();
});

test('muestra la posición y los extremos', async () => {
  await abrirTrabajo('v1');
  expect(screen.getByText('1 de 2')).toBeTruthy();
  expect(flecha('Anterior').disabled).toBe(true);
  fireEvent.click(flecha('Siguiente'));
  expect(screen.getByText('2 de 2')).toBeTruthy();
  expect(flecha('Siguiente').disabled).toBe(true);
});

test('se pasa con el teclado y se cierra con Esc', async () => {
  await abrirTrabajo('v1');
  fireEvent.keyDown(window, { key: 'ArrowRight' });
  expect(screen.getByText('2 de 2')).toBeTruthy();
  fireEvent.keyDown(window, { key: 'ArrowLeft' });
  expect(screen.getByText('1 de 2')).toBeTruthy();
  fireEvent.keyDown(window, { key: 'Escape' });
  expect(screen.getByRole('heading', { name: 'Sus trabajos' })).toBeTruthy();
});

test('deslizar hacia los lados pasa de pieza; hacia abajo, no', async () => {
  await abrirTrabajo('v1');
  const deslizar = (dx: number, dy: number) => {
    const pieza = screen.getByTestId('pieza');
    fireEvent.touchStart(pieza, { touches: [{ clientX: 200, clientY: 200 }] });
    fireEvent.touchEnd(pieza, { changedTouches: [{ clientX: 200 + dx, clientY: 200 + dy }] });
  };
  deslizar(-60, 120);
  expect(screen.getByText('1 de 2')).toBeTruthy();
  deslizar(-80, 10);
  expect(screen.getByText('2 de 2')).toBeTruthy();
  deslizar(80, 10);
  expect(screen.getByText('1 de 2')).toBeTruthy();
});

test('un archivo de video se ve en su reproductor, sin iframe', async () => {
  const archivo = {
    ...VIDEO,
    red: 'web',
    enlace: 'https://videos.ejemplo.com/a.mp4',
    reproductor: 'https://videos.ejemplo.com/a.mp4',
    archivo: true,
  };
  apiFalsa({ [BASE]: [200, PORTADA], [TRABAJOS]: [200, { publicaciones: [archivo] }] });
  montar('/b/el-corte/con/juan?trabajo=v1', authFalsa(null));
  fireEvent.click(await screen.findByRole('button', { name: 'Reproducir' }));
  expect(document.querySelector('video')!.getAttribute('src')).toBe(archivo.reproductor);
  expect(document.querySelector('iframe')).toBeNull();
});

test('el reproductor de otro sitio va más encerrado', async () => {
  const ajeno = {
    ...VIDEO,
    red: 'web',
    enlace: 'https://www.pexels.com/video/1/',
    reproductor: 'https://www.pexels.com/embed/1',
  };
  apiFalsa({ [BASE]: [200, PORTADA], [TRABAJOS]: [200, { publicaciones: [ajeno] }] });
  montar('/b/el-corte/con/juan?trabajo=v1', authFalsa(null));
  fireEvent.click(await screen.findByRole('button', { name: 'Reproducir' }));
  expect(document.querySelector('iframe')!.getAttribute('sandbox')).toBe(
    'allow-scripts allow-same-origin allow-presentation',
  );
  expect(screen.getByRole('link', { name: 'Abrir en pexels.com' })).toBeTruthy();
});

test('sin reproductor queda la portada y el enlace a su sitio', async () => {
  const pagina = { ...VIDEO, red: 'web', enlace: 'https://www.pexels.com/foto/1', reproductor: null };
  apiFalsa({ [BASE]: [200, PORTADA], [TRABAJOS]: [200, { publicaciones: [pagina] }] });
  montar('/b/el-corte/con/juan?trabajo=v1', authFalsa(null));
  await screen.findByRole('link', { name: 'Abrir en pexels.com' });
  expect(screen.queryByRole('button', { name: 'Reproducir' })).toBeNull();
});
