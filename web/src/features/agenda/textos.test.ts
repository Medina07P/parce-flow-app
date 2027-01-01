import { describe, expect, test } from 'vitest';
import type { CitaAgenda, DiaAgenda, EstadoCita } from '../../api/tipos';
import {
  acciones,
  celularLegible,
  huecos,
  otroDia,
  serviciosBreves,
  serviciosDe,
  tituloDia,
} from './textos';

const cita = (hora: string, duracion_min: number, estado: EstadoCita = 'confirmada') =>
  ({ hora, duracion_min, estado, fecha: '2026-12-26' }) as CitaAgenda;

const turnos = [
  { desde: '09:00', hasta: '12:00' },
  { desde: '14:00', hasta: '19:00' },
];
const tramos = (citas: CitaAgenda[]) => huecos(turnos, citas).map((h) => [h.desde, h.hasta]);

test('los huecos salen de cada turno sin las citas, desde 20 minutos', () => {
  // 9:00 a 9:15 es muy corto para mostrarlo.
  expect(tramos([cita('09:15', 30)])).toEqual([
    [585, 720],
    [840, 1140],
  ]);
});

test('una cancelada no ocupa y parte el hueco en su hora', () => {
  expect(tramos([cita('10:00', 30, 'cancelada')])).toEqual([
    [540, 600],
    [600, 720],
    [840, 1140],
  ]);
});

test('lo liberado al terminar antes se muestra desde 10 minutos', () => {
  const atendida = { ...cita('10:00', 30, 'completada'), ocupa_min: 15 };
  // De 10:15 a 10:30 hay un hueco corto, pero salió de terminar antes.
  expect(tramos([atendida, cita('10:30', 30)])).toEqual([
    [540, 600],
    [615, 630],
    [660, 720],
    [840, 1140],
  ]);
});

const dia = (cambios: Partial<DiaAgenda> = {}) =>
  ({
    fecha: '2026-12-26',
    hoy: '2026-12-26',
    ahora: '11:00',
    rol: 'dueno',
    permisos: { confirmar: false, ver_celular: false, agendar: false },
    ...cambios,
  }) as DiaAgenda;
const hacia = (c: CitaAgenda, d = dia()) => acciones(c, d).map((a) => a.hacia);

describe('acciones', () => {
  test('antes de la hora no se marca la asistencia', () => {
    expect(hacia(cita('11:30', 30, 'reservada'))).toEqual(['confirmada', 'cancelada']);
    expect(hacia(cita('11:30', 30))).toEqual(['cancelada']);
  });

  test('desde la hora de inicio sí', () => {
    expect(hacia(cita('11:00', 30))).toEqual(['completada', 'no_asistio', 'cancelada']);
  });

  test('deshacer solo el día de la cita y reactivar una cancelada', () => {
    expect(hacia(cita('09:00', 30, 'completada'))).toEqual(['confirmada']);
    expect(hacia(cita('09:00', 30, 'completada'), dia({ hoy: '2026-12-27' }))).toEqual([]);
    expect(acciones(cita('09:00', 30, 'cancelada'), dia())[0].texto).toBe('Reactivar');
  });

  test('el barbero sin permiso solo marca la asistencia', () => {
    const barbero = dia({ rol: 'barbero' });
    expect(hacia(cita('11:30', 30, 'reservada'), barbero)).toEqual([]);
    expect(hacia(cita('10:00', 30, 'reservada'), barbero)).toEqual(['completada', 'no_asistio']);
    expect(hacia(cita('09:00', 30, 'cancelada'), barbero)).toEqual([]);
  });
});

test('el día se nombra respecto a hoy', () => {
  expect(tituloDia('2026-12-26', '2026-12-26')).toBe('Hoy, 26 dic');
  expect(tituloDia('2026-12-25', '2026-12-26')).toBe('Ayer, 25 dic');
  expect(tituloDia('2026-12-27', '2026-12-26')).toBe('Mañana, 27 dic');
  expect(tituloDia(otroDia('2026-12-31', 1), '2026-12-26')).toBe('Vie, 1 ene');
});

test('el celular se lee igual llegue con o sin el signo', () => {
  expect(celularLegible('+573001234567')).toBe('300 123 4567');
  expect(celularLegible('573001234567')).toBe('300 123 4567');
  expect(celularLegible('+14155552671')).toBe('+14155552671');
});

test('los servicios de una cita, también de una guardada sin la lista', () => {
  const vieja = { servicio_id: 's1', servicio: 'Corte', duracion_min: 30, precio: 20000 };
  const uno = { id: 's1', nombre: 'Corte', duracion_min: 30, precio: 20000 };
  expect(serviciosDe(vieja as CitaAgenda)).toEqual([uno]);
  expect(serviciosBreves(vieja as CitaAgenda)).toBe('Corte');
  const tres = { ...vieja, servicio: 'Corte + Barba + Cejas', servicios: [uno, uno, uno] };
  expect(serviciosBreves(tres as CitaAgenda)).toBe('Corte + 2 más');
});
