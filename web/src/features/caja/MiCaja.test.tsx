import { screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const CORTE = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'barbero' };
const VALE = {
  id: 'v1',
  tipo: 'vale',
  barbero: 'Julián',
  valor: 5000,
  medio: 'efectivo',
  fecha: '2026-12-31',
  hora: '10:00',
  borrable: true,
};

test('el barbero ve lo que tiene por cobrar, sin acciones', async () => {
  apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [CORTE] }],
    '/v1/barberias/1': [200, { ...CORTE, estado: 'al_dia', moneda: 'COP' }],
    '/v1/barberias/1/caja/mia': [
      200,
      { comision: 17500, vales: 5000, sin_descontar: [VALE], pagos: [] },
    ],
  });
  montar('/b/el-corte/mi-caja', authFalsa(ANA));

  expect(await screen.findByText(/12\.500/)).toBeDefined();
  expect(screen.getByText('Todavía no hay pagos.')).toBeDefined();
  expect(screen.queryByRole('button', { name: /Borrar|Pagar/ })).toBeNull();
});
