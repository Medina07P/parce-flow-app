import { expect, test } from 'vitest';
import type { Barbero, CitaAgenda, ColumnaAgenda, DiaAgenda } from '../../api/tipos';
import { libres } from './libres';

const CITA = {
  id: 'c1',
  barbero_id: 'b1',
  servicio_id: 's1',
  hora: '10:00',
  duracion_min: 30,
} as CitaAgenda;

const barbero = (id: string, extra: Partial<Barbero> = {}) =>
  ({ id, activo: true, servicios: ['s1'], ...extra }) as Barbero;

const columna = (id: string, extra: Partial<ColumnaAgenda> = {}): ColumnaAgenda => ({
  id,
  nombre: id,
  color: 0,
  turnos: [{ desde: '09:00', hasta: '18:00' }],
  permisos: [],
  ...extra,
});

const quienes = (
  barberos: Barbero[],
  columnas = barberos.map((b) => columna(b.id)),
  citas: Partial<CitaAgenda>[] = [],
) =>
  libres(CITA, barberos, { barberos: columnas, citas: [CITA, ...citas] } as DiaAgenda).map(
    (b) => b.id,
  );

test('los otros que hacen el servicio y están libres en su horario', () => {
  expect(quienes([barbero('b1'), barbero('b2'), barbero('b3')])).toEqual(['b2', 'b3']);
});

test('no salen quien no hace el servicio ni quien ya no atiende', () => {
  expect(quienes([barbero('b2', { servicios: ['s2'] }), barbero('b3', { activo: false })])).toEqual(
    [],
  );
});

test('no sale quien tiene otra cita que se pisa', () => {
  const otra = { id: 'c2', barbero_id: 'b2', hora: '09:45', duracion_min: 30 };
  expect(quienes([barbero('b2')], undefined, [{ ...otra, estado: 'confirmada' }])).toEqual([]);
  expect(quienes([barbero('b2')], undefined, [{ ...otra, estado: 'cancelada' }])).toEqual(['b2']);
});

test.each([
  ['fuera de horario', { turnos: [{ desde: '11:00', hasta: '18:00' }] }],
  ['en descanso', { descanso: { desde: '10:00', hasta: '11:00' } }],
  ['en permiso', { permisos: [{ desde: '00:00', hasta: '24:00' }] }],
])('no sale quien está %s', (_, extra) => {
  expect(quienes([barbero('b2')], [columna('b2', extra)])).toEqual([]);
});

test('no sale quien no tiene columna ese día', () => {
  expect(quienes([barbero('b2')], [])).toEqual([]);
});

test('con varios servicios tiene que hacerlos todos', () => {
  const servicios = [{ id: 's1' }, { id: 's2' }];
  const dos = [barbero('b2'), barbero('b3', { servicios: ['s1', 's2'] })];
  const dia = { barberos: dos.map((b) => columna(b.id)), citas: [] as CitaAgenda[] };
  const con = libres({ ...CITA, servicios } as CitaAgenda, dos, dia as unknown as DiaAgenda);
  expect(con.map((b) => b.id)).toEqual(['b3']);
});
