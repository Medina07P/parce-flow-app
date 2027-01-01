import { fireEvent, render, screen } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import { MemoryRouter } from 'react-router';
import { Terminos } from './Terminos';

test('los términos dicen precio, derechos, contrato de datos y cómo contactar', () => {
  render(<Terminos />, { wrapper: MemoryRouter });
  const texto = screen.getByRole('main').textContent!;
  expect(texto).toContain('Versión 2026-12-31.3');
  for (const dato of ['Jarol Herney Medina Perafan', '1002805933', 'Cra 52B #3D-06, Popayán'])
    expect(texto).toContain(dato);
  expect(texto).toContain('$ 40.000');
  expect(texto).toContain('derecho de retracto');
  expect(texto).toContain('Contrato de transmisión de datos personales');
  expect(texto).toContain('Guardar confidencialidad');
  expect(screen.getByRole('link', { name: 'privacidad@parceflow.com' })).toBeTruthy();
  expect(screen.getByRole('link', { name: /Industria y Comercio/ }).getAttribute('href')).toBe(
    'https://www.sic.gov.co',
  );
});

test('se pueden imprimir o guardar', () => {
  const imprimir = vi.spyOn(window, 'print').mockImplementation(() => {});
  render(<Terminos />, { wrapper: MemoryRouter });
  fireEvent.click(screen.getByRole('button', { name: 'Imprimir o guardar' }));
  expect(imprimir).toHaveBeenCalled();
});
