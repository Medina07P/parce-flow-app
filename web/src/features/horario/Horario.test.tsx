import { fireEvent, screen, within } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const BARBERIA = {
  id: '1',
  slug: 'el-corte',
  nombre: 'El Corte',
  rol: 'dueno',
};
const LUNES = {
  dia: 0,
  entrada: '09:00',
  salida: '19:00',
  descanso_desde: '13:00',
  descanso_hasta: '14:00',
};
const SABADO = { dia: 5, entrada: '08:00', salida: '18:00' };
const SANTI = {
  id: 'b1',
  nombre: 'Santiago',
  color: 0,
  descripcion: '',
  foto: null,
  activo: true,
  servicios: [],
  acceso: null,
  es_mio: false,
  horario: [LUNES, SABADO] as object[],
};
const MATEO = { ...SANTI, id: 'b2', nombre: 'Mateo', horario: [] };
const BARBEROS = '/v1/barberias/1/barberos';
const HORARIO = `PUT ${BARBEROS}/b1/horario`;

function api(respuestas: Parameters<typeof apiFalsa>[0] = {}, rol = 'dueno') {
  return apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [BARBERIA] }],
    '/v1/barberias/1': [200, { ...BARBERIA, rol, estado: 'al_dia', moneda: 'COP' }],
    '/v1/barberias/1/servicios': [200, [{ id: 's1', activo: true }]],
    '/v1/barberias/1/permisos': [200, []],
    [BARBEROS]: [200, [SANTI]],
    [HORARIO]: [200, SANTI],
    ...respuestas,
  });
}

const escribir = (etiqueta: string, valor: string) =>
  fireEvent.change(screen.getByLabelText(etiqueta), {
    target: { value: valor },
  });
const pulsar = (nombre: string | RegExp) =>
  fireEvent.click(screen.getByRole('button', { name: nombre }));
const enviado = (falsa: ReturnType<typeof apiFalsa>) =>
  JSON.parse(falsa.mock.calls.find(([, o]) => o?.method === 'PUT')![1]!.body as string) as {
    jornadas: { dia: number }[];
  };

