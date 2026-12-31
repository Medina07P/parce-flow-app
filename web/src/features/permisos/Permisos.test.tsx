import { fireEvent, screen, within } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const BARBERIA = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const SANTI = {
  id: 'b1',
  nombre: 'Santiago',
  color: 0,
  descripcion: '',
  foto: null,
  activo: true,
  servicios: [],
  acceso: null,
  es_mio: false,
  horario: [{ dia: 0, entrada: '09:00', salida: '19:00' }],
};
const PEDIDO = {
  id: 'p1',
  barbero_id: 'b1',
  barbero: 'Santiago',
  desde: '2099-01-09',
  hasta: '2099-01-09',
  hora_desde: null,
  hora_hasta: null,
  motivo: 'Asunto personal',
  estado: 'pendiente',
  respuesta: '',
  es_mio: false,
  pedido_por_dueno: false,
  solicitado_en: '2026-12-26T15:12:00Z',
  respondido_en: null,
  anulado_en: null,
};
const APROBADO = {
  ...PEDIDO,
  estado: 'aprobado',
  respondido_en: '2026-12-27T13:05:00Z',
};
const PERMISOS = '/v1/barberias/1/permisos';

function api(respuestas: Parameters<typeof apiFalsa>[0] = {}, rol = 'dueno') {
  return apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [BARBERIA] }],
    '/v1/barberias/1': [200, { ...BARBERIA, rol, estado: 'al_dia', moneda: 'COP' }],
    '/v1/barberias/1/servicios': [200, [{ id: 's1', activo: true }]],
    '/v1/barberias/1/barberos': [200, [SANTI]],
    [PERMISOS]: [200, [PEDIDO]],
    [`POST ${PERMISOS}`]: [201, APROBADO],
    [`PATCH ${PERMISOS}/p1`]: [200, APROBADO],
    [`${PERMISOS}/p1/citas`]: [200, []],
    ...respuestas,
  });
}

const escribir = (etiqueta: string | RegExp, valor: string) =>
  fireEvent.change(screen.getByLabelText(etiqueta), { target: { value: valor } });
const pulsar = (nombre: string | RegExp) =>
  fireEvent.click(screen.getByRole('button', { name: nombre }));
const enviado = (falsa: ReturnType<typeof apiFalsa>, metodo: string) =>
  JSON.parse(falsa.mock.calls.find(([, o]) => o?.method === metodo)![1]!.body as string) as unknown;

test('el inicio del dueño cuenta los permisos por responder', async () => {
  api();
  montar('/b/el-corte/mas', authFalsa(ANA));

  const fila = await screen.findByRole('link', { name: /Permisos/ });
  expect(await within(fila).findByText('1 por responder')).toBeTruthy();
});

