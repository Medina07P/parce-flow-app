import { fireEvent, render, screen } from '@testing-library/react';
import { MemoryRouter, useLocation } from 'react-router';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { Rutas } from '../App';
import { authFalsa } from '../pruebas/montar';
import { ProveedorSesion } from '../sesion/contexto';

const roto = vi.hoisted(() => ({ privacidad: true, inicio: false }));

vi.mock('../features/reserva/Privacidad', () => ({
  Privacidad: () => {
    if (roto.privacidad) throw new Error('detalle interno');
    return <h1>Privacidad</h1>;
  },
}));
vi.mock('../features/presentacion/Presentacion', () => ({
  Presentacion: () => {
    if (roto.inicio) throw new Error('detalle interno');
    return <h1>Presentación</h1>;
  },
}));

// React escribe en la consola los errores que el límite atrapa.
beforeEach(() => {
  vi.spyOn(console, 'error').mockImplementation(() => {});
});
afterEach(() => {
  vi.restoreAllMocks();
  roto.inicio = false;
});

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

test('un fallo al pintar muestra «Algo falló» y al navegar se ve normal', async () => {
  abrir('/privacidad');
  expect(screen.getByRole('heading', { name: 'Algo falló' })).toBeTruthy();
  expect(screen.getByRole('button', { name: 'Recargar' })).toBeTruthy();
  expect(screen.getByText('parce-flow')).toBeTruthy();
  expect(screen.queryByText(/detalle interno/)).toBeNull();

  fireEvent.click(screen.getByRole('link', { name: 'Ir al inicio' }));
  expect(await screen.findByRole('heading', { name: 'Presentación' })).toBeTruthy();
});

test('«Ir al inicio» también sirve cuando lo que falló fue el inicio', async () => {
  roto.inicio = true;
  abrir('/');
  expect(await screen.findByRole('heading', { name: 'Algo falló' })).toBeTruthy();

  roto.inicio = false;
  fireEvent.click(screen.getByRole('link', { name: 'Ir al inicio' }));
  expect(await screen.findByRole('heading', { name: 'Presentación' })).toBeTruthy();
});
