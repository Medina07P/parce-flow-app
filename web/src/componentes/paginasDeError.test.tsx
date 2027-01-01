import { fireEvent, render, screen } from '@testing-library/react';
import { MemoryRouter, useLocation } from 'react-router';
import { expect, test } from 'vitest';
import { Rutas } from '../App';
import { authFalsa } from '../pruebas/montar';
import { ProveedorSesion } from '../sesion/contexto';

function Direccion() {
  return <p data-testid="direccion">{useLocation().pathname}</p>;
}

function abrir(ruta: string) {
  render(
    <ProveedorSesion auth={authFalsa(null)}>
      <MemoryRouter initialEntries={[ruta]}>
        <Rutas />
        <Direccion />
      </MemoryRouter>
    </ProveedorSesion>,
  );
}

const robots = () => document.querySelector('meta[name="robots"]')?.getAttribute('content');

test('una dirección desconocida muestra su página, no cambia y pide no indexarse', () => {
  abrir('/no-existe');
  expect(screen.getByRole('heading', { name: 'No encontramos esta página' })).toBeTruthy();
  expect(screen.getByTestId('direccion').textContent).toBe('/no-existe');
  expect(robots()).toBe('noindex');

  fireEvent.click(screen.getByRole('link', { name: 'Ir al inicio' }));
  expect(screen.getByTestId('direccion').textContent).toBe('/');
  expect(robots()).toBeUndefined();
});
