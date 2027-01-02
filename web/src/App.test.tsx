import { screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { authFalsa, montar } from './pruebas/montar';

test('el acceso lleva el logo de parce-flow y no la franja', () => {
  montar('/entrar', authFalsa(null));
  expect(screen.getByText('parce-flow')).toBeTruthy();
  expect(document.querySelector('[data-franja]')).toBeNull();
});

test('las páginas del cliente llevan el pie de parce-flow y no la franja', () => {
  montar('/privacidad', authFalsa(null));
  expect(screen.getByRole('contentinfo').textContent).toBe('Reservas con parce-flowAyuda');
  expect(document.querySelector('[data-franja]')).toBeNull();
});