test('la semana muestra cada turno, el descanso y los días libres', async () => {
  api();
  montar('/b/el-corte/barberos/b1/horario', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Horario de Santiago' });
  const lunes = screen.getByRole('link', { name: /Lunes/ });
  expect(lunes.getAttribute('href')).toBe('/b/el-corte/barberos/b1/horario/0');
  expect(within(lunes).getByText('9:00 a. m. a 7:00 p. m.')).toBeTruthy();
  expect(within(lunes).getByText('Descanso de 1:00 p. m. a 2:00 p. m.')).toBeTruthy();
  expect(within(screen.getByRole('link', { name: /Domingo/ })).getByText('Libre')).toBeTruthy();
});

test('sin horario, un botón llena de lunes a sábado', async () => {
  const falsa = api({ [BARBEROS]: [200, [{ ...SANTI, horario: [] }]] });
  montar('/b/el-corte/barberos/b1/horario', authFalsa(ANA));

  await screen.findByText('Sin horario, Santiago no recibe reservas.');
  pulsar('Lunes a sábado, 9 a. m. a 7 p. m.');

  await screen.findByText('Horario guardado.');
  expect(enviado(falsa).jornadas).toEqual(
    [0, 1, 2, 3, 4, 5].map((dia) => ({
      dia,
      entrada: '09:00',
      salida: '19:00',
    })),
  );
});

test('guardar un día conserva los demás y copia a los marcados', async () => {
  const falsa = api();
  montar('/b/el-corte/barberos/b1/horario/0', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Lunes' });
  escribir('Salida', '20:00');
  fireEvent.click(screen.getByRole('checkbox', { name: 'Martes' }));
  pulsar('Guardar día');

  await screen.findByText('Horario guardado.');
  const lunes = { ...LUNES, salida: '20:00' };
  expect(enviado(falsa).jornadas).toEqual([lunes, { ...lunes, dia: 1 }, SABADO]);
});

test('apagar «Trabaja este día» lo quita de la semana', async () => {
  const falsa = api();
  montar('/b/el-corte/barberos/b1/horario/5', authFalsa(ANA));

  fireEvent.click(await screen.findByRole('switch', { name: /Trabaja este día/ }));
  expect(screen.queryByLabelText('Entrada')).toBeNull();
  pulsar('Guardar día');

  await screen.findByText('Horario guardado.');
  expect(enviado(falsa).jornadas).toEqual([LUNES]);
});

test('una salida antes de la entrada no se envía', async () => {
  const falsa = api();
  montar('/b/el-corte/barberos/b1/horario/0', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Lunes' });
  escribir('Salida', '08:00');
  pulsar('Guardar día');

  expect(screen.getByRole('alert').textContent).toBe('La salida debe ser después de la entrada.');
  expect(falsa.mock.calls.some(([, o]) => o?.method === 'PUT')).toBe(false);
});

test('si el servidor rechaza, se ve por qué y no se pierde lo escrito', async () => {
  api({ [HORARIO]: [422, { codigo: 'dato_no_valido', campo: 'horario' }] });
  montar('/b/el-corte/barberos/b1/horario/0', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Lunes' });
  escribir('Salida', '21:00');
  pulsar('Guardar día');

  expect((await screen.findByRole('alert')).textContent).toMatch(/Revisa las horas/);
  expect(screen.getByLabelText<HTMLInputElement>('Salida').value).toBe('21:00');
});

test('el barbero ve su horario y no lo puede cambiar', async () => {
  api({ [BARBEROS]: [200, [{ ...SANTI, es_mio: true }]] }, 'barbero');
  montar('/b/el-corte/barberos/b1/horario/0', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Mi horario' });
  expect(screen.getByText(/Lo cambia el dueño/)).toBeTruthy();
  expect(screen.queryByRole('link', { name: /Lunes/ })).toBeNull();
  expect(screen.queryByRole('button', { name: 'Guardar día' })).toBeNull();
});

test('la lista y la ficha avisan quién no tiene horario', async () => {
  api({ [BARBEROS]: [200, [SANTI, MATEO]] });
  montar('/b/el-corte/barberos', authFalsa(ANA));

  const mateo = await screen.findByRole('link', { name: /Mateo/ });
  expect(within(mateo).getByText('Sin horario')).toBeTruthy();
  fireEvent.click(mateo);
  const fila = await screen.findByRole('link', { name: /^Horario/ });
  expect(within(fila).getByText('Sin horario no recibe reservas')).toBeTruthy();
});

test('el primer uso pide los horarios que faltan', async () => {
  api({
    [BARBEROS]: [200, [SANTI, MATEO, { ...MATEO, id: 'b3', nombre: 'Andrés' }]],
  });
  montar('/b/el-corte/panel', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Falta un paso' });
  const paso = screen.getByRole('link', { name: /Pon los horarios/ });
  expect(within(paso).getByText('Faltan Mateo y Andrés')).toBeTruthy();
  expect(paso.getAttribute('href')).toBe('/b/el-corte/barberos');
});

test('el inicio del barbero muestra su turno de hoy', async () => {
  const semana = [0, 1, 2, 3, 4, 5, 6].map((dia) => ({ ...SABADO, dia }));
  api({ [BARBEROS]: [200, [{ ...SANTI, es_mio: true, horario: semana }]] }, 'barbero');
  montar('/b/el-corte/mas', authFalsa(ANA));

  expect(await screen.findByText('8:00 a. m. a 6:00 p. m.')).toBeTruthy();
  expect(screen.getByRole('link', { name: /Mi horario/ }).getAttribute('href')).toBe(
    '/b/el-corte/horario',
  );
});
