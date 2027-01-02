import { render, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { Privacidad } from './Privacidad';

test('la política dice cómo contactar, qué derechos hay y desde cuándo rige', () => {
  render(<Privacidad />);
  const texto = screen.getByRole('main').textContent!;
  expect(
    screen.getByRole('link', { name: 'privacidad@parceflow.com' }).getAttribute('href'),
  ).toBe('mailto:privacidad@parceflow.com');
  expect(screen.getByRole('link', { name: '301 451 8350' }).getAttribute('href')).toBe(
    'tel:+573014518350',
  );
  expect(texto).toContain('Versión 2027-01-02');
  expect(texto).toContain('cumpleaños en tu cuenta');
  expect(texto).toContain('lista de espera');
  expect(texto).toContain('puede guardar cookies');
  for (const dato of ['Jarol Herney Medina Perafan', '1002805933', 'Cra 52B #3D-06, Popayán'])
    expect(texto).toContain(dato);
  expect(texto).toContain('10 días hábiles');
  expect(texto).toContain('15 días hábiles');
  expect(texto).toContain('Superintendencia de Industria y Comercio');
  expect(texto).not.toMatch(/todavía no está publicada/);
});
