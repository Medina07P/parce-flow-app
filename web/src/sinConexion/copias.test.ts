import { renderHook, waitFor } from '@testing-library/react';
import { createElement, type ReactNode } from 'react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import type { CitaAgenda, DiaAgenda } from '../api/tipos';
import { useRecurso } from '../api/useRecurso';
import { ANA, authFalsa } from '../pruebas/montar';
import { ProveedorSesion } from '../sesion/contexto';
import { asegurarDueno, borrarDatos } from './almacen';
import { guardarCopia, leerCopia, ponerEnCopia } from './copias';

const RUTA = '/barberias/1/agenda';
const dia = (fecha: string) =>
  ({ fecha, hoy: '2026-12-30', ahora: '08:00', citas: [] }) as unknown as DiaAgenda;

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['Date'] });
  vi.setSystemTime(new Date(2026, 11, 31, 14, 7));
});
afterEach(() => vi.useRealTimers());

test('el día guardado se lee con la fecha y la hora del celular', () => {
  guardarCopia(RUTA, dia('2026-12-31'));
  for (const ruta of [RUTA, `${RUTA}?fecha=2026-12-31`]) {
    expect(leerCopia<DiaAgenda>(ruta)).toMatchObject({
      fecha: '2026-12-31',
      hoy: '2026-12-31',
      ahora: '14:07',
    });
  }
  expect(leerCopia(`${RUTA}?fecha=2027-01-05`)).toBeUndefined();
});

test('solo se guarda lo que la agenda necesita', () => {
  for (const ruta of ['/yo', '/barberias/1', '/barberias/1/servicios', '/barberias/1/barberos']) {
    guardarCopia(ruta, { ruta });
    expect(leerCopia(ruta)).toEqual({ ruta });
  }
  guardarCopia('/barberias/1/clientes', []);
  expect(leerCopia('/barberias/1/clientes')).toBeUndefined();
});

test('los días viejos se van', () => {
  guardarCopia(RUTA, dia('2026-12-29'));
  guardarCopia(RUTA, dia('2026-12-31'));
  expect(leerCopia(`${RUTA}?fecha=2026-12-29`)).toBeUndefined();
});

test('una cita que ya subió queda en el día guardado', () => {
  guardarCopia(RUTA, dia('2026-12-31'));
  const cita = { id: 'c1', fecha: '2026-12-31', hora: '10:00' } as CitaAgenda;
  ponerEnCopia('1', cita);
  ponerEnCopia('1', { ...cita, hora: '11:00' });
  expect(leerCopia<DiaAgenda>(RUTA)?.citas).toEqual([{ ...cita, hora: '11:00' }]);
});

test('otra cuenta no ve lo guardado, y salir lo borra', () => {
  asegurarDueno('ana@b.co');
  guardarCopia('/yo', { a: 1 });
  asegurarDueno('ana@b.co');
  expect(leerCopia('/yo')).toEqual({ a: 1 });
  asegurarDueno('luis@b.co');
  expect(leerCopia('/yo')).toBeUndefined();
  localStorage.setItem('parce:tema', 'oscuro');
  guardarCopia('/yo', { a: 2 });
  borrarDatos();
  expect(leerCopia('/yo')).toBeUndefined();
  expect(localStorage.getItem('parce:tema')).toBe('oscuro');
});

test('la copia llega a la pantalla cuando no hay red', async () => {
  guardarCopia('/barberias/1/barberos', [{ id: 'b1' }]);
  vi.stubGlobal(
    'fetch',
    vi.fn(async () => Promise.reject(new TypeError('sin red'))),
  );
  const auth = authFalsa(ANA);
  const { result } = renderHook(() => useRecurso('/barberias/1/barberos'), {
    wrapper: ({ children }: { children: ReactNode }) =>
      createElement(ProveedorSesion, { auth, children }),
  });
  await waitFor(() =>
    expect(result.current[0]).toEqual({ estado: 'listo', datos: [{ id: 'b1' }] }),
  );
});
