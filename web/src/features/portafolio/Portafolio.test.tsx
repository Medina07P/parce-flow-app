import { fireEvent, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const BARBERIA = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'barbero' };
const BARBEROS = '/v1/barberias/1/barberos';
const RUTA = `${BARBEROS}/b1/portafolio`;
const MIO = {
  id: 'b1',
  nombre: 'Juan',
  identificador: 'juan',
  color: 0,
  descripcion: '',
  especialidades: [],
  instagram: null,
  tiktok: null,
  youtube: null,
  facebook: null,
  foto: null,
  activo: true,
  servicios: [],
  acceso: null,
  es_mio: true,
  horario: [],
};

const pieza = (n: number) => ({
  id: `p${n}`,
  red: null as string | null,
  enlace: null as string | null,
  portada: `/v1/fotos/${n}.jpg`,
  texto: '',
});

const album = (n: number, permiso_confirmado = true) => ({
  publicaciones: Array.from({ length: n }, (_, i) => pieza(i)),
  permiso_confirmado,
  maximo: 30,
});

function api(respuestas: Record<string, [number, unknown]>, rol = 'barbero') {
  return apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [BARBERIA] }],
    '/v1/barberias/1': [200, { ...BARBERIA, rol, estado: 'al_dia', moneda: 'COP' }],
    [BARBEROS]: [200, [MIO, { ...MIO, id: 'b2', nombre: 'Mateo', es_mio: false }]],
    ...respuestas,
  });
}

const abrir = async (ruta = '/b/el-corte/perfil/portafolio') => {
  montar(ruta, authFalsa(ANA));
  await screen.findByRole('heading', { name: 'Portafolio' });
};

const envio = (falsa: ReturnType<typeof apiFalsa>) =>
  falsa.mock.calls.filter(([, o]) => o?.method === 'POST').at(-1)![1]!.body as FormData;

const elegir = (etiqueta: string) =>
  fireEvent.change(screen.getByLabelText(etiqueta), {
    target: { files: [new File(['x'], 'corte.jpg', { type: 'image/jpeg' })] },
  });

const pulsar = (nombre: string) => fireEvent.click(screen.getByRole('button', { name: nombre }));

const escribirEnlace = (valor: string) =>
  fireEvent.change(screen.getByLabelText('Enlace del video'), { target: { value: valor } });

beforeEach(() => {
  vi.stubGlobal(
    'createImageBitmap',
    vi.fn(async () => ({ width: 800, height: 600 })),
  );
  vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue({
    drawImage: vi.fn(),
  } as never);
  vi.spyOn(HTMLCanvasElement.prototype, 'toBlob').mockImplementation((listo, tipo) =>
    listo(new Blob(['jpeg'], { type: tipo })),
  );
});
afterEach(() => vi.restoreAllMocks());

test('vacío invita a subir el primero', async () => {
  api({ [RUTA]: [200, album(0)] });
  await abrir();
  expect(screen.getByRole('heading', { name: 'Muestra tu primer corte' })).toBeTruthy();
  expect(screen.getByLabelText('Subir foto')).toBeTruthy();
  expect(screen.getByRole('button', { name: 'Agregar video' })).toBeTruthy();
  expect(screen.getByText('0 de 30')).toBeTruthy();
});

test('lleno no ofrece subir más', async () => {
  api({ [RUTA]: [200, album(30)] });
  await abrir();
  expect(screen.getByText(/Tienes las 30 publicaciones/)).toBeTruthy();
  expect(screen.getByText('30 de 30')).toBeTruthy();
  expect(screen.queryByLabelText('Subir foto')).toBeNull();
  expect(screen.queryByRole('button', { name: 'Agregar video' })).toBeNull();
});

test('publica una foto con su texto, como formulario', async () => {
  const falsa = api({ [RUTA]: [200, album(0)], [`POST ${RUTA}`]: [201, album(1)] });
  await abrir();
  elegir('Subir foto');
  await screen.findByRole('heading', { name: 'Nueva foto' });
  fireEvent.change(screen.getByLabelText('Texto (opcional)'), { target: { value: 'Degradado' } });
  pulsar('Publicar foto');

  await screen.findByText('Publicada');
  expect(screen.getByText('1 de 30')).toBeTruthy();
  const form = envio(falsa);
  expect(form.get('texto')).toBe('Degradado');
  expect((form.get('imagen') as Blob).type).toBe('image/jpeg');
  expect(form.get('acepta')).toBeNull();
  // El navegador pone el `Content-Type` con su límite.
  const [, opciones] = falsa.mock.calls.find(([, o]) => o?.method === 'POST')!;
  expect(Object.keys(opciones!.headers!)).toEqual(['Authorization']);
});

test('la primera vez pide el permiso antes de publicar', async () => {
  const falsa = api({ [RUTA]: [200, album(0, false)], [`POST ${RUTA}`]: [201, album(1)] });
  await abrir();
  pulsar('Subir foto');
  await screen.findByRole('heading', { name: 'Antes de publicar' });
  pulsar('Continuar');
  expect(screen.getByRole('alert').textContent).toContain('Marca la casilla');

  fireEvent.click(screen.getByRole('checkbox'));
  pulsar('Continuar');
  elegir('Elegir foto');
  await screen.findByRole('img', { name: 'Así se verá la foto' });
  pulsar('Publicar foto');

  await screen.findByText('Publicada');
  expect(envio(falsa).get('acepta')).toBe('si');
});

