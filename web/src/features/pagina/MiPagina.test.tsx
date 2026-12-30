import { fireEvent, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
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
