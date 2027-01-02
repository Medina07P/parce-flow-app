import { fireEvent, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const CORTE = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const SEMANA = {
  desde: '2026-12-28',
  hasta: '2027-01-03',
  en_curso: true,
  total: { total: 112000, citas: 5, variacion: 12 },
  barberos: [{ id: 'b1', nombre: 'Julián', cifras: { total: 112000, citas: 5 } }],
};
const ANTES = {
  desde: '2026-12-21',
  hasta: '2026-12-27',
  en_curso: false,
  total: { total: 100000, citas: 1, variacion: -8 },
  barberos: [],
};
const base = {
  '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [CORTE] }],
  '/v1/barberias/1': [200, { ...CORTE, estado: 'al_dia', moneda: 'COP' }],
  '/v1/barberias/1/reportes?periodo=semana': [200, SEMANA],
  '/v1/barberias/1/reportes?periodo=semana&fecha=2026-12-27': [200, ANTES],
} as Record<string, [number, unknown]>;

test('muestra la semana, cada barbero y retrocede a la anterior', async () => {
  apiFalsa(base);
  montar('/b/el-corte/reportes', authFalsa(ANA));

  expect(await screen.findByText('12 % más que la semana pasada')).toBeDefined();
  expect(screen.getByRole('heading', { name: '28 dic – 3 ene' })).toBeDefined();
  expect(screen.getByText('Julián')).toBeDefined();
  expect(screen.getByRole('button', { name: 'Siguiente' })).toHaveProperty('disabled', true);

  fireEvent.click(screen.getByRole('button', { name: 'Anterior' }));
  expect(await screen.findByText('8 % menos que la semana anterior')).toBeDefined();
  expect(screen.getByText('1 cita atendida')).toBeDefined();
});

test('la pestaña «Mes» pide el mes actual; sin ingresos antes no hay porcentaje', async () => {
  apiFalsa({
    ...base,
    '/v1/barberias/1/reportes?periodo=mes': [
      200,
      { ...SEMANA, desde: '2026-12-01', hasta: '2026-12-31', total: { total: 0, citas: 0 }, barberos: [] },
    ],
  });
  montar('/b/el-corte/reportes', authFalsa(ANA));
  fireEvent.click(await screen.findByRole('button', { name: 'Mes' }));

  expect(await screen.findByRole('heading', { name: 'dic 2026' })).toBeDefined();
  expect(screen.getByText('0 citas atendidas')).toBeDefined();
  expect(screen.queryByText(/que el mes/)).toBeNull();
});