test('si no hay portada la pide, sin perder lo escrito', async () => {
  const falsa = api({
    [RUTA]: [200, album(0)],
    [`POST ${RUTA}`]: [422, { codigo: 'portada_requerida' }],
  });
  await abrir();
  pulsar('Agregar video');
  escribirEnlace('https://youtu.be/abc');
  fireEvent.change(screen.getByLabelText('Texto (opcional)'), { target: { value: 'Diseño' } });
  pulsar('Publicar video');

  await screen.findByText(/No pudimos traer la portada/);
  expect((screen.getByLabelText('Enlace del video') as HTMLInputElement).value).toBe(
    'https://youtu.be/abc',
  );
  expect((screen.getByLabelText('Texto (opcional)') as HTMLInputElement).value).toBe('Diseño');
  const boton = screen.getByRole('button', { name: 'Publicar video' }) as HTMLButtonElement;
  expect(boton.disabled).toBe(true);
  elegir('Elegir portada');
  await screen.findByRole('img', { name: 'Así se verá la foto' });
  pulsar('Publicar video');
  await waitFor(() => expect(envio(falsa).get('imagen')).not.toBeNull());
});

test('a Instagram le pide la portada de entrada', async () => {
  api({ [RUTA]: [200, album(0)] });
  await abrir();
  pulsar('Agregar video');
  escribirEnlace('https://www.instagram.com/reel/abc');
  expect(screen.getByText(/Instagram no entrega la portada/)).toBeTruthy();
  expect(screen.getByLabelText('Elegir portada')).toBeTruthy();
});

test('también se la pide a los enlaces de «Compartir»', async () => {
  api({ [RUTA]: [200, album(0)] });
  await abrir();
  pulsar('Agregar video');
  for (const [enlace, sitio] of [
    ['https://www.instagram.com/share/GJ9FORyQt', 'Instagram'],
    ['https://es-la.facebook.com/share/v/1AbCd/', 'Facebook'],
    ['https://web.facebook.com/reel/99', 'Facebook'],
  ]) {
    escribirEnlace(enlace);
    expect(screen.getByText(new RegExp(`${sitio} no entrega la portada`))).toBeTruthy();
  }
  escribirEnlace('https://facebook.com.malo.co/reel/99');
  expect(screen.queryByText(/no entrega la portada/)).toBeNull();
});

test('un enlace de otro sitio se explica', async () => {
  api({
    [RUTA]: [200, album(0)],
    [`POST ${RUTA}`]: [422, { codigo: 'enlace_no_valido' }],
  });
  await abrir();
  pulsar('Agregar video');
  escribirEnlace('https://vimeo.com/1');
  pulsar('Publicar video');
  await screen.findByText('Pega un enlace que empiece por https://. De YouTube, TikTok, Instagram, Facebook o Drive, el de un video o archivo, no el de un perfil o una carpeta.');
});

test('a Facebook le pide la portada de entrada; a Drive, no', async () => {
  api({ [RUTA]: [200, album(0)] });
  await abrir();
  pulsar('Agregar video');
  escribirEnlace('https://fb.watch/abc');
  expect(screen.getByText(/Facebook no entrega la portada/)).toBeTruthy();
  escribirEnlace('https://drive.google.com/file/d/abc/view');
  expect(screen.queryByLabelText('Elegir portada')).toBeNull();
  expect(screen.getByText(/cualquiera con el enlace/)).toBeTruthy();
});

test('quitar pide confirmar', async () => {
  const falsa = api({
    [RUTA]: [200, album(2)],
    [`DELETE ${RUTA}/p0`]: [200, album(1)],
  });
  await abrir();
  pulsar('Quitar publicación 1');
  expect(screen.getByRole('heading', { name: '¿Quitar esta publicación?' })).toBeTruthy();
  pulsar('Conservar');
  expect(falsa.mock.calls.some(([, o]) => o?.method === 'DELETE')).toBe(false);

  pulsar('Quitar publicación 1');
  pulsar('Quitar publicación');
  await screen.findByText('Publicación quitada.');
  expect(screen.getByText('1 de 30')).toBeTruthy();
});

test('cada video lleva el nombre de su red', async () => {
  const video = { ...pieza(1), red: 'tiktok', enlace: 'https://tiktok.com/v', texto: 'Diseño' };
  api({ [RUTA]: [200, { ...album(0), publicaciones: [video] }] });
  await abrir();
  expect(screen.getByRole('img', { name: 'Video en TikTok: Diseño' })).toBeTruthy();
  expect(screen.getByText('TikTok')).toBeTruthy();
});

test('el dueño vuelve al perfil del barbero', async () => {
  api({ [RUTA]: [200, album(0)] }, 'dueno');
  await abrir('/b/el-corte/barberos/b1/perfil/portafolio');
  const volver = screen.getByRole('link', { name: 'Perfil de Juan' });
  expect(volver.getAttribute('href')).toBe('/b/el-corte/barberos/b1/perfil');
});

test('sobre la ficha de otro muestra el rechazo del servidor', async () => {
  api({ [`${BARBEROS}/b2/portafolio`]: [403, { codigo: 'sin_permiso' }] });
  montar('/b/el-corte/barberos/b2/perfil/portafolio', authFalsa(ANA));
  await screen.findByRole('heading', { name: 'Sin permiso' });
});

test('«Mi perfil» lleva al portafolio y dice cuántas hay', async () => {
  api({ [RUTA]: [200, album(9)] });
  montar('/b/el-corte/perfil', authFalsa(ANA));
  const renglon = await screen.findByRole('link', { name: /9 de 30 publicaciones/ });
  expect(renglon.getAttribute('href')).toBe('/b/el-corte/perfil/portafolio');
});
