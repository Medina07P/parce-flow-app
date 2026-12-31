import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import { ANA, apiFalsa, authFalsa } from '../../pruebas/montar';
import { ProveedorSesion } from '../../sesion/contexto';
import { PremioDeCita } from './PremioDeCita';

const CON_PREMIO = {
  activo: true,
  sellos: 0,
  cortes: 6,
  premio: 100,
  aplicado: null,
  participa: true,
};

test('avisa que tiene premio y lo aplica', async () => {
  const fetchFalso = apiFalsa({
    '/v1/barberias/1/citas/c1/fidelidad': [200, CON_PREMIO],
    'POST /v1/barberias/1/citas/c1/premio': [200, CON_PREMIO],
  });
  const cambiada = vi.fn();
  render(
    <ProveedorSesion auth={authFalsa(ANA)}>
      <PremioDeCita barberia="1" cita="c1" moneda="COP" cambiada={cambiada} />
    </ProveedorSesion>,
  );

  await screen.findByText('Tiene premio: gratis');
  fireEvent.click(screen.getByRole('button', { name: 'Aplicar premio' }));
  await waitFor(() => expect(cambiada).toHaveBeenCalled());
  expect(fetchFalso.mock.calls.some(([, o]) => o?.method === 'POST')).toBe(true);
});
