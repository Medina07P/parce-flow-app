import { fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, test, vi } from 'vitest';
import { PaginaDeReservas } from './PaginaDeReservas';

const ENLACE = `${window.location.origin}/b/el-corte`;

afterEach(() => vi.restoreAllMocks());

function portapapeles(writeText: () => Promise<void>) {
  vi.stubGlobal('navigator', { ...navigator, clipboard: { writeText } });
}

test('muestra el enlace, el QR y deja copiarlo', async () => {
  const writeText = vi.fn(async () => {});
  portapapeles(writeText);
  render(<PaginaDeReservas slug="el-corte" />);

  screen.getByText(ENLACE);
  screen.getByRole('img', { name: 'Código QR de la página de reservas' });
  screen.getByRole('button', { name: 'Descargar QR' });
  fireEvent.click(screen.getByRole('button', { name: 'Copiar enlace' }));

  await screen.findByText('Enlace copiado.');
  expect(writeText).toHaveBeenCalledWith(ENLACE);
});

test('si no puede copiar, pide hacerlo a mano', async () => {
  portapapeles(() => Promise.reject(new Error('sin permiso')));
  render(<PaginaDeReservas slug="el-corte" />);
  fireEvent.click(screen.getByRole('button', { name: 'Copiar enlace' }));

  await screen.findByText('Copia el enlace a mano.');
});
