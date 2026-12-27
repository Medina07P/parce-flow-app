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

test('la que quedó dentro de un permiso lo dice junto a su estado', () => {
  const cita = {
    id: 'c1',
    hora: '10:00',
    duracion_min: 30,
    estado: 'confirmada',
    nombre: 'Laura',
    apellido: 'Díaz',
    servicio: 'Corte',
    en_permiso: true,
  } as CitaAgenda;
  const barbero = { id: 'b1', nombre: 'Santiago', color: 0, turnos: [], permisos: [] };

  render(<Columna barbero={barbero} citas={[cita]} abrir={() => {}} />);

  const boton = screen.getByRole('button', { name: /Laura Díaz/ });
  expect(boton.textContent).toContain('Confirmada');
  expect(boton.textContent).toContain('En permiso');
});

test('dice que el cliente confirmó o canceló desde su enlace', () => {
  const cita = (id: string, nombre: string, extra: Partial<CitaAgenda>) =>
    ({
      id,
      hora: '10:00',
      duracion_min: 30,
      estado: 'confirmada',
      nombre,
      apellido: 'Díaz',
      servicio: 'Corte',
      ...extra,
    }) as CitaAgenda;
  const citas = [
    cita('c1', 'Laura', { asiste: true }),
    cita('c2', 'Pedro', { asiste: true, estado: 'completada', hora: '11:00' }),
    cita('c3', 'Marta', { estado: 'cancelada', cancelada_por: 'cliente', hora: '12:00' }),
  ];
  const barbero = { id: 'b1', nombre: 'Santiago', color: 0, turnos: [], permisos: [] };

  render(<Columna barbero={barbero} citas={citas} abrir={() => {}} />);

  const texto = (nombre: RegExp) => screen.getByRole('button', { name: nombre }).textContent;
  expect(texto(/Laura/)).toContain('Confirmó que asiste');
  expect(texto(/Pedro/)).not.toContain('Confirmó que asiste');
  expect(texto(/Marta/)).toContain('Canceló el cliente');
});
