import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const CORTE = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const APAGADA = { activa: false, base: 'completo', porcentajes: [] };

test('el dueño enciende la caja y pone un porcentaje', async () => {
  const fetchFalso = apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [CORTE] }],
    '/v1/barberias/1': [200, { ...CORTE, estado: 'al_dia', moneda: 'COP' }],
    '/v1/barberias/1/barberos': [200, [{ id: 'b1', nombre: 'Julián', activo: true, servicios: [] }]],
    '/v1/barberias/1/servicios': [200, []],
    '/v1/barberias/1/caja': [200, APAGADA],
    'PUT /v1/barberias/1/caja': [200, { ...APAGADA, activa: true }],
  });
  montar('/b/el-corte/caja/ajustes', authFalsa(ANA));

  fireEvent.click(await screen.findByRole('switch', { name: /Usar la caja/ }));
  fireEvent.change(screen.getByLabelText('Porcentaje de Julián'), { target: { value: '50' } });
  fireEvent.click(screen.getByRole('button', { name: 'Guardar' }));

  await screen.findByText('Caja guardada.');
  await waitFor(() => {
    const envio = fetchFalso.mock.calls.find(([, o]) => o?.method === 'PUT');
    expect(JSON.parse(String(envio?.[1]?.body))).toEqual({
      activa: true,
      base: 'completo',
      porcentajes: [{ barbero_id: 'b1', servicio_id: null, porcentaje: 50 }],
      recalcular: false,
    });
  });
});
