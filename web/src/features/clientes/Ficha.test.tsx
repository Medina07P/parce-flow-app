import { fireEvent, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

// El año se fija para que las fechas no dependan de cuándo corran las pruebas.
beforeEach(() => {
  vi.useFakeTimers({ toFake: ['Date'] });
  vi.setSystemTime(new Date('2026-12-26T12:00:00'));
});
afterEach(() => {
  vi.useRealTimers();
});

const CORTE = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const NOTA = {
  con_ficha: true,
  texto: 'Tijera arriba.',
  autor: 'Santiago',
  cambiada: '2026-12-12',
};
const CITA = {
  id: 'c1',
  barbero_id: 'b1',
  fecha: '2026-12-12',
  hora: '15:00',
  servicio: 'Corte',
  barbero: 'Santiago',
  precio: 20000,
  estado: 'completada',
  por_venir: false,
};
const FICHA = {
  id: 'k1',
  nombre: 'Camila',
  apellido: 'Rojas',
  celular: '+573001234567',
  nota: NOTA,
  resumen: {
    barbero: 'Santiago',
    servicio: 'Corte',
    ultima_visita: '2026-12-12',
    inasistencias: 1,
  },
  citas: [CITA],
};
const RUTA = '/v1/barberias/1/clientes/k1';

function api(ficha: unknown, extra: Record<string, [number, unknown]> = {}) {
  return apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [CORTE] }],
    '/v1/barberias/1': [200, { ...CORTE, estado: 'al_dia', moneda: 'COP' }],
    [RUTA]: [200, ficha],
    ...extra,
  });
}
const abrir = () => montar('/b/el-corte/clientes/k1', authFalsa(ANA));

test('muestra la nota, el resumen y el historial', async () => {
  api(FICHA);
  abrir();

  await screen.findByRole('heading', { name: 'Camila Rojas' });
  expect(screen.getByText('Tijera arriba.')).toBeTruthy();
  expect(screen.getByText('La cambió Santiago el 12 de diciembre')).toBeTruthy();
  expect(screen.getByText('1 vez')).toBeTruthy();
  expect(screen.getByText('Atendida')).toBeTruthy();
  expect(
    screen.getByRole('link', { name: 'Escribir por WhatsApp' }).getAttribute('href'),
  ).toContain('wa.me/573001234567');
});

test('si la nota cambió, muestra la nueva y no la pisa', async () => {
  api(FICHA, { [`PUT ${RUTA}/nota`]: [409, { codigo: 'nota_cambio' }] });
  abrir();

  fireEvent.click(await screen.findByRole('button', { name: 'Editar nota' }));
  const hoja = within(screen.getByRole('dialog'));
  fireEvent.change(hoja.getByLabelText('Nota'), { target: { value: 'Otra cosa' } });
  fireEvent.click(hoja.getByRole('button', { name: 'Guardar nota' }));

  await hoja.findByText(/Alguien cambió la nota mientras escribías/);
  expect((hoja.getByLabelText('Nota') as HTMLTextAreaElement).value).toBe('Tijera arriba.');
});

test('con una cita por venir no deja anonimizar', async () => {
  const fetchFalso = api({ ...FICHA, citas: [{ ...CITA, estado: 'confirmada', por_venir: true }] });
  abrir();

  fireEvent.click(await screen.findByRole('button', { name: 'Anonimizar cliente' }));

  expect(screen.getByRole('heading', { name: 'Primero resuelve sus citas' })).toBeTruthy();
  expect(fetchFalso.mock.calls.every(([, o]) => o?.method !== 'DELETE')).toBe(true);
});

test('anonimizar pide confirmación y lo dice al terminar', async () => {
  api(FICHA, { [`DELETE ${RUTA}`]: [200, { anonimizado: true }] });
  abrir();

  fireEvent.click(await screen.findByRole('button', { name: 'Anonimizar cliente' }));
  fireEvent.click(screen.getByRole('button', { name: 'Sí, anonimizar' }));

  await screen.findByRole('heading', { name: 'Cliente anonimizado' });
});

test('las citas por venir dicen el día de la semana y la hora', async () => {
  const futura = { ...CITA, id: 'c2', fecha: '2026-12-29', estado: 'confirmada', por_venir: true };
  api({ ...FICHA, citas: [futura, CITA] });
  abrir();

  await screen.findByText('Martes 29 de diciembre, 3:00 p. m.');
  expect(screen.getByRole('link', { name: /12 de diciembre/ }).getAttribute('href')).toBe(
    '/b/el-corte/panel?fecha=2026-12-12',
  );
});

test('al guardar la nota lo avisa', async () => {
  api(FICHA, { [`PUT ${RUTA}/nota`]: [200, { ...NOTA, texto: 'Máquina 2.', autor: null }] });
  abrir();

  fireEvent.click(await screen.findByRole('button', { name: 'Editar nota' }));
  const hoja = within(screen.getByRole('dialog'));
  fireEvent.change(hoja.getByLabelText('Nota'), { target: { value: 'Máquina 2.' } });
  fireEvent.click(hoja.getByRole('button', { name: 'Guardar nota' }));

  await screen.findByText('Nota guardada');
  expect(screen.queryByRole('dialog')).toBeNull();
  expect(screen.getByText('Máquina 2.')).toBeTruthy();
});

test('editar manda los datos corregidos y lo avisa', async () => {
  const fetchFalso = api(FICHA, { [`PUT ${RUTA}`]: [200, { editado: true }] });
  abrir();

  fireEvent.click(await screen.findByRole('button', { name: 'Editar' }));
  const hoja = within(screen.getByRole('dialog'));
  expect((hoja.getByLabelText('Celular') as HTMLInputElement).value).toBe('3001234567');
  fireEvent.change(hoja.getByLabelText('Nombre'), { target: { value: 'Kamila' } });
  fireEvent.click(hoja.getByRole('button', { name: 'Guardar' }));

  await screen.findByText('Datos guardados');
  expect(screen.queryByRole('dialog')).toBeNull();
  const envio = fetchFalso.mock.calls.find(([, o]) => o?.method === 'PUT');
  expect(JSON.parse(envio![1]!.body as string)).toEqual({
    nombre: 'Kamila',
    apellido: 'Rojas',
    celular: '3001234567',
  });
});

test('un celular de otra ficha dice de quién es', async () => {
  api(FICHA, { [`PUT ${RUTA}`]: [409, { codigo: 'celular_repetido', de: 'Juan Pérez' }] });
  abrir();

  fireEvent.click(await screen.findByRole('button', { name: 'Editar' }));
  const hoja = within(screen.getByRole('dialog'));
  fireEvent.click(hoja.getByRole('button', { name: 'Guardar' }));

  await hoja.findByText('Ese celular ya es de Juan Pérez.');
});
