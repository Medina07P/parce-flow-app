import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import { ANA, apiFalsa, authFalsa } from '../../pruebas/montar';
import { ProveedorSesion } from '../../sesion/contexto';
import { Sugeridos } from './Sugeridos';

test('crea los que quedan con sus precios', async () => {
  const api = apiFalsa({ 'POST /v1/barberias/1/servicios': [201, { id: 's' }] });
  const creados = vi.fn();
  render(
    <ProveedorSesion auth={authFalsa(ANA)}>
      <Sugeridos barberia="1" creados={creados} />
    </ProveedorSesion>,
  );
  fireEvent.click(screen.getByRole('button', { name: 'Quitar Barba' }));
  fireEvent.change(screen.getByLabelText('Precio de Corte'), { target: { value: '20000' } });
  fireEvent.change(screen.getByLabelText('Precio de Corte y barba'), {
    target: { value: '30.000' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Crear estos servicios' }));
  await waitFor(() => expect(creados).toHaveBeenCalledWith('Servicios creados.'));
  expect(api.mock.calls.map(([, o]) => JSON.parse(o!.body as string) as unknown)).toEqual([
    { nombre: 'Corte', duracion_min: 30, precio: 20000, visible: true, activo: true },
    { nombre: 'Corte y barba', duracion_min: 45, precio: 30000, visible: true, activo: true },
  ]);
});
