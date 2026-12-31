import { screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

test('sin sesión, la raíz presenta parce-flow con precio, contacto y textos legales', () => {
  montar('/', authFalsa(null));
  expect(screen.getByRole('heading', { level: 1 }).textContent).toContain('reserven solos');
  const texto = screen.getByRole('main').textContent!;
  expect(texto).toContain('$ 40.000');
  expect(texto).toContain('7 días');
  const enlace = (nombre: string | RegExp) =>
    screen.getByRole('link', { name: nombre }).getAttribute('href');
  expect(enlace('Pide tu prueba')).toContain('mailto:privacidad@parceflow.com');
  expect(enlace('Entrar')).toBe('/entrar');
  expect(enlace('Términos del servicio')).toBe('/terminos');
  expect(enlace('Política de datos')).toBe('/privacidad');
  expect(enlace(/Industria y Comercio/)).toBe('https://www.sic.gov.co');
});

test('con sesión, la raíz sigue siendo el panel', () => {
  apiFalsa({});
  montar('/', authFalsa(ANA));
  expect(screen.queryByText(/reserven solos/)).toBeNull();
});
