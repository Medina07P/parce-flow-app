import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const CORTE = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const DIA = {
  fecha: '2026-12-31',
  hoy: '2026-12-31',
  total: 20000,
  medios: { efectivo: 20000, nequi: 0, daviplata: 0, tarjeta: 0 },
  sin_anotar: [
    {
      cita_id: 'c1',
      hora: '09:00',
      nombre: 'Mateo',
      apellido: 'Gómez',
      servicio: 'Corte',
      barbero: 'Julián',
      precio: 15000,
    },
  ],
  barberos: [{ id: 'b1', nombre: 'Julián', atendidas: 2, cobrado: 35000, comision: 17500 }],
  efectivo_esperado: 20000,
  pendientes: [{ barbero_id: 'b1', nombre: 'Julián', comision: 17500, vales: 5000 }],
  movimientos: [
    {
      id: 'v1',
      tipo: 'vale',
      barbero: 'Julián',
      valor: 5000,
      medio: 'efectivo',
      fecha: '2026-12-31',
      hora: '10:00',
      borrable: true,
    },
  ],
};

const rutas = () =>
  apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [CORTE] }],
    '/v1/barberias/1': [200, { ...CORTE, estado: 'al_dia', moneda: 'COP' }],
    '/v1/barberias/1/caja': [200, { activa: true, base: 'completo', porcentajes: [] }],
    '/v1/barberias/1/caja/dia': [200, DIA],
    'PUT /v1/barberias/1/citas/c1/pago': [200, {}],
    '/v1/barberias/1/barberos': [
      200,
      [{ id: 'b1', nombre: 'Julián', activo: true, servicios: [] }],
    ],
    'POST /v1/barberias/1/caja/pagos': [204, null],
    'POST /v1/barberias/1/caja/salidas': [204, null],
    'DELETE /v1/barberias/1/caja/salidas/v1': [204, null],
  });

test('muestra el día, compara el efectivo y anota lo que falta', async () => {
  const fetchFalso = rutas();
  montar('/b/el-corte/caja', authFalsa(ANA));

  expect(await screen.findByText('Efectivo que debería haber')).toBeDefined();
  fireEvent.click(screen.getByRole('button', { name: 'Contar' }));
  fireEvent.change(screen.getByLabelText('Efectivo contado'), { target: { value: '18000' } });
  expect(screen.getByText(/Faltan/).textContent).toContain('2.000');

  fireEvent.click(screen.getByRole('button', { name: 'Efectivo' }));
  await waitFor(() => {
    const envio = fetchFalso.mock.calls.find(([, o]) => o?.method === 'PUT');
    expect(JSON.parse(String(envio?.[1]?.body))).toEqual({ medio: 'efectivo' });
  });
});

const cuerpoDe = (fetchFalso: ReturnType<typeof apiFalsa>, fin: string) => {
  const envio = fetchFalso.mock.calls.find(([url, o]) => o?.method === 'POST' && url.endsWith(fin));
  return JSON.parse(String(envio?.[1]?.body));
};

test('paga a un barbero lo que la pantalla muestra', async () => {
  const fetchFalso = rutas();
  montar('/b/el-corte/caja', authFalsa(ANA));

  fireEvent.click(await screen.findByRole('button', { name: 'Pagar a Julián' }));
  const hoja = screen.getByRole('dialog', { name: 'Pagar a Julián' });
  expect(within(hoja).getByText(/12\.500/)).toBeDefined();
  fireEvent.click(within(hoja).getByRole('button', { name: 'Nequi' }));
  fireEvent.click(within(hoja).getByRole('button', { name: 'Confirmar pago' }));

  await screen.findByText('Pago registrado.');
  expect(cuerpoDe(fetchFalso, '/caja/pagos')).toMatchObject({
    barbero_id: 'b1',
    comision: 17500,
    vales: 5000,
    medio: 'nequi',
  });
});

test('anota un gasto en efectivo y borra un vale', async () => {
  const fetchFalso = rutas();
  montar('/b/el-corte/caja', authFalsa(ANA));

  fireEvent.click(await screen.findByRole('button', { name: 'Gasto' }));
  const hoja = screen.getByRole('dialog', { name: 'Nuevo gasto' });
  fireEvent.change(within(hoja).getByLabelText('Valor'), { target: { value: '4000' } });
  fireEvent.click(within(hoja).getByRole('button', { name: 'Guardar' }));
  await screen.findByText('Gasto anotado.');
  expect(cuerpoDe(fetchFalso, '/caja/salidas')).toMatchObject({
    tipo: 'gasto',
    barbero_id: null,
    valor: 4000,
    medio: 'efectivo',
    nota: null,
  });

  fireEvent.click(screen.getByRole('button', { name: 'Borrar vale de Julián' }));
  fireEvent.click(screen.getByRole('button', { name: 'Borrar' }));
  await screen.findByText('Borrado.');
});
