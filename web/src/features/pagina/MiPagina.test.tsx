import { fireEvent, screen } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const BARBERIA = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const PAGINA = {
  descripcion: 'Sin afán.',
  direccion: 'Calle 5',
  mapa: null,
  instagram: 'https://instagram.com/elcorte',
  tiktok: null,
  youtube: null,
  facebook: null,
  paleta: 'chiva',
  fondo: null,
  logo: null,
  portada: null,
};
const RUTA = '/v1/barberias/1/pagina';

function api(extra: Parameters<typeof apiFalsa>[0] = {}, rol = 'dueno') {
  return apiFalsa({
    '/v1/yo': [
      200,
      { correo: ANA.correo, es_superadmin: false, barberias: [{ ...BARBERIA, rol }] },
    ],
    '/v1/barberias/1': [200, { ...BARBERIA, rol, estado: 'al_dia', moneda: 'COP' }],
    '/v1/barberias/1/servicios': [200, []],
    '/v1/barberias/1/barberos': [200, []],
    [RUTA]: [200, PAGINA],
    ...extra,
  });
}

test('llega con lo guardado y guarda los cambios', async () => {
  const falsa = api({ [`PATCH ${RUTA}`]: [200, PAGINA] });
  montar('/b/el-corte/mi-pagina', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Mi página' });
  expect(screen.getByRole('link', { name: 'Ver página' }).getAttribute('href')).toBe('/b/el-corte');
  const descripcion = screen.getByLabelText('Descripción') as HTMLTextAreaElement;
  expect(descripcion.value).toBe('Sin afán.');
  fireEvent.change(screen.getByLabelText('Enlace al mapa'), {
    target: { value: ' https://waze.com/ul ' },
  });
  fireEvent.change(screen.getByLabelText('Instagram'), { target: { value: '' } });
  fireEvent.click(screen.getByRole('radio', { name: 'Mora' }));
  fireEvent.click(screen.getByRole('button', { name: 'Guardar página' }));

  await screen.findByText('Página guardada.');
  const [, opciones] = falsa.mock.calls.find(([, o]) => o?.method === 'PATCH')!;
  expect(JSON.parse(opciones!.body as string)).toEqual({
    descripcion: 'Sin afán.',
    direccion: 'Calle 5',
    mapa: 'https://waze.com/ul',
    instagram: null,
    tiktok: null,
    youtube: null,
    facebook: null,
    paleta: 'mora',
    fondo: null,
  });
});

test('si un dato no sirve, el motivo sale junto al botón', async () => {
  api({ [`PATCH ${RUTA}`]: [422, { codigo: 'dato_no_valido', campo: 'mapa' }] });
  montar('/b/el-corte/mi-pagina', authFalsa(ANA));

  const guardar = await screen.findByRole('button', { name: 'Guardar página' });
  fireEvent.click(guardar);
  const motivo = await screen.findByRole('alert');
  expect(motivo.textContent).toContain('Google Maps o Waze');
  expect(guardar.closest('form')!.contains(motivo)).toBe(true);
});

test('el dueño la encuentra en «Más»', async () => {
  api();
  montar('/b/el-corte/mas', authFalsa(ANA));
  const renglon = await screen.findByRole('link', { name: /Mi página/ });
  expect(renglon.getAttribute('href')).toBe('/b/el-corte/mi-pagina');
});

test('el barbero no la ve ni entra', async () => {
  const falsa = api({}, 'barbero');
  montar('/b/el-corte/mas', authFalsa(ANA));
  await screen.findByRole('link', { name: /Mi perfil/ });
  expect(screen.queryByRole('link', { name: /Mi página/ })).toBeNull();

  montar('/b/el-corte/mi-pagina', authFalsa(ANA));
  await screen.findAllByRole('link', { name: /Mi perfil/ });
  expect(screen.queryByRole('heading', { name: 'Mi página' })).toBeNull();
  expect(falsa.mock.calls.some(([url]) => url === RUTA)).toBe(false);
});

test('quita el logo y la portada, sin tocar lo que se está escribiendo', async () => {
  const falsa = api({
    [RUTA]: [200, { ...PAGINA, logo: '/v1/fotos/l.jpg' }],
    [`DELETE ${RUTA}/logo`]: [200, PAGINA],
  });
  montar('/b/el-corte/mi-pagina', authFalsa(ANA));

  await screen.findByRole('img', { name: 'Tu logo' });
  expect(screen.getByLabelText('Subir portada')).toBeDefined();
  fireEvent.change(screen.getByLabelText('Dirección'), { target: { value: 'Calle 9' } });
  fireEvent.click(screen.getByRole('button', { name: 'Quitar logo' }));

  await screen.findByText('Logo quitado');
  expect(screen.getByText('Sin logo, tus clientes ven las iniciales.')).toBeDefined();
  expect((screen.getByLabelText('Dirección') as HTMLInputElement).value).toBe('Calle 9');
  expect(falsa.mock.calls.some(([, o]) => o?.method === 'DELETE')).toBe(true);
});

test('sube el logo ya recortado', async () => {
  vi.stubGlobal('createImageBitmap', async () => ({ width: 900, height: 600 }));
  vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(null);
  vi.spyOn(HTMLCanvasElement.prototype, 'toBlob').mockImplementation((listo) =>
    listo(new Blob(['x'], { type: 'image/jpeg' })),
  );
  const falsa = api({ [`PUT ${RUTA}/logo`]: [200, { ...PAGINA, logo: '/v1/fotos/l.jpg' }] });
  montar('/b/el-corte/mi-pagina', authFalsa(ANA));

  fireEvent.change(await screen.findByLabelText('Subir logo'), {
    target: { files: [new File(['x'], 'l.png', { type: 'image/png' })] },
  });
  fireEvent.click(await screen.findByRole('button', { name: 'Usar este logo' }));

  await screen.findByText('Logo guardado.');
  await screen.findByRole('img', { name: 'Tu logo' });
  const [url, opciones] = falsa.mock.calls.find(([, o]) => o?.method === 'PUT')!;
  expect(url).toBe(`${RUTA}/logo`);
  expect(opciones!.body).toBeInstanceOf(Blob);
});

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
