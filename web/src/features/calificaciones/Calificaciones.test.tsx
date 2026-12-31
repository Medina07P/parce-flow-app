import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const CORTE = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const BASE = '/v1/barberias/1/calificaciones';
const FILA = {
  cita_id: 'c1',
  barbero_id: 'b1',
  barbero: 'Santi',
  estrellas: 2,
  nombre: 'Mateo',
  comentario: 'Esperé media hora.',
  fecha: '2026-12-12',
  oculta: false,
};
const LISTA = { promedio: 4.8, total: 23, hay_mas: false, lista: [FILA] };

function api(rol: 'dueno' | 'barbero', extra: Parameters<typeof apiFalsa>[0] = {}) {
  return apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [{ ...CORTE, rol }] }],
    '/v1/barberias/1': [200, { ...CORTE, rol, estado: 'al_dia', moneda: 'COP' }],
    '/v1/barberias/1/barberos': [
      200,
      [
        { id: 'b1', nombre: 'Santi' },
        { id: 'b2', nombre: 'Julián' },
      ],
    ],
    [`${BASE}?pagina=0`]: [200, LISTA],
    ...extra,
  });
}

const abrir = () => montar('/b/el-corte/calificaciones', authFalsa(ANA));

test('el dueño filtra por barbero y oculta un comentario', async () => {
  const falsa = api('dueno', {
    [`${BASE}?barbero=b2&pagina=0`]: [200, { ...LISTA, promedio: null, total: 0, lista: [] }],
    [`PATCH ${BASE}/c1`]: [200, null],
  });
  abrir();

  await screen.findByText('4,8');
  screen.getByText('23 calificaciones');
  screen.getByText(/^Mateo · con Santi · 12 de diciembre/);
  fireEvent.click(screen.getByRole('button', { name: 'Ocultar comentario' }));
  await waitFor(() => {
    const patch = falsa.mock.calls.find(([, o]) => o?.method === 'PATCH');
    expect(JSON.parse(String(patch?.[1]?.body))).toEqual({ oculta: true });
  });
  fireEvent.click(screen.getByRole('button', { name: 'Julián' }));
  await screen.findByText('Sin calificaciones todavía.');
});

test('el comentario oculto se puede volver a mostrar', async () => {
  api('dueno', { [`${BASE}?pagina=0`]: [200, { ...LISTA, lista: [{ ...FILA, oculta: true }] }] });
  abrir();

  await screen.findByText('Oculto al público');
  screen.getByRole('button', { name: 'Mostrar comentario' });
});

test('el barbero ve las suyas sin ocultar', async () => {
  api('barbero');
  abrir();

  await screen.findByRole('heading', { name: 'Mis calificaciones' });
  await screen.findByText('Esperé media hora.');
  expect(screen.queryByRole('button', { name: 'Ocultar comentario' })).toBeNull();
  expect(screen.queryByRole('group', { name: 'Barbero' })).toBeNull();
});

test('la baldosa lleva a la pantalla', async () => {
  api('barbero');
  montar('/b/el-corte/mas', authFalsa(ANA));

  const enlace = await screen.findByRole('link', { name: /Mis calificaciones/ });
  expect(enlace.getAttribute('href')).toBe('/b/el-corte/calificaciones');
});
