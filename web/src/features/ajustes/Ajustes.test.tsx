import { fireEvent, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const BARBERIA = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const AJUSTES = {
  nombre: 'El Corte',
  whatsapp: null,
  intervalo_min: 30,
  confirma_sola: true,
  plazo_cancelacion_h: 2,
  anticipacion_min: 30,
};

function api(extra: Parameters<typeof apiFalsa>[0] = {}) {
  return apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [BARBERIA] }],
    '/v1/barberias/1': [200, { ...BARBERIA, estado: 'al_dia', moneda: 'COP' }],
    '/v1/barberias/1/ajustes': [200, AJUSTES],
    ...extra,
  });
}

test('guarda los seis ajustes', async () => {
  const falsa = api({ 'PATCH /v1/barberias/1/ajustes': [200, AJUSTES] });
  montar('/b/el-corte/ajustes', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Ajustes' });
  fireEvent.change(screen.getByLabelText(/WhatsApp/), { target: { value: '300 000 0000' } });
  fireEvent.click(screen.getByLabelText('45 min'));
  fireEvent.click(screen.getByRole('switch', { name: /Confirmar reservas sola/ }));
  fireEvent.change(screen.getByLabelText(/cancelar hasta/), { target: { value: '6' } });
  fireEvent.change(screen.getByLabelText(/Anticipación mínima/), { target: { value: '60' } });
  fireEvent.click(screen.getByRole('button', { name: 'Guardar ajustes' }));

  await screen.findByText('Ajustes guardados.');
  const [, opciones] = falsa.mock.calls.find(([, o]) => o?.method === 'PATCH')!;
  expect(JSON.parse(opciones!.body as string)).toEqual({
    nombre: 'El Corte',
    whatsapp: '300 000 0000',
    intervalo_min: 45,
    confirma_sola: false,
    plazo_cancelacion_h: 6,
    anticipacion_min: 60,
  });
});

test('un WhatsApp incompleto lo dice', async () => {
  api({
    'PATCH /v1/barberias/1/ajustes': [422, { codigo: 'dato_no_valido', campo: 'whatsapp' }],
  });
  montar('/b/el-corte/ajustes', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Ajustes' });
  fireEvent.click(screen.getByRole('button', { name: 'Guardar ajustes' }));

  await screen.findByText(/El número está incompleto/);
});
