import { expect, test } from 'vitest';
import type { Permiso } from '../../api/tipos';
import { agrupar, cuando } from './textos';

const permiso = (datos: Partial<Permiso>) =>
  ({ desde: '2027-01-08', hasta: '2027-01-08', estado: 'aprobado', ...datos }) as Permiso;

test('dice cuándo es un permiso', () => {
  expect(cuando(permiso({}))).toBe('Viernes 8 de enero');
  expect(cuando(permiso({ desde: '2027-01-18', hasta: '2027-01-22' }))).toBe(
    'Del 18 al 22 de enero',
  );
  expect(cuando(permiso({ desde: '2027-01-30', hasta: '2027-02-02' }))).toBe(
    'Del 30 de enero al 2 de febrero',
  );
  expect(cuando(permiso({ hora_desde: '14:00', hora_hasta: '16:00' }))).toBe(
    'Viernes 8 de enero, 2:00 p. m. a 4:00 p. m.',
  );
});

test('separa lo que espera respuesta, lo que viene y lo que ya pasó', () => {
  const pendiente = permiso({ id: 'p', estado: 'pendiente' });
  const terminaHoy = permiso({ id: 'h', desde: '2027-01-05', hasta: '2027-01-07' });
  const pasado = permiso({ id: 'v', desde: '2027-01-02', hasta: '2027-01-02' });
  const rechazado = permiso({ id: 'r', estado: 'rechazado' });

  const grupos = agrupar([pasado, terminaHoy, pendiente, rechazado], '2027-01-07');

  expect(grupos.porResponder).toEqual([pendiente]);
  expect(grupos.proximos).toEqual([terminaHoy]);
  expect(grupos.anteriores).toEqual([rechazado, pasado]);
});
