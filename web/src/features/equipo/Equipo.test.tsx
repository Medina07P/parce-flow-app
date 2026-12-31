import { fireEvent, screen, within } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const BARBERIA = {
  id: '1',
  slug: 'el-corte',
  nombre: 'El Corte',
  rol: 'dueno',
};
const CORTE = {
  id: 's1',
  nombre: 'Corte',
  duracion_min: 30,
  precio: 20000,
  visible: true,
  activo: true,
};
const SANTI = {
  id: 'b1',
  nombre: 'Santiago',
  color: 0,
  descripcion: 'Degradados.',
  identificador: 'santiago',
  especialidades: [] as string[],
  instagram: null,
  tiktok: null,
  youtube: null,
  facebook: null,
  foto: null as string | null,
  activo: true,
  servicios: ['s1'],
  acceso: null as { correo: string; activo: boolean; es_dueno: boolean } | null,
  es_mio: false,
  horario: [{ dia: 0, entrada: '09:00', salida: '19:00' }],
};
const INVITADO = {
  ...SANTI,
  acceso: { correo: 's@b.co', activo: false, es_dueno: false },
};
const ANA_FICHA = {
  ...SANTI,
  id: 'b2',
  nombre: 'Ana',
  es_mio: true,
  acceso: { correo: ANA.correo, activo: true, es_dueno: true },
};

const BARBEROS = '/v1/barberias/1/barberos';

function api(respuestas: Parameters<typeof apiFalsa>[0] = {}, rol = 'dueno') {
  return apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [BARBERIA] }],
    '/v1/barberias/1': [200, { ...BARBERIA, rol, estado: 'al_dia', moneda: 'COP' }],
    '/v1/barberias/1/servicios': [200, [CORTE]],
    [BARBEROS]: [200, [SANTI]],
    ...respuestas,
  });
}

const escribir = (etiqueta: string | RegExp, valor: string) =>
  fireEvent.change(screen.getByLabelText(etiqueta), {
    target: { value: valor },
  });
const pulsar = (nombre: string | RegExp) =>
  fireEvent.click(screen.getByRole('button', { name: nombre }));
const llamada = (falsa: ReturnType<typeof apiFalsa>, metodo: string) =>
  falsa.mock.calls.find(([, o]) => o?.method === metodo);
const cuerpo = (falsa: ReturnType<typeof apiFalsa>, metodo: string) =>
  JSON.parse(llamada(falsa, metodo)![1]!.body as string) as unknown;

test('la lista muestra cada acceso con su badge', async () => {
  api({
    [BARBEROS]: [200, [INVITADO, ANA_FICHA, { ...SANTI, id: 'b3', nombre: 'Juan' }]],
  });
  montar('/b/el-corte/barberos', authFalsa(ANA));

  const santi = await screen.findByRole('link', { name: /Santiago/ });
  expect(santi.getAttribute('href')).toBe('/b/el-corte/barberos/b1');
  expect(within(santi).getByText('Invitado')).toBeTruthy();
  expect(within(screen.getByRole('link', { name: /Juan/ })).getByText('Sin acceso')).toBeTruthy();
  expect(within(screen.getByRole('link', { name: /Ana/ })).getByText('Con acceso')).toBeTruthy();
  expect(screen.queryByRole('link', { name: 'Yo también corto' })).toBeNull();
});

test('el dueño crea su propia ficha', async () => {
  const falsa = api({
    [BARBEROS]: [200, []],
    [`POST ${BARBEROS}`]: [201, ANA_FICHA],
  });
  montar('/b/el-corte/barberos', authFalsa(ANA));

  fireEvent.click(await screen.findByRole('link', { name: 'Yo también corto' }));
  await screen.findByRole('heading', { name: 'Tu ficha de barbero' });
  escribir('Nombre', 'Ana');
  fireEvent.click(screen.getByRole('radio', { name: 'Lila' }));
  fireEvent.click(screen.getByRole('checkbox', { name: 'Corte' }));
  pulsar('Crear mi ficha');

  await screen.findByText('Barbero creado.');
  expect(cuerpo(falsa, 'POST')).toEqual({
    nombre: 'Ana',
    color: 4,
    servicios: ['s1'],
    activo: true,
    soy_yo: true,
  });
});

