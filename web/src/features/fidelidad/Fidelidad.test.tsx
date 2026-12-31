import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const CORTE = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const APAGADO = { activo: false, cortes: 6, descuento: 100, reinicio_meses: null, servicios: [] };

test('el dueño activa el programa con sus servicios', async () => {
  const fetchFalso = apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [CORTE] }],
    '/v1/barberias/1': [200, { ...CORTE, estado: 'al_dia', moneda: 'COP' }],
    '/v1/barberias/1/servicios': [200, [{ id: 's1', nombre: 'Corte clásico', activo: true }]],
    '/v1/barberias/1/fidelidad': [200, APAGADO],
    'PUT /v1/barberias/1/fidelidad': [
      200,
      { ...APAGADO, activo: true, cortes: 5, servicios: ['s1'] },
    ],
  });
  montar('/b/el-corte/fidelidad', authFalsa(ANA));

  fireEvent.click(await screen.findByRole('switch', { name: /Programa de fidelidad/ }));
  fireEvent.change(screen.getByLabelText(/Cortes para ganar el premio/), {
    target: { value: '5' },
  });
  fireEvent.click(screen.getByRole('checkbox', { name: 'Corte clásico' }));
  fireEvent.click(screen.getByRole('button', { name: 'Guardar programa' }));

  await screen.findByText('Programa guardado.');
  await waitFor(() => {
    const envio = fetchFalso.mock.calls.find(([, o]) => o?.method === 'PUT');
    expect(JSON.parse(String(envio?.[1]?.body))).toEqual({
      ...APAGADO,
      activo: true,
      cortes: 5,
      servicios: ['s1'],
    });
  });
});
