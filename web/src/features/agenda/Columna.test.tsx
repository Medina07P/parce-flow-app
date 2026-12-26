import { render, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import type { CitaAgenda } from '../../api/tipos';
import { Columna } from './Columna';

test('una cancelada queda en su hora, antes del hueco que empieza ahí', () => {
  const cancelada = {
    id: 'c1',
    hora: '10:00',
    duracion_min: 30,
    estado: 'cancelada',
    nombre: 'Laura',
    apellido: 'Díaz',
    servicio: 'Corte',
  } as CitaAgenda;
  const barbero = { id: 'b1', nombre: 'Santiago', color: 0, permisos: [] };

  render(
    <Columna
      barbero={{ ...barbero, turnos: [{ desde: '09:00', hasta: '12:00' }] }}
      citas={[cancelada]}
      abrir={() => {}}
    />,
  );

  const filas = screen.getAllByRole('listitem').map((f) => f.textContent);
  expect(filas[0]).toContain('9:00 a. m. a 10:00 a. m.');
  expect(filas[1]).toContain('Laura Díaz');
  expect(filas[2]).toContain('10:00 a. m. a 12:00 p. m.');
});
