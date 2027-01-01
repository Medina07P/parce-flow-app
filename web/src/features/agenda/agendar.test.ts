import { expect, test } from 'vitest';
import type { CitaAgenda, ColumnaAgenda } from '../../api/tipos';
import { horasSugeridas, problema } from './agendar';
import { minutos } from './textos';

/** De 9 a 19, con descanso de 1 a 2. */
const santiago: ColumnaAgenda = {
  id: 'b1',
  nombre: 'Santiago',
  color: 0,
  turnos: [
    { desde: '09:00', hasta: '13:00' },
    { desde: '14:00', hasta: '19:00' },
  ],
  descanso: { desde: '13:00', hasta: '14:00' },
  permisos: [],
};

const cita = (id: string, hora: string, duracion_min: number, estado = 'confirmada') =>
  ({ id, barbero_id: 'b1', hora, duracion_min, estado, nombre: 'Julián' }) as CitaAgenda;

const horas = (lista: number[]) => lista.map((m) => `${Math.floor(m / 60)}:${m % 60}`);

test('sugiere inicios libres donde cabe, separados media hora', () => {
  const citas = [cita('c1', '09:00', 30), cita('c2', '10:10', 30, 'cancelada')];
  const lista = horasSugeridas(santiago, citas, 50, minutos('09:00'));
  // La cancelada no ocupa; a las 12:30 ya no cabe antes del descanso.
  expect(horas(lista).slice(0, 7)).toEqual([
    '9:30',
    '10:0',
    '10:30',
    '11:0',
    '11:30',
    '12:0',
    '14:0',
  ]);
  expect(lista.at(-1)).toBeLessThanOrEqual(minutos('18:10'));
});

test('empieza desde la hora pedida, redondeada a 5 minutos', () => {
  expect(horasSugeridas(santiago, [], 30, minutos('10:02'))[0]).toBe(minutos('10:05'));
});

test('otra cita ocupa su hora, menos la que se está moviendo', () => {
  const citas = [cita('c1', '09:00', 60)];
  expect(horasSugeridas(santiago, citas, 30, minutos('09:00'))[0]).toBe(minutos('10:00'));
  expect(horasSugeridas(santiago, citas, 30, minutos('09:00'), 'c1')[0]).toBe(minutos('09:00'));
  expect(problema(santiago, citas, minutos('09:30'), 30, 'c1')).toBeNull();
});

test('una cita puede terminar justo donde empieza otra', () => {
  const citas = [cita('c1', '10:00', 30)];
  expect(problema(santiago, citas, minutos('09:30'), 30)).toBeNull();
  expect(problema(santiago, citas, minutos('10:30'), 30)).toBeNull();
});

test('la hora va de 5 en 5', () => {
  expect(problema(santiago, [], minutos('09:03'), 30)).toEqual({
    grave: 'La hora va de 5 en 5 minutos.',
  });
});

test('un cruce no deja guardar y dice con quién', () => {
  expect(problema(santiago, [cita('c1', '11:30', 30)], minutos('11:45'), 30)).toEqual({
    grave: 'Se cruza con Julián, 11:30 a. m. a 12:00 p. m.',
  });
});

test('avisa del permiso antes que del descanso o del horario', () => {
  const con = (desde: string, hasta: string) => ({ ...santiago, permisos: [{ desde, hasta }] });
  expect(problema(con('13:00', '15:00'), [], minutos('13:00'), 30)).toEqual({
    aviso: 'Santiago tiene permiso de 1:00 p. m. a 3:00 p. m.',
  });
  expect(problema(con('00:00', '24:00'), [], minutos('20:00'), 30)).toEqual({
    aviso: 'Santiago tiene permiso ese día.',
  });
});

test('avisa del descanso y de lo que queda fuera del horario', () => {
  expect(problema(santiago, [], minutos('12:45'), 30)).toEqual({
    aviso: 'Cae en el descanso de Santiago, 1:00 p. m. a 2:00 p. m.',
  });
  expect(problema(santiago, [], minutos('18:45'), 30)).toEqual({
    aviso: 'Queda fuera del horario de Santiago, 9:00 a. m. a 7:00 p. m.',
  });
  const libre = { ...santiago, turnos: [], descanso: undefined };
  expect(problema(libre, [], minutos('10:00'), 30)).toEqual({
    aviso: 'Santiago no trabaja este día.',
  });
});

test('el tiempo liberado admite otra cita', () => {
  const citas = [{ ...cita('c1', '10:00', 30, 'completada'), ocupa_min: 15 }];
  expect(problema(santiago, citas, minutos('10:15'), 15)).toBeNull();
  expect(problema(santiago, citas, minutos('10:10'), 15)).not.toBeNull();
});
