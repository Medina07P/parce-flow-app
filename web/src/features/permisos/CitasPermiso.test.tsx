import { fireEvent, screen, waitFor, within } from '@testing-library/react';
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

const dia = (citas: unknown[] = []) => ({
  fecha: '2099-01-09',
  hoy: '2026-12-26',
  ahora: '11:00',
  rol: 'dueno',
  permisos: { confirmar: true, ver_celular: true, agendar: true },
  barberos: [
    { id: 'b1', nombre: 'Santiago', color: 0, turnos: [], permisos: [] },
    {
      id: 'b2',
      nombre: 'Mateo',
      color: 1,
      turnos: [{ desde: '09:00', hasta: '18:00' }],
      permisos: [],
    },
  ],
  citas,
  resumen: { citas: 0, por_confirmar: 0, atendidas: 0 },
});
const CAMILA = { ...cita('c1', '09:00', 'Camila'), celular: '573000000000' };
const EQUIPO = [
  { id: 'b1', nombre: 'Santiago', color: 0, activo: true, servicios: ['s1'], horario: [{}] },
  { id: 'b2', nombre: 'Mateo', color: 1, activo: true, servicios: ['s1'], horario: [{}] },
];
const SERVICIO = { id: 's1', nombre: 'Corte', duracion_min: 30, precio: 20000, activo: true };

const resolver = (respuestas: Parameters<typeof apiFalsa>[0] = {}) =>
  api({
    '/v1/barberias/1/barberos': [200, EQUIPO],
    '/v1/barberias/1/servicios': [200, [SERVICIO]],
    '/v1/barberias/1/agenda?fecha=2099-01-09': [200, dia([CAMILA])],
    [`${PERMISOS}/p1/citas`]: [200, [CAMILA]],
    ...respuestas,
  });

const pulsar = async (nombre: string | RegExp) =>
  fireEvent.click(await screen.findByRole('button', { name: nombre, hidden: true }));
const pedidos = (falsa: ReturnType<typeof apiFalsa>, url: string) =>
  falsa.mock.calls.filter(([u]) => u === url).length;

test('pasar a otro barbero envía el mismo día y hora, lo visto y una clave', async () => {
  const falsa = resolver({
    'PUT /v1/barberias/1/citas/c1': [200, { ...CAMILA, barbero_id: 'b2' }],
  });
  abrir();

  await pulsar('Pasar a otro barbero');
  expect(await screen.findByText('Camila Rojas · Viernes 9 de enero, 9:00 a. m.')).toBeTruthy();
  await pulsar(/Mateo/);

  await screen.findByText('Pasó a Mateo');
  const [, opciones] = falsa.mock.calls.find(([, o]) => o?.method === 'PUT')!;
  expect(JSON.parse(opciones!.body as string)).toEqual({
    barbero_id: 'b2',
    servicio_id: 's1',
    fecha: '2099-01-09',
    hora: '09:00',
    fuera_de_horario: false,
    visto: { estado: 'confirmada', barbero_id: 'b1', fecha: '2099-01-09', hora: '09:00' },
  });
  const cabeceras = opciones!.headers as Record<string, string>;
  expect(cabeceras['Idempotency-Key']).toMatch(/^[0-9a-f-]{36}$/);
  expect(screen.getByText('Cita pasada a Mateo')).toBeTruthy();
  expect(screen.getByText('Todas quedaron resueltas.')).toBeTruthy();
  expect(screen.queryByRole('button', { name: 'Pasar a otro barbero' })).toBeNull();
  // Sale la hoja para avisarle y queda el botón para después.
  expect(screen.getByRole('heading', { name: 'Avísale a Camila', hidden: true })).toBeTruthy();
  await pulsar('Ahora no');
  expect(screen.getByRole('button', { name: 'Avisar por WhatsApp' })).toBeTruthy();
});

test.each([
  ['está ocupado', { '/v1/barberias/1/agenda?fecha=2099-01-09': [200, dia([CAMILA, OCUPA()])] }],
  [
    'el servicio ya no se ofrece',
    { '/v1/barberias/1/servicios': [200, [{ ...SERVICIO, activo: false }]] },
  ],
] as [string, Parameters<typeof apiFalsa>[0]][])(
  'sin nadie porque %s, ofrece reprogramar',
  async (_, respuestas) => {
    resolver(respuestas);
    abrir();

    await pulsar('Pasar a otro barbero');

    await screen.findByText('Nadie que haga corte está libre a esa hora.');
    const hoja = screen.getByRole('dialog', { hidden: true });
    const enlace = within(hoja).getByRole('link', { name: 'Reprogramar', hidden: true });
    expect(enlace.getAttribute('href')).toBe('/b/el-corte/citas/c1?fecha=2099-01-09&permiso=p1');
  },
);

function OCUPA() {
  return { ...cita('c9', '09:00', 'Otro'), barbero_id: 'b2' };
}

test('reprogramar vuelve a la lista con lo que quedó', async () => {
  const movida = { ...CAMILA, hora: '15:00' };
  resolver({ 'PUT /v1/barberias/1/citas/c1': [200, movida] });
  abrir();

  fireEvent.click(await screen.findByRole('link', { name: 'Reprogramar' }));
  await screen.findByRole('heading', { name: 'Reprogramar' });
  expect(screen.getByRole('link', { name: 'Citas en el permiso' })).toBeTruthy();
  fireEvent.change(screen.getByLabelText('Otra hora'), { target: { value: '15:00' } });
  await pulsar(/Guardar cambio|de todas formas/);

  await screen.findByRole('heading', { name: 'Citas en el permiso' });
  expect(await screen.findByText('Pasó a viernes 9 de enero, 3:00 p. m.')).toBeTruthy();
  expect(screen.getByText('Cita reprogramada')).toBeTruthy();
});

test('cancelar pide confirmación y deja la marca', async () => {
  const falsa = resolver({
    'POST /v1/barberias/1/citas/c1/estado': [200, { ...CAMILA, estado: 'cancelada' }],
  });
  abrir();

  await pulsar('Cancelar');
  expect(falsa.mock.calls.some(([, o]) => o?.method === 'POST')).toBe(false);
  await pulsar('Sí, cancelar la cita');

  await screen.findByText('Cancelada');
  expect(screen.getByText('Todas quedaron resueltas.')).toBeTruthy();
});

test.each([
  ['cita_cambio', /Esa cita ya cambió/],
  ['franja_ocupada', /acaba de tomar esa hora/],
])('con %s lo dice y vuelve a pedir la lista y el día', async (codigo, texto) => {
  const falsa = resolver({ 'PUT /v1/barberias/1/citas/c1': [409, { codigo }] });
  abrir();
  await pulsar('Pasar a otro barbero');
  await pulsar(/Mateo/);

  expect((await screen.findByRole('alert')).textContent).toMatch(texto);
  await waitFor(() => expect(pedidos(falsa, `${PERMISOS}/p1/citas`)).toBe(2));
  const agenda = '/v1/barberias/1/agenda?fecha=2099-01-09';
  expect(pedidos(falsa, agenda)).toBe(1);
  await pulsar('Pasar a otro barbero');
  await waitFor(() => expect(pedidos(falsa, agenda)).toBe(2));
});
