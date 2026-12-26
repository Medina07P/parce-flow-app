import { act, screen, waitFor } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';
import { escucharSenal } from '../../sesion/firestore';

vi.mock('../../sesion/firestore', () => ({ escucharSenal: vi.fn(() => () => {}) }));

const BARBERIA = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'barbero' };
const DIA = {
  fecha: '2026-12-26',
  hoy: '2026-12-26',
  ahora: '11:00',
  rol: 'barbero',
  permisos: { confirmar: false, ver_celular: false, agendar: false },
  barberos: [],
  citas: [],
  resumen: { citas: 0, por_confirmar: 0, atendidas: 0 },
};

function abrir(senal: [number, unknown]) {
  const fetchFalso = apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [BARBERIA] }],
    '/v1/barberias/1': [200, { ...BARBERIA, estado: 'al_dia', moneda: 'COP' }],
    '/v1/barberias/1/agenda': [200, DIA],
    '/v1/barberias/1/senal': senal,
  });
  montar('/b/el-corte/panel', authFalsa(ANA));
  return () => fetchFalso.mock.calls.filter(([url]) => url === '/v1/barberias/1/agenda').length;
}

test('vuelve a pedir el día cuando cambia la señal o al volver a la app', async () => {
  const pedidas = abrir([200, { senal: 'abc' }]);
  await waitFor(() => expect(escucharSenal).toHaveBeenCalled());
  const [senal, alCambiar] = vi.mocked(escucharSenal).mock.lastCall!;
  expect(senal).toBe('abc');
  expect(screen.queryByText('No se está actualizando sola.')).toBeNull();

  const antes = pedidas();
  act(() => alCambiar());
  await waitFor(() => expect(pedidas()).toBe(antes + 1));
  act(() => void document.dispatchEvent(new Event('visibilitychange')));
  await waitFor(() => expect(pedidas()).toBe(antes + 2));
});

test('si no puede escuchar, lo dice y deja actualizar a mano', async () => {
  abrir([200, { senal: 'abc' }]);
  await waitFor(() => expect(escucharSenal).toHaveBeenCalled());
  const alFallar = vi.mocked(escucharSenal).mock.lastCall![2];
  act(() => alFallar());

  expect(await screen.findByText('No se está actualizando sola.')).toBeTruthy();
  expect(screen.getByRole('button', { name: 'Actualizar' })).toBeTruthy();
});
