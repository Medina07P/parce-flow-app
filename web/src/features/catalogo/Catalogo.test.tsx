import { fireEvent, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const BARBERIA = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const CORTE = {
  id: 's1',
  nombre: 'Corte',
  duracion_min: 30,
  precio: 20000,
  visible: true,
  activo: true,
};
const TINTE = { ...CORTE, id: 's2', nombre: 'Tinte', activo: false };
const SANTI = {
  id: 'b1',
  nombre: 'Santiago',
  activo: true,
  servicios: ['s1'],
  horario: [{ dia: 0 }],
};

type Respuestas = Parameters<typeof apiFalsa>[0];

function api(respuestas: Respuestas = {}, rol = 'dueno') {
  return apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [BARBERIA] }],
    '/v1/barberias/1': [200, { ...BARBERIA, rol, estado: 'al_dia', moneda: 'COP' }],
    '/v1/barberias/1/servicios': [200, [CORTE, TINTE]],
    '/v1/barberias/1/barberos': [200, [SANTI]],
    ...respuestas,
  });
}

const escribir = (etiqueta: string | RegExp, valor: string) =>
  fireEvent.change(screen.getByLabelText(etiqueta), { target: { value: valor } });
const pulsar = (nombre: string | RegExp) =>
  fireEvent.click(screen.getByRole('button', { name: nombre }));
const enviado = (falsa: ReturnType<typeof apiFalsa>, metodo: string) => {
  const llamada = falsa.mock.calls.find(([, o]) => o?.method === metodo);
  return llamada && [llamada[0], JSON.parse(llamada[1]!.body as string) as unknown];
};

test('el panel del dueño lleva a servicios, barberos y ajustes', async () => {
  api();
  montar('/b/el-corte/panel', authFalsa(ANA));

  const servicios = await screen.findByRole('link', { name: /Servicios/ });
  expect(servicios.getAttribute('href')).toBe('/b/el-corte/servicios');
  expect(screen.getAllByText('1 activo')).toHaveLength(2);
  expect(screen.getByRole('link', { name: /Barberos/ })).toBeTruthy();
  expect(screen.getByRole('link', { name: /Ajustes/ })).toBeTruthy();
  expect(screen.queryByText('Deja tu barbería lista')).toBeNull();
});

test('en el primer uso dice lo que falta', async () => {
  api({ '/v1/barberias/1/barberos': [200, []] });
  montar('/b/el-corte/panel', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Vas bien. Sigue el equipo.' });
  expect(screen.getByRole('link', { name: /Agrega tus barberos/ })).toBeTruthy();
  expect(screen.getByText('Hecho: 1 servicio')).toBeTruthy();
  expect(screen.getByText('Cuando tengas barberos')).toBeTruthy();
});

test('el panel del barbero solo ofrece lo suyo', async () => {
  api({}, 'barbero');
  montar('/b/el-corte/panel', authFalsa(ANA));

  await screen.findByRole('link', { name: /Mi perfil/ });
  expect(screen.getByRole('link', { name: /Servicios/ })).toBeTruthy();
  expect(screen.queryByRole('link', { name: /Ajustes/ })).toBeNull();
});

test('lista los servicios con precio y estado', async () => {
  api();
  montar('/b/el-corte/servicios', authFalsa(ANA));

  const corte = await screen.findByRole('link', { name: /Corte.*30 min.*20\.000/ });
  expect(corte.getAttribute('href')).toBe('/b/el-corte/servicios/s1');
  expect(screen.getByText('Desactivado')).toBeTruthy();
  expect(screen.getByRole('link', { name: 'Nuevo servicio' })).toBeTruthy();
});

test('sin servicios invita a crear el primero', async () => {
  api({ '/v1/barberias/1/servicios': [200, []] });
  montar('/b/el-corte/servicios', authFalsa(ANA));

  await screen.findByText(/Aún no hay servicios/);
});

test('el barbero consulta sin poder editar', async () => {
  api({ '/v1/barberias/1/servicios': [200, [CORTE]] }, 'barbero');
  montar('/b/el-corte/servicios', authFalsa(ANA));

  await screen.findByText('Corte');
  expect(screen.queryByRole('link', { name: 'Nuevo servicio' })).toBeNull();
  expect(screen.queryByRole('link', { name: /30 min/ })).toBeNull();
});

test('crea un servicio', async () => {
  const falsa = api({ 'POST /v1/barberias/1/servicios': [201, CORTE] });
  montar('/b/el-corte/servicios/nuevo', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Nuevo servicio' });
  escribir('Nombre', 'Barba');
  pulsar('Cinco minutos más');
  escribir(/Precio/, '12.000');
  pulsar('Crear servicio');

  await screen.findByText('Servicio creado.');
  expect(enviado(falsa, 'POST')).toEqual([
    '/v1/barberias/1/servicios',
    { nombre: 'Barba', duracion_min: 35, precio: 12000, visible: true, activo: true },
  ]);
});

test('si un dato no sirve lo dice y conserva lo escrito', async () => {
  api({ 'POST /v1/barberias/1/servicios': [422, { codigo: 'dato_no_valido', campo: 'nombre' }] });
  montar('/b/el-corte/servicios/nuevo', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Nuevo servicio' });
  escribir('Nombre', 'Barba');
  escribir(/Precio/, '0');
  pulsar('Crear servicio');

  await screen.findByText(/Escribe un nombre/);
  const nombre = screen.getByLabelText<HTMLInputElement>('Nombre');
  expect(nombre.value).toBe('Barba');
  expect(nombre.getAttribute('aria-invalid')).toBe('true');
});

test('desactivar pide confirmación', async () => {
  const falsa = api({ 'PATCH /v1/barberias/1/servicios/s1': [200, { ...CORTE, activo: false }] });
  montar('/b/el-corte/servicios/s1', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Corte' });
  pulsar('Desactivar servicio');
  expect(enviado(falsa, 'PATCH')).toBeUndefined();
  pulsar('Sí, desactivar');

  await screen.findByText('Servicio desactivado.');
  expect(enviado(falsa, 'PATCH')?.[1]).toMatchObject({ nombre: 'Corte', activo: false });
});
