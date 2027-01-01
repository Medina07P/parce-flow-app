import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const CORTE = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const MATEO = {
  id: 'c1',
  nombre: 'Mateo',
  celular: '+573000000001',
  ultima_visita: '2026-12-15',
  cada_dias: 14,
  bloqueo: null,
  codigo: 'abc',
};
const LISTA = { activo: true, avisos_mes: 4, reservaron_mes: 1, clientes: [MATEO] };
const RUTA = '/v1/barberias/1/volver';

const api = (extra: Parameters<typeof apiFalsa>[0] = {}) =>
  apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [CORTE] }],
    '/v1/barberias/1': [200, { ...CORTE, estado: 'al_dia', moneda: 'COP' }],
    [RUTA]: [200, LISTA],
    ...extra,
  });

const abrir = () => montar('/b/el-corte/invitar', authFalsa(ANA));

test('muestra a quién invitar y el resultado del mes', async () => {
  api();
  abrir();
  await screen.findByText('Mateo');
  screen.getByText('4 avisos este mes; 1 reservó en los 3 días siguientes.');
  screen.getByText(/Cada 14 días/);
});

test('Escribir abre WhatsApp con el texto y anota el envío', async () => {
  const falsa = api({
    [`POST ${RUTA}/c1`]: [200, { ...LISTA, clientes: [{ ...MATEO, bloqueo: 'enviado' }] }],
  });
  abrir();
  const enlace = await screen.findByRole('link', { name: 'Escribir' });
  const url = new URL(enlace.getAttribute('href')!);
  expect(url.pathname).toBe('/573000000001');
  expect(url.searchParams.get('text')).toBe(
    'Hola, Mateo. Te saludamos de El Corte. Ya casi es momento de tu próximo corte y nos ' +
      `gustaría atenderte. Elige la hora que mejor te quede: ${window.location.origin}/b/el-corte` +
      '\n\nSi prefieres no recibir estos mensajes, puedes desactivarlos aquí: ' +
      `${window.location.origin}/c#abc`,
  );
  fireEvent.click(enlace);
  await screen.findByText('Ya le escribiste.');
  expect(screen.queryByRole('link', { name: 'Escribir' })).toBeNull();
  expect(falsa.mock.calls.some(([, o]) => o?.method === 'POST')).toBe(true);
});

test('fuera del horario el botón se bloquea y lo explica', async () => {
  api({ [RUTA]: [200, { ...LISTA, clientes: [{ ...MATEO, bloqueo: 'horario' }] }] });
  abrir();
  const boton = await screen.findByRole('button', { name: 'Escribir' });
  expect(boton.hasAttribute('disabled')).toBe(true);
  screen.getByText(/Solo se puede escribir de lunes a viernes/);
});

test('quitar recordatorios pide confirmación', async () => {
  const falsa = api({ [`DELETE ${RUTA}/c1`]: [200, { ...LISTA, clientes: [] }] });
  abrir();
  fireEvent.click(await screen.findByRole('button', { name: 'Quitar recordatorios' }));
  expect(falsa.mock.calls.some(([, o]) => o?.method === 'DELETE')).toBe(false);
  fireEvent.click(screen.getByRole('button', { name: 'Sí, quitar' }));
  await screen.findByText('Nadie por invitar por ahora.');
});

test('el interruptor apaga los de la barbería', async () => {
  const falsa = api({ [`PUT ${RUTA}`]: [200, { ...LISTA, activo: false, clientes: [] }] });
  abrir();
  fireEvent.click(await screen.findByRole('switch', { name: /Recordatorios para volver/ }));
  await screen.findByText('Están apagados: no sale ningún aviso.');
  await waitFor(() => {
    const envio = falsa.mock.calls.find(([, o]) => o?.method === 'PUT');
    expect(JSON.parse(String(envio?.[1]?.body))).toEqual({ activo: false });
  });
});