test('guarda los cambios de la ficha', async () => {
  const falsa = api({
    [`PATCH ${BARBEROS}/b1`]: [200, { ...SANTI, nombre: 'Santi' }],
  });
  montar('/b/el-corte/barberos/b1', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Santiago' });
  escribir('Nombre', 'Santi');
  pulsar('Guardar cambios');

  await screen.findByRole('heading', { name: 'Santi' });
  expect(cuerpo(falsa, 'PATCH')).toMatchObject({
    nombre: 'Santi',
    servicios: ['s1'],
  });
});

test('dar acceso deja copiar el enlace', async () => {
  const escritura = vi.fn(async () => {});
  vi.stubGlobal('navigator', {
    ...navigator,
    onLine: true,
    clipboard: { writeText: escritura },
  });
  const falsa = api({ [`PUT ${BARBEROS}/b1/acceso`]: [200, INVITADO] });
  montar('/b/el-corte/barberos/b1', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Santiago' });
  escribir('Correo de Santiago', 's@b.co');
  pulsar('Dar acceso');

  await screen.findByText('Invitado');
  expect(cuerpo(falsa, 'PUT')).toEqual({ correo: 's@b.co' });
  pulsar('Copiar enlace');
  await screen.findByText('Enlace copiado.');
  expect(escritura).toHaveBeenCalledWith(`${window.location.origin}/entrar`);
});

test('quitar el acceso pide confirmación', async () => {
  const falsa = api({
    [BARBEROS]: [200, [INVITADO]],
    [`DELETE ${BARBEROS}/b1/acceso`]: [200, SANTI],
  });
  montar('/b/el-corte/barberos/b1', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Santiago' });
  pulsar('Quitar acceso');
  expect(llamada(falsa, 'DELETE')).toBeUndefined();
  pulsar('Sí, quitar');

  await screen.findByLabelText('Correo de Santiago');
});

test('en la ficha del dueño no se quita el acceso', async () => {
  api({ [BARBEROS]: [200, [ANA_FICHA]] });
  montar('/b/el-corte/barberos/b2', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Ana' });
  expect(screen.queryByRole('button', { name: 'Quitar acceso' })).toBeNull();
});

test('el barbero edita su descripción en Mi perfil', async () => {
  const mio = { ...SANTI, es_mio: true };
  const falsa = api(
    { [BARBEROS]: [200, [mio]], [`PATCH ${BARBEROS}/b1/perfil`]: [200, mio] },
    'barbero',
  );
  montar('/b/el-corte/perfil', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Mi perfil' });
  escribir('Descripción', 'Barbas.');
  pulsar('Guardar perfil');

  await screen.findByText('Perfil guardado.');
  expect(cuerpo(falsa, 'PATCH')).toEqual({
    descripcion: 'Barbas.',
    especialidades: [],
    instagram: null,
    tiktok: null,
    youtube: null,
    facebook: null,
  });
});

const elegir = () =>
  fireEvent.change(screen.getByLabelText('Subir foto'), {
    target: { files: [new File(['x'], 'yo.jpg', { type: 'image/jpeg' })] },
  });

test('un archivo que no es imagen se rechaza antes de enviarlo', async () => {
  vi.stubGlobal(
    'createImageBitmap',
    vi.fn(async () => Promise.reject(new Error('no'))),
  );
  const falsa = api({ [BARBEROS]: [200, [{ ...SANTI, es_mio: true }]] }, 'barbero');
  montar('/b/el-corte/perfil', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Mi perfil' });
  elegir();

  await screen.findByText(/no es una imagen que podamos usar/);
  expect(llamada(falsa, 'PUT')).toBeUndefined();
});

test('recorta la foto y la sube como JPEG', async () => {
  vi.stubGlobal(
    'createImageBitmap',
    vi.fn(async () => ({ width: 800, height: 600 })),
  );
  const contexto = {
    drawImage: vi.fn(),
  } as unknown as CanvasRenderingContext2D;
  vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(contexto as never);
  vi.spyOn(HTMLCanvasElement.prototype, 'toBlob').mockImplementation((listo, tipo) =>
    listo(new Blob(['jpeg'], { type: tipo })),
  );
  const mio = { ...SANTI, es_mio: true };
  const falsa = api(
    {
      [BARBEROS]: [200, [mio]],
      [`PUT ${BARBEROS}/b1/foto`]: [200, { ...mio, foto: '/v1/fotos/a.jpg' }],
    },
    'barbero',
  );
  montar('/b/el-corte/perfil', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Mi perfil' });
  elegir();
  fireEvent.click(await screen.findByRole('button', { name: 'Usar esta foto' }));

  await screen.findByText('Foto guardada.');
  const [, opciones] = llamada(falsa, 'PUT')!;
  expect((opciones!.body as Blob).type).toBe('image/jpeg');
  expect((opciones!.headers as Record<string, string>)['Content-Type']).toBe('image/jpeg');
  expect(screen.getByLabelText('Cambiar foto')).toBeTruthy();
  vi.restoreAllMocks();
});
