import { fireEvent, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const yo = (rol?: 'dueno' | 'barbero') =>
  apiFalsa({
    '/v1/yo': [
      200,
      {
        correo: ANA.correo,
        es_superadmin: false,
        barberias: rol ? [{ id: '1', slug: 'el-corte', nombre: 'El Corte', rol }] : [],
      },
    ],
  });

test('sin sesión salen los temas del cliente y no el soporte', async () => {
  montar('/ayuda', authFalsa(null));
  await screen.findByRole('heading', { name: 'Reservar' });
  expect(screen.queryByRole('heading', { name: 'Caja' })).toBeNull();
  expect(screen.getByText(/son con la barbería/)).toBeTruthy();
  expect(screen.queryByRole('link', { name: /soporte@parceflow\.com/ })).toBeNull();
});

test('el dueño ve sus temas y cómo escribir a soporte', async () => {
  yo('dueno');
  montar('/ayuda', authFalsa(ANA));
  await screen.findByRole('heading', { name: 'Caja' });
  expect(
    screen.getByRole('link', { name: 'Escríbenos por WhatsApp' }).getAttribute('href'),
  ).toContain('wa.me/573014518350');
  expect(screen.getByRole('link', { name: 'soporte@parceflow.com' }).getAttribute('href')).toBe(
    'mailto:soporte@parceflow.com',
  );
});

test('el barbero ve los suyos', async () => {
  yo('barbero');
  montar('/ayuda', authFalsa(ANA));
  await screen.findByRole('heading', { name: 'Mi caja' });
  expect(screen.queryByRole('heading', { name: 'Caja' })).toBeNull();
});

test('el buscador filtra sin tildes', async () => {
  montar('/ayuda', authFalsa(null));
  fireEvent.change(await screen.findByLabelText('Buscar en la ayuda'), {
    target: { value: 'avisenme' },
  });
  expect(screen.getByText('El día está lleno, ¿qué hago?')).toBeTruthy();
  expect(screen.queryByText('¿Cómo reservo?')).toBeNull();
});

test('la dirección de una respuesta la abre, aunque sea de otro público', async () => {
  montar('/ayuda/encender-caja', authFalsa(null));
  const pregunta = await screen.findByText('¿Cómo uso la caja y las comisiones?');
  expect(pregunta.closest('details')!.open).toBe(true);
  expect(screen.getByRole('link', { name: 'Ver toda la ayuda' })).toBeTruthy();
});
