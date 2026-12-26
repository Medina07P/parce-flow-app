import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa } from '../../pruebas/montar';
import { ProveedorSesion } from '../../sesion/contexto';
import { PermisosBarbero } from './PermisosBarbero';

test('cada interruptor guarda al tocarlo y avisa', async () => {
  const fetchFalso = apiFalsa({
    '/v1/barberos/b1/permisos': [200, { confirmar: false, ver_celular: false }],
    'PUT /v1/barberos/b1/permisos': [200, { confirmar: true, ver_celular: false }],
  });
  render(
    <ProveedorSesion auth={authFalsa(ANA)}>
      <PermisosBarbero ruta="/barberos/b1" />
    </ProveedorSesion>,
  );

  const confirmar = await screen.findByRole('switch', { name: /Confirmar y cancelar sus citas/ });
  fireEvent.click(confirmar);

  await screen.findByText('Permiso guardado');
  await waitFor(() => expect((confirmar as HTMLInputElement).checked).toBe(true));
  const [, opciones] = fetchFalso.mock.calls.find(([, o]) => o?.method === 'PUT')!;
  expect(JSON.parse(opciones!.body as string)).toEqual({ confirmar: true, ver_celular: false });
});
