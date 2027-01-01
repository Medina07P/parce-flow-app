import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const CORTE = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const OTRA = { id: '2', slug: 'la-45', nombre: 'La 45', rol: 'barbero' };

function yo(barberias: unknown[], es_superadmin = false): [number, unknown] {
  return [200, { correo: ANA.correo, es_superadmin, barberias }];
}

test('con una barbería entra directo a su panel y muestra el estado', async () => {
  apiFalsa({
    '/v1/yo': yo([CORTE]),
    '/v1/barberias/1': [200, { ...CORTE, estado: 'en_gracia', en_prueba: false, dias_prueba: null, pidio_premium: false }],
    // Sin configurar, el panel del dueño muestra los pasos y no la agenda.
    '/v1/barberias/1/servicios': [200, []],
    '/v1/barberias/1/barberos': [200, []],
  });
  montar('/', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'El Corte' });
  expect(screen.getByText('En gracia')).toBeTruthy();
});

test('con varias barberías deja elegir', async () => {
  apiFalsa({ '/v1/yo': yo([CORTE, OTRA]) });
  montar('/', authFalsa(ANA));

  await screen.findByRole('link', { name: 'La 45' });
});

test('sin barberías ofrece crearla y el superadmin va a administración', async () => {
  apiFalsa({ '/v1/yo': yo([]) });
  const vista = montar('/', authFalsa(ANA));
  await screen.findByRole('heading', { name: 'Aún no tienes barbería' });
  const crear = screen.getByRole('link', { name: 'Crear mi barbería' });
  expect(crear.getAttribute('href')).toBe('/crear');
  vista.unmount();

  apiFalsa({ '/v1/yo': yo([], true), '/v1/admin/barberias': [200, []] });
  montar('/', authFalsa(ANA));
  await screen.findByRole('heading', { name: 'Barberías' });
});

test('una barbería suspendida no ofrece reintentar', async () => {
  apiFalsa({
    '/v1/yo': yo([CORTE]),
    '/v1/barberias/1': [403, { codigo: 'barberia_suspendida' }],
  });
  montar('/b/el-corte/panel', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Barbería suspendida' });
  expect(screen.queryByRole('button', { name: 'Reintentar' })).toBeNull();
});

test('si el servicio falla permite reintentar', async () => {
  apiFalsa({ '/v1/yo': [503, { codigo: 'no_disponible' }] });
  montar('/', authFalsa(ANA));
  await screen.findByRole('heading', { name: 'Algo falló' });

  apiFalsa({ '/v1/yo': yo([CORTE, OTRA]) });
  fireEvent.click(screen.getByRole('button', { name: 'Reintentar' }));

  await screen.findByRole('link', { name: 'El Corte' });
});

test('sin sesión manda a entrar', () => {
  montar('/b/el-corte/panel', authFalsa(null));

  expect(screen.getByRole('heading', { name: 'Entrar' })).toBeTruthy();
});

test('en «Más» se ven el logo y la portada que puso la barbería', async () => {
  apiFalsa({
    '/v1/yo': yo([CORTE]),
    '/v1/barberias/1': [200, { ...CORTE, estado: 'al_dia', en_prueba: false, dias_prueba: null, pidio_premium: false }],
    '/v1/barberias/1/servicios': [200, []],
    '/v1/barberias/1/barberos': [200, []],
    '/v1/publico/barberias/el-corte': [200, { logo: 'l.jpg', portada: 'p.jpg' }],
  });
  montar('/b/el-corte/mas', authFalsa(ANA));

  await waitFor(() => expect(document.querySelector('img[src="/v1/fotos/p.jpg"]')).not.toBeNull());
  expect(document.querySelector('img[src="/v1/fotos/l.jpg"]')).not.toBeNull();
  expect(screen.getByRole('heading', { level: 1, name: 'El Corte' })).toBeTruthy();
});

test('avisa a qué barbero le falta marcar los servicios', async () => {
  apiFalsa({
    '/v1/yo': yo([CORTE]),
    '/v1/barberias/1': [200, { ...CORTE, estado: 'al_dia', en_prueba: false, dias_prueba: null, pidio_premium: false }],
    '/v1/barberias/1/servicios': [200, [{ id: 's1', nombre: 'Corte', activo: true }]],
    '/v1/barberias/1/barberos': [
      200,
      [{ id: 'b1', nombre: 'Ana', activo: true, horario: [{ dia: 1 }], servicios: [] }],
    ],
  });
  montar('/b/el-corte/mas', authFalsa(ANA));

  await screen.findByText('Falta marcar los servicios de Ana');
});

test.each([
  ['todos', 0, 'Servicios creados.'],
  ['solo algunos', 1, 'Se crearon 2 de 3 servicios. Agrega el que falta en Servicios.'],
])('al crear los sugeridos (%s) lo confirma', async (_caso, fallan, mensaje) => {
  const respuestas: Record<string, [number, unknown]> = {
    '/v1/yo': yo([CORTE]),
    '/v1/barberias/1': [200, { ...CORTE, estado: 'al_dia', en_prueba: false, dias_prueba: null, pidio_premium: false }],
    '/v1/barberias/1/servicios': [200, []],
    '/v1/barberias/1/barberos': [200, []],
  };
  const api = apiFalsa(respuestas);
  const normal = api.getMockImplementation()!;
  let creados = 0;
  api.mockImplementation(async (url, opciones) => {
    if (opciones?.method !== 'POST') return normal(url, opciones);
    if (creados === 3 - fallan) return new Response('{"codigo":"no_disponible"}', { status: 503 });
    creados += 1;
    respuestas['/v1/barberias/1/servicios'] = [200, [{ id: 's1', nombre: 'Corte', activo: true }]];
    return new Response('{"id":"s"}', { status: 201 });
  });
  montar('/b/el-corte/mas', authFalsa(ANA));

  for (const nombre of ['Corte', 'Barba', 'Corte y barba']) {
    fireEvent.change(await screen.findByLabelText(`Precio de ${nombre}`), { target: { value: '1' } });
  }
  fireEvent.click(screen.getByRole('button', { name: 'Crear estos servicios' }));

  await screen.findByText(mensaje);
});
