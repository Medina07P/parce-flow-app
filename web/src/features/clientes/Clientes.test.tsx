import { fireEvent, screen } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

// El año se fija para que las fechas no dependan de cuándo corran las pruebas.
beforeEach(() => {
  vi.useFakeTimers({ toFake: ['Date'] });
  vi.setSystemTime(new Date('2026-12-26T12:00:00'));
});
afterEach(() => {
  vi.useRealTimers();
});

const CORTE = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const CAMILA = {
  id: 'k1',
  nombre: 'Camila',
  apellido: 'Rojas',
  celular: '+573001234567',
  ultima_visita: '2026-12-12',
};
const LAURA = { ...CAMILA, id: 'k2', nombre: 'Laura', apellido: 'Díaz', ultima_visita: null };

function api(lista: unknown, extra: Record<string, [number, unknown]> = {}) {
  return apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [CORTE] }],
    '/v1/barberias/1': [200, { ...CORTE, estado: 'al_dia', moneda: 'COP' }],
    '/v1/barberias/1/clientes?buscar=&pagina=1': [200, lista],
    ...extra,
  });
}
const abrir = () => montar('/b/el-corte/clientes', authFalsa(ANA));

test('lista los clientes con su última visita', async () => {
  api({ clientes: [CAMILA, LAURA], hay_mas: false });
  abrir();

  await screen.findByText('Camila Rojas');
  expect(screen.getByText('300 123 4567 · vino el 12 de diciembre')).toBeTruthy();
  expect(screen.getByText('300 123 4567 · todavía sin visitas')).toBeTruthy();
  expect(screen.queryByRole('button', { name: 'Ver más clientes' })).toBeNull();
});

test('«Ver más» agrega la página siguiente sin quitar la primera', async () => {
  api(
    { clientes: [CAMILA], hay_mas: true },
    { '/v1/barberias/1/clientes?buscar=&pagina=2': [200, { clientes: [LAURA], hay_mas: false }] },
  );
  abrir();

  fireEvent.click(await screen.findByRole('button', { name: 'Ver más clientes' }));

  await screen.findByText('Laura Díaz');
  expect(screen.getByText('Camila Rojas')).toBeTruthy();
  expect(screen.queryByRole('button', { name: 'Ver más clientes' })).toBeNull();
});

test('sin clientes explica cómo se crean', async () => {
  api({ clientes: [], hay_mas: false });
  abrir();

  await screen.findByText('Todavía no hay clientes.');
});

test('buscar sin resultados lo dice y no pide por cada letra', async () => {
  const fetchFalso = api(
    { clientes: [CAMILA], hay_mas: false },
    { '/v1/barberias/1/clientes?buscar=Ramiro&pagina=1': [200, { clientes: [], hay_mas: false }] },
  );
  abrir();

  const buscador = await screen.findByLabelText('Buscar por nombre o celular');
  for (const value of ['R', 'Ra', 'Ramiro']) {
    fireEvent.change(buscador, { target: { value } });
  }

  await screen.findByText('Ningún cliente coincide con «Ramiro». Prueba con el celular.');
  const pedidas = fetchFalso.mock.calls.map(([url]) => url).filter((u) => u.includes('buscar=R'));
  expect(pedidas).toEqual(['/v1/barberias/1/clientes?buscar=Ramiro&pagina=1']);
});

test('«Más» lleva a los clientes', async () => {
  api(
    { clientes: [], hay_mas: false },
    { '/v1/barberias/1/servicios': [200, []], '/v1/barberias/1/barberos': [200, []] },
  );
  montar('/b/el-corte/mas', authFalsa(ANA));

  const enlace = await screen.findByRole('link', { name: /Clientes/ });
  expect(enlace.getAttribute('href')).toBe('/b/el-corte/clientes');
});

const ARCHIVO = '/v1/barberias/1/clientes/exportar';

test('descargar avisa de los datos personales antes de pedir el archivo', async () => {
  const fetchFalso = api({ clientes: [CAMILA], hay_mas: false }, { [ARCHIVO]: [200, 'csv'] });
  const guardar = vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(() => {});
  URL.createObjectURL = vi.fn(() => 'blob:lista');
  URL.revokeObjectURL = vi.fn();
  abrir();

  fireEvent.click(await screen.findByRole('button', { name: 'Descargar lista' }));
  expect(screen.getByText(/tiene datos personales de tus clientes/)).toBeTruthy();
  expect(fetchFalso.mock.calls.some(([url]) => url === ARCHIVO)).toBe(false);
  fireEvent.click(screen.getByRole('button', { name: 'Descargar' }));

  await vi.waitFor(() => expect(guardar).toHaveBeenCalled());
  expect((guardar.mock.contexts[0] as HTMLAnchorElement).download).toBe('clientes-el-corte.csv');
  expect(screen.queryByRole('dialog')).toBeNull();
  guardar.mockRestore();
});

test('si la descarga falla lo dice y deja la hoja abierta', async () => {
  api({ clientes: [CAMILA], hay_mas: false }, { [ARCHIVO]: [503, { codigo: 'no_disponible' }] });
  abrir();

  fireEvent.click(await screen.findByRole('button', { name: 'Descargar lista' }));
  fireEvent.click(screen.getByRole('button', { name: 'Descargar' }));

  await screen.findByRole('alert');
  expect(screen.getByRole('dialog')).toBeTruthy();
});
