import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const BARBERIA = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const PERMISOS = '/v1/barberias/1/permisos';
const PERMISO = {
  id: 'p1',
  barbero_id: 'b1',
  barbero: 'Santiago',
  desde: '2099-01-09',
  hasta: '2099-01-09',
  hora_desde: null,
  hora_hasta: null,
  motivo: '',
  estado: 'aprobado',
  respuesta: '',
  es_mio: false,
  pedido_por_dueno: true,
  solicitado_en: '2026-12-26T15:12:00Z',
  respondido_en: null,
  anulado_en: null,
};
const cita = (id: string, hora: string, nombre: string, fecha = '2099-01-09') => ({
  id,
  barbero_id: 'b1',
  servicio_id: 's1',
  fecha,
  hora,
  duracion_min: 30,
  nombre,
  apellido: 'Rojas',
  servicio: 'Corte',
  precio: 20000,
  nota: '',
  estado: 'confirmada',
  en_permiso: true,
});

function api(respuestas: Parameters<typeof apiFalsa>[0] = {}, rol = 'dueno') {
  return apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [BARBERIA] }],
    '/v1/barberias/1': [200, { ...BARBERIA, rol, estado: 'al_dia', moneda: 'COP' }],
    '/v1/barberias/1/barberos': [200, [{ id: 'b1', nombre: 'Santiago', color: 0, activo: true }]],
    [PERMISOS]: [200, [PERMISO]],
    [`${PERMISOS}/p1/citas`]: [200, [cita('c1', '09:00', 'Camila'), cita('c2', '14:30', 'Laura')]],
    ...respuestas,
  });
}

const abrir = (ruta = '/b/el-corte/permisos/p1/citas') => montar(ruta, authFalsa(ANA));

test('cuenta las citas por resolver y dice que aprobar no cancela', async () => {
  api();
  abrir();

  await screen.findByRole('heading', { name: 'Citas en el permiso' });
  expect(screen.getByText('Santiago · Viernes 9 de enero')).toBeTruthy();
  expect(screen.getByText('2 sin resolver')).toBeTruthy();
  expect(screen.getByText(/Aprobar no cancela nada/)).toBeTruthy();
  const filas = screen.getAllByRole('listitem').map((f) => f.textContent);
  expect(filas[0]).toContain('Camila Rojas');
  expect(filas[0]).toContain('Corte, 30 min');
  expect(filas[1]).toContain('Laura Rojas');
  // Un solo día: la fecha ya está arriba.
  expect(filas[0]).not.toContain('enero');
  expect(screen.getByRole('link', { name: 'Permisos' }).getAttribute('href')).toBe(
    '/b/el-corte/permisos',
  );
});

test('si el permiso abarca varios días, cada cita dice el suyo', async () => {
  api({
    [PERMISOS]: [200, [{ ...PERMISO, barbero_id: null, barbero: null, hasta: '2099-01-12' }]],
    [`${PERMISOS}/p1/citas`]: [200, [cita('c1', '09:00', 'Camila', '2099-01-10')]],
  });
  abrir();

  await screen.findByText('Toda la barbería · Del 9 al 12 de enero');
  const fila = screen.getByText('Camila Rojas').closest('li')!;
  expect(fila.textContent).toContain('Sábado 10 de enero');
});

test('sin citas, lo dice', async () => {
  api({ [`${PERMISOS}/p1/citas`]: [200, []] });
  abrir();

  await screen.findByText('Este permiso no toca ninguna cita.');
  expect(screen.queryByText(/sin resolver/)).toBeNull();
});

test('al barbero lo lleva a la agenda', async () => {
  const falsa = api({}, 'barbero');
  abrir();

  const pidio = (ruta: string) => falsa.mock.calls.some(([url]) => url.startsWith(ruta));
  await waitFor(() => expect(pidio('/v1/barberias/1/agenda')).toBe(true));
  expect(screen.queryByRole('heading', { name: 'Citas en el permiso' })).toBeNull();
  expect(pidio(`${PERMISOS}/p1/citas`)).toBe(false);
});

test('aprobar lleva a las citas del permiso con su aviso', async () => {
  api({
    [PERMISOS]: [200, [{ ...PERMISO, estado: 'pendiente', pedido_por_dueno: false }]],
    [`PATCH ${PERMISOS}/p1`]: [200, PERMISO],
  });
  abrir('/b/el-corte/permisos/p1');

  fireEvent.click(await screen.findByRole('button', { name: 'Aprobar' }));

  await screen.findByRole('heading', { name: 'Citas en el permiso' });
  expect(screen.getByText('Permiso aprobado.')).toBeTruthy();
});

test('lo que registra el dueño lleva a sus citas', async () => {
  api({ [`POST ${PERMISOS}`]: [201, PERMISO] });
  abrir('/b/el-corte/permisos/nuevo');

  fireEvent.click(await screen.findByRole('button', { name: 'Registrar permiso' }));

  await screen.findByRole('heading', { name: 'Citas en el permiso' });
  expect(screen.getByText('Permiso registrado.')).toBeTruthy();
});

test('el detalle de uno aprobado vuelve a las citas, solo para el dueño', async () => {
  api();
  abrir('/b/el-corte/permisos/p1');

  const enlace = await screen.findByRole('link', { name: 'Ver citas afectadas' });
  expect(enlace.getAttribute('href')).toBe('/b/el-corte/permisos/p1/citas');
});

test.each([
  ['dueno', 'pendiente'],
  ['barbero', 'aprobado'],
])('sin botón de citas: %s con permiso %s', async (rol, estado) => {
  api({ [PERMISOS]: [200, [{ ...PERMISO, estado, es_mio: true }]] }, rol);
  abrir('/b/el-corte/permisos/p1');

  await screen.findByRole('heading', { name: 'Historial' });
  expect(screen.queryByRole('link', { name: 'Ver citas afectadas' })).toBeNull();
});
