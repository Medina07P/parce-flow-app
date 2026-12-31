import { fireEvent, render, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import type { PanelBarberia } from '../../api/tipos';
import { apiFalsa, authFalsa, ANA } from '../../pruebas/montar';
import { ProveedorSesion } from '../../sesion/contexto';
import { Prueba } from './Prueba';

const BASE: PanelBarberia = {
  id: '1',
  slug: 'el-corte',
  nombre: 'El Corte',
  rol: 'dueno',
  estado: 'al_dia',
  moneda: 'COP',
  en_prueba: true,
  dias_prueba: 3,
  pidio_premium: false,
};
const pintar = (cambios: Partial<PanelBarberia> = {}) =>
  render(
    <ProveedorSesion auth={authFalsa(ANA)}>
      <Prueba barberia={{ ...BASE, ...cambios }} />
    </ProveedorSesion>,
  );

test('dice cuántos días quedan y pide premium por WhatsApp', async () => {
  const api = apiFalsa({ 'POST /v1/barberias/1/premium': [204, null] });
  pintar();
  screen.getByText('Te quedan 3 días de prueba');
  const enlace = screen.getByRole('link', { name: 'Pedir premium' });
  expect(enlace.getAttribute('href')).toContain('wa.me/573014518350');
  fireEvent.click(enlace);
  await screen.findByText(/Recibimos tu solicitud/);
  expect(api).toHaveBeenCalled();
});

test('el último día y al terminar lo dice', () => {
  const { unmount } = pintar({ dias_prueba: 1 });
  screen.getByText('Hoy es tu último día de prueba');
  unmount();
  pintar({ estado: 'vencida', dias_prueba: null });
  screen.getByText('Tu prueba terminó: tus clientes no pueden reservar');
});

test('pagada y al día no muestra nada', () => {
  const { container } = pintar({ en_prueba: false, dias_prueba: null });
  expect(container.textContent).toBe('');
});

test('el penúltimo día lo destaca', () => {
  pintar({ dias_prueba: 2 });
  screen.getByText('Mañana termina tu prueba');
});
