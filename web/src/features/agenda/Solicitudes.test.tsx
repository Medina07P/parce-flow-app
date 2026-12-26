import { fireEvent, screen, within } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const CORTE = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const CITA = {
  id: 'c2',
  barbero_id: 'b1',
  fecha: '2026-12-27',
  hora: '11:30',
  duracion_min: 30,
  nombre: 'Julián',
  apellido: 'Pérez',
  servicio: 'Corte',
  precio: 20000,
  nota: '',
  estado: 'reservada',
  celular: '573000000001',
};

function api(solicitudes: unknown[], extra: Record<string, [number, unknown]> = {}) {
  return apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [CORTE] }],
    '/v1/barberias/1': [200, { ...CORTE, estado: 'al_dia', moneda: 'COP' }],
    '/v1/barberias/1/solicitudes': [200, solicitudes],
    '/v1/barberias/1/agenda': [
      200,
      { hoy: '2026-12-26', rol: 'dueno', barberos: [{ id: 'b1', nombre: 'Santiago' }] },
    ],
    ...extra,
  });
}

test('lista lo que falta por confirmar y confirma desde ahí', async () => {
  const fetchFalso = api([CITA], {
    'POST /v1/barberias/1/citas/c2/estado': [200, { ...CITA, estado: 'confirmada' }],
  });
  montar('/b/el-corte/solicitudes', authFalsa(ANA));

  await screen.findByText('Mañana, 27 dic, 11:30 a. m.');
  expect(screen.getByText('Julián Pérez · Corte con Santiago')).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Confirmar' }));

  await screen.findByText('Cita confirmada');
  expect(fetchFalso.mock.calls.some(([, o]) => o?.method === 'POST')).toBe(true);
});

test('cancelar desde solicitudes pide confirmación', async () => {
  const fetchFalso = api([CITA]);
  montar('/b/el-corte/solicitudes', authFalsa(ANA));

  fireEvent.click(await screen.findByRole('button', { name: 'Cancelar' }));

  const hoja = within(screen.getByRole('dialog'));
  expect(hoja.getByRole('heading', { name: '¿Cancelar la cita de Julián?' })).toBeTruthy();
  expect(hoja.getByText('Después puedes avisarle por WhatsApp.')).toBeTruthy();
  expect(fetchFalso.mock.calls.every(([, o]) => o?.method !== 'POST')).toBe(true);
});

test('sin solicitudes lo dice', async () => {
  api([]);
  montar('/b/el-corte/solicitudes', authFalsa(ANA));

  await screen.findByText('No hay solicitudes pendientes.');
});