test('la lista separa por responder, próximos y anteriores', async () => {
  api({
    [PERMISOS]: [
      200,
      [
        PEDIDO,
        { ...APROBADO, id: 'p2', barbero_id: null, barbero: null },
        { ...APROBADO, id: 'p3', estado: 'anulado' },
      ],
    ],
  });
  montar('/b/el-corte/permisos', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Por responder' });
  expect(screen.getByRole('heading', { name: 'Próximos' })).toBeTruthy();
  expect(screen.getByRole('heading', { name: 'Anteriores' })).toBeTruthy();
  const todos = screen.getByRole('link', { name: /Toda la barbería/ });
  expect(within(todos).getByText('Aprobado')).toBeTruthy();
  expect(todos.getAttribute('href')).toBe('/b/el-corte/permisos/p2');
});

test('sin permisos, explica para qué sirven', async () => {
  api({ [PERMISOS]: [200, []] });
  montar('/b/el-corte/permisos', authFalsa(ANA));

  await screen.findByText(/Anota aquí los festivos/);
  expect(screen.getByRole('link', { name: 'Registrar permiso' })).toBeTruthy();
});

test('registra días para toda la barbería', async () => {
  const falsa = api();
  montar('/b/el-corte/permisos/nuevo', authFalsa(ANA));

  await screen.findByRole('radio', { name: 'Santiago' });
  escribir('Desde', '2099-01-01');
  escribir('Hasta', '2099-01-02');
  pulsar('Registrar permiso');

  await screen.findByText('Permiso registrado.');
  expect(enviado(falsa, 'POST')).toEqual({
    barbero_id: null,
    desde: '2099-01-01',
    hasta: '2099-01-02',
    motivo: '',
  });
});

test('registra unas horas para un barbero', async () => {
  const falsa = api();
  montar('/b/el-corte/permisos/nuevo', authFalsa(ANA));

  fireEvent.click(await screen.findByRole('radio', { name: 'Santiago' }));
  fireEvent.click(screen.getByRole('radio', { name: 'Unas horas' }));
  escribir('Día', '2099-01-08');
  escribir('De', '14:00');
  escribir('A', '16:00');
  escribir(/Motivo/, 'Vuelta');
  pulsar('Registrar permiso');

  await screen.findByText('Permiso registrado.');
  expect(enviado(falsa, 'POST')).toEqual({
    barbero_id: 'b1',
    desde: '2099-01-08',
    hasta: '2099-01-08',
    hora_desde: '14:00',
    hora_hasta: '16:00',
    motivo: 'Vuelta',
  });
});

test.each([
  ['Aprobar', 'aprobar', 'Permiso aprobado.'],
  ['Rechazar', 'rechazar', 'Permiso rechazado.'],
])('%s envía la respuesta', async (boton, accion, aviso) => {
  const falsa = api();
  montar('/b/el-corte/permisos/p1', authFalsa(ANA));

  await screen.findByText('«Asunto personal»');
  expect(screen.getByText('Santiago lo pidió')).toBeTruthy();
  escribir(/Respuesta/, 'Listo');
  pulsar(boton);

  await screen.findByText(aviso);
  expect(enviado(falsa, 'PATCH')).toEqual({ accion, respuesta: 'Listo' });
});

test('si ya lo respondieron, lo dice', async () => {
  api({ [`PATCH ${PERMISOS}/p1`]: [409, { codigo: 'permiso_ya_respondido' }] });
  montar('/b/el-corte/permisos/p1', authFalsa(ANA));

  await screen.findByText('«Asunto personal»');
  pulsar('Aprobar');

  expect((await screen.findByRole('alert')).textContent).toMatch(/ya fue respondido/);
});

test('anular pide confirmación', async () => {
  const falsa = api({ [PERMISOS]: [200, [APROBADO]] });
  montar('/b/el-corte/permisos/p1', authFalsa(ANA));

  fireEvent.click(await screen.findByRole('button', { name: 'Anular permiso' }));
  expect(falsa.mock.calls.some(([, o]) => o?.method === 'PATCH')).toBe(false);
  fireEvent.click(screen.getByRole('button', { name: 'Sí, anular', hidden: true }));

  await screen.findByText('Permiso anulado.');
  expect(enviado(falsa, 'PATCH')).toEqual({ accion: 'anular', respuesta: '' });
});

test('el barbero pide sin elegir para quién', async () => {
  const falsa = api({ '/v1/barberias/1/barberos': [200, [{ ...SANTI, es_mio: true }]] }, 'barbero');
  montar('/b/el-corte/permisos/nuevo', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Pedir permiso' });
  await screen.findByRole('button', { name: 'Enviar solicitud' });
  expect(screen.queryByText('¿Para quién?')).toBeNull();
  escribir('Desde', '2099-01-01');
  escribir('Hasta', '2099-01-01');
  pulsar('Enviar solicitud');

  await screen.findByText('Solicitud enviada.');
  expect(enviado(falsa, 'POST')).toMatchObject({ barbero_id: 'b1' });
});

test('el barbero retira lo suyo y no puede aprobar', async () => {
  const falsa = api({ [PERMISOS]: [200, [{ ...PEDIDO, es_mio: true }]] }, 'barbero');
  montar('/b/el-corte/permisos/p1', authFalsa(ANA));

  fireEvent.click(await screen.findByRole('button', { name: 'Retirar solicitud' }));
  expect(screen.queryByRole('button', { name: 'Aprobar' })).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'Sí, retirar', hidden: true }));

  await screen.findByText('Solicitud retirada.');
  expect(enviado(falsa, 'PATCH')).toEqual({ accion: 'retirar', respuesta: '' });
});

test('el barbero sin permisos ve dónde pedirlos', async () => {
  api({ [PERMISOS]: [200, []] }, 'barbero');
  montar('/b/el-corte/permisos', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Mis permisos' });
  expect(screen.getByText(/Aún no has pedido permisos/)).toBeTruthy();
  expect(screen.getByRole('link', { name: 'Pedir permiso' })).toBeTruthy();
});
