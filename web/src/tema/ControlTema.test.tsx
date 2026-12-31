import { fireEvent, render, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ControlTema } from './ControlTema';

test('sigue al sistema por defecto y recuerda la elección', () => {
  render(<ControlTema />);
  expect(screen.getByRole('button', { name: 'Sistema' }).getAttribute('aria-pressed')).toBe('true');

  fireEvent.click(screen.getByRole('button', { name: 'Oscuro' }));

  expect(document.documentElement.dataset.tema).toBe('oscuro');
  expect(localStorage.getItem('tema')).toBe('oscuro');
});
