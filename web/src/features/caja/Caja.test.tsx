import { fireEvent, screen, waitFor } from '@testing-library/react';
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
};

const rutas = () =>
  apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [CORTE] }],
    '/v1/barberias/1': [200, { ...CORTE, estado: 'al_dia', moneda: 'COP' }],
    '/v1/barberias/1/caja': [200, { activa: true, base: 'completo', porcentajes: [] }],
    '/v1/barberias/1/caja/dia': [200, DIA],
    'PUT /v1/barberias/1/citas/c1/pago': [200, {}],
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
