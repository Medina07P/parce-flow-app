import { expect, test } from 'vitest';
import type { DiaAgenda, Permiso } from '../../api/tipos';
import { disponibles, estadoDelDia, proximaAusencia, proximaCita } from './resumen';

const columna = (id: string, turnos: [string, string][], permisos: [string, string][] = []) => ({
  id,
  nombre: id,
  color: 0,
  turnos: turnos.map(([desde, hasta]) => ({ desde, hasta })),
  permisos: permisos.map(([desde, hasta]) => ({ desde, hasta })),
});
const cita = (id: string, hora: string, estado: string, barbero_id = 'a') => ({
  id,
  hora,
  estado,
  barbero_id,
});
const dia = (ahora: string, barberos: unknown[], citas: unknown[] = []) =>
  ({ ahora, barberos, citas }) as unknown as DiaAgenda;

const A = columna('a', [['09:00', '12:00'], ['14:00', '19:00']]);

test('dice si la barbería está abierta a esta hora', () => {
  expect(estadoDelDia(dia('10:00', [A]))).toBe('Abierto · cierra 7:00 p. m.');
  expect(estadoDelDia(dia('08:00', [A]))).toBe('Abre a las 9:00 a. m.');
  expect(estadoDelDia(dia('13:00', [A]))).toBe('Abre a las 2:00 p. m.');
  expect(estadoDelDia(dia('20:00', [A]))).toBe('Cerrado por hoy');
  expect(estadoDelDia(dia('10:00', [columna('a', [])]))).toBe('Cerrado hoy');
});

test('quien está de permiso todo el turno no cuenta como disponible', () => {
  const ausente = columna('b', [['09:00', '12:00']], [['00:00', '23:59']]);
  const salida = columna('c', [['09:00', '12:00']], [['09:00', '10:00']]);
  expect(disponibles(dia('10:00', [A, ausente, salida]))).toEqual({ hoy: 2, total: 3 });
});

test('la próxima cita es la primera que sigue en pie desde ahora', () => {
  const citas = [
    cita('1', '09:00', 'completada'),
    cita('2', '16:00', 'confirmada'),
    cita('3', '15:00', 'cancelada'),
    cita('4', '15:30', 'reservada'),
  ];
  expect(proximaCita(dia('10:00', [A], citas))?.cita.id).toBe('4');
  expect(proximaCita(dia('17:00', [A], citas))).toBeUndefined();
});

test('la próxima ausencia es la aprobada más cercana que no ha terminado', () => {
  const p = (id: string, desde: string, hasta: string, estado = 'aprobado') =>
    ({ id, desde, hasta, estado, anulado_en: null }) as unknown as Permiso;
  const lista = [
    p('pasada', '2026-01-01', '2026-01-02'),
    p('lejos', '2027-03-01', '2027-03-02'),
    p('pendiente', '2027-01-01', '2027-01-02', 'pendiente'),
    p('cerca', '2027-01-04', '2027-01-05'),
  ];
  expect(proximaAusencia(lista, '2026-12-30')?.id).toBe('cerca');
});
