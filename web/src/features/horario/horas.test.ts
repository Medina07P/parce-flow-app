import { expect, test } from 'vitest';
import { hora12, resumenSemana } from './horas';

const dia = (n: number) => ({ dia: n, entrada: '09:00', salida: '19:00' });

test('escribe la hora en formato de 12 horas', () => {
  expect(hora12('00:00')).toBe('12:00 a. m.');
  expect(hora12('09:30')).toBe('9:30 a. m.');
  expect(hora12('12:00')).toBe('12:00 p. m.');
  expect(hora12('19:05')).toBe('7:05 p. m.');
});

test('resume los días que trabaja', () => {
  expect(resumenSemana([0, 1, 2, 3, 4, 5].map(dia))).toBe('Lunes a sábado');
  expect(resumenSemana([dia(0), dia(2), dia(4)])).toBe('Lunes, miércoles y viernes');
  expect(resumenSemana([dia(6)])).toBe('Domingo');
  expect(resumenSemana([])).toBe('');
});
