import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { patronDe } from '../App';
import { ErrorApi } from '../api/cliente';
import { anotarError, escucharErrores, reiniciar, tachar } from './registrar';

const fetchFalso = vi.fn<typeof fetch>(() => Promise.resolve(new Response(null, { status: 204 })));
const cuerpos = () => fetchFalso.mock.calls.map(([, o]) => JSON.parse(o!.body as string));

beforeEach(() => {
  reiniciar();
  fetchFalso.mockClear();
  vi.stubGlobal('fetch', fetchFalso);
});
afterEach(() => {
  vi.unstubAllGlobals();
  window.history.replaceState(null, '', '/');
});

test('tacha correos, números largos y códigos', () => {
  expect(tachar('falló ana.p+x@correo.com.co hoy')).toBe('falló [correo] hoy');
  expect(tachar('cel +57 300 123 4567.')).toBe('cel [número].');
  expect(tachar('en https://x.co/c#AbC123 al abrir')).toBe('en https://x.co/c al abrir');
  const traza = 'at f (https://x.co/assets/index-Cby84FVb.js:12:34567)';
  expect(tachar(traza)).toBe(traza);
});

test('manda el patrón de la ruta y nunca la dirección', () => {
  escucharErrores(patronDe);
  window.history.replaceState(null, '', '/b/el-corte/clientes/abc-123?x=1');
  anotarError(new TypeError('no hay nombre de ana@b.co'));

  expect(cuerpos()).toHaveLength(1);
  expect(cuerpos()[0]).toMatchObject({
    mensaje: 'TypeError: no hay nombre de [correo]',
    pantalla: '/b/:slug/clientes/:clid',
    version: 'local',
  });
  expect(fetchFalso.mock.calls[0][0]).toBe('/v1/publico/errores');
});

test('el mismo error va una vez, y diez como máximo', () => {
  anotarError(new Error('uno'));
  anotarError(new Error('uno'));
  expect(cuerpos()).toHaveLength(1);
  for (let i = 0; i < 20; i += 1) anotarError(new Error(`otro ${'x'.repeat(i)}`));
  expect(cuerpos()).toHaveLength(10);
});

test('no manda respuestas de la API, cortes de internet ni fallos ajenos', () => {
  anotarError(new ErrorApi('celular_repetido'));
  anotarError(new TypeError('Failed to fetch'));
  anotarError(new DOMException('cancelado', 'AbortError'));
  anotarError(new Error('Script error.'));
  const ajeno = new Error('boom');
  ajeno.stack = 'at x (chrome-extension://abc/y.js:1:1)';
  anotarError(ajeno);
  expect(fetchFalso).not.toHaveBeenCalled();
});

test('si el envío falla, o no hay error que leer, no lanza nada', () => {
  vi.stubGlobal('fetch', () => {
    throw new Error('sin red');
  });
  expect(() => anotarError(new Error('dos'))).not.toThrow();
  expect(() => anotarError(undefined)).not.toThrow();
});

test('el patrón de lo que no existe es «*»', () => {
  expect(patronDe('/b/el-corte/panel')).toBe('/b/:slug/panel');
  expect(patronDe('/no/existe')).toBe('*');
});
