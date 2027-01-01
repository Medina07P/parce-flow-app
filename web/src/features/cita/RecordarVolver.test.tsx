import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, expect, test, vi } from 'vitest';
import * as avisos from '../../api/avisos';
import { RecordarVolver } from './RecordarVolver';

vi.mock('../../api/avisos', () => ({
  soporte: vi.fn(),
  verVolver: vi.fn(),
  guardarVolver: vi.fn(),
  volverEnEsteCelular: vi.fn(),
}));

const estado = (cambio: Partial<avisos.Volver> = {}) =>
  vi.mocked(avisos.verVolver).mockResolvedValue({
    ofrece: true,
    activo: false,
    semanas: null,
    ...cambio,
  });

beforeEach(() => {
  vi.mocked(avisos.soporte).mockReturnValue('si');
  vi.mocked(avisos.volverEnEsteCelular).mockReturnValue(false);
  vi.mocked(avisos.guardarVolver).mockReset().mockResolvedValue();
  estado();
});

const casilla = () => screen.findByRole('checkbox', { name: /Avísame cuando me toque volver/ });

test('si la barbería no lo ofrece no pinta nada', async () => {
  estado({ ofrece: false });
  const { container } = render(<RecordarVolver codigo="abc" />);
  await waitFor(() => expect(avisos.verVolver).toHaveBeenCalledWith('abc'));
  expect(container.textContent).toBe('');
});

test('apagado va sin marcar y al marcarlo pide la notificación', async () => {
  render(<RecordarVolver codigo="abc" />);
  const c = (await casilla()) as HTMLInputElement;
  expect(c.checked).toBe(false);
  expect(screen.queryByLabelText('Cada cuánto')).toBeNull();
  fireEvent.click(c);
  await screen.findByLabelText('Cada cuánto');
  expect(avisos.guardarVolver).toHaveBeenCalledWith('abc', true, null, true);
});

test('deja elegir cada cuánto, de 1 a 8 semanas', async () => {
  estado({ activo: true });
  render(<RecordarVolver codigo="abc" />);
  const lista = (await screen.findByLabelText('Cada cuánto')) as HTMLSelectElement;
  expect([...lista.options].map((o) => o.text)).toEqual([
    'Automático',
    'Cada 1 semana',
    ...[2, 3, 4, 5, 6, 7, 8].map((n) => `Cada ${n} semanas`),
  ]);
  fireEvent.change(lista, { target: { value: '3' } });
  await waitFor(() =>
    expect(avisos.guardarVolver).toHaveBeenCalledWith('abc', true, 3, false),
  );
});

test('encendido y sin notificación en este celular, la ofrece', async () => {
  estado({ activo: true, semanas: 2 });
  render(<RecordarVolver codigo="abc" />);
  fireEvent.click(await screen.findByRole('button', { name: 'Recibirlo como notificación' }));
  await waitFor(() => expect(avisos.guardarVolver).toHaveBeenCalledWith('abc', true, 2, true));
});

test('si falla lo dice y no cambia', async () => {
  vi.mocked(avisos.guardarVolver).mockRejectedValue(new Error('x'));
  render(<RecordarVolver codigo="abc" />);
  const c = (await casilla()) as HTMLInputElement;
  fireEvent.click(c);
  await screen.findByText('No se pudo guardar. Intenta de nuevo.');
  expect(c.checked).toBe(false);
});
