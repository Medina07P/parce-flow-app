import { render, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { MiTarjeta } from './MiTarjeta';

const BASE = { activo: true, sellos: 2, cortes: 6, premio: null };

test('muestra cuánto lleva', () => {
  render(<MiTarjeta avance={BASE} />);
  screen.getByText('Llevas 2 de 6 visitas');
});

test('el premio manda sobre el avance', () => {
  render(<MiTarjeta avance={{ ...BASE, premio: 50 }} />);
  screen.getByText('Tienes un premio: 50 % de descuento');
});

test('sin programa ni premio no muestra nada', () => {
  const { container } = render(<MiTarjeta avance={{ ...BASE, activo: false }} />);
  expect(container.textContent).toBe('');
});
