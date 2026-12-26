import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import { authFalsa, montar } from '../../pruebas/montar';

function escribir(etiqueta: string, valor: string) {
  fireEvent.change(screen.getByLabelText(etiqueta), { target: { value: valor } });
}

test('entra con correo y explica una contraseña errada', async () => {
  const auth = authFalsa(null);
  auth.entrarConCorreo = vi.fn(async () => {
    throw { code: 'auth/invalid-credential' };
  });
  montar('/entrar', auth);

  escribir('Correo', 'ana@correo.com');
  escribir('Contraseña', 'secreta1');
  fireEvent.click(screen.getByRole('button', { name: 'Entrar' }));

  await screen.findByText('Correo o contraseña incorrectos.');
  expect(auth.entrarConCorreo).toHaveBeenCalledWith('ana@correo.com', 'secreta1');
});

test('crea la cuenta y recupera la contraseña', async () => {
  const auth = authFalsa(null);
  montar('/entrar', auth);

  fireEvent.click(screen.getByRole('button', { name: 'Crear cuenta' }));
  escribir('Correo', 'ana@correo.com');
  escribir('Contraseña', 'secreta1');
  fireEvent.click(screen.getByRole('button', { name: 'Crear cuenta' }));
  await waitFor(() => expect(auth.crearCuenta).toHaveBeenCalled());

  fireEvent.click(screen.getByRole('button', { name: 'Recuperar contraseña' }));
  fireEvent.click(screen.getByRole('button', { name: 'Enviar enlace' }));
  await screen.findByText('Si el correo tiene cuenta, te llegará un enlace.');
  expect(auth.recuperarClave).toHaveBeenCalledWith('ana@correo.com');
});

test('pide verificar el correo antes de seguir', () => {
  montar('/', authFalsa({ correo: 'ana@correo.com', verificado: false }));

  expect(screen.getByRole('heading', { name: 'Verifica tu correo' })).toBeTruthy();
});
