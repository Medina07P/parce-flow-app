import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const CORTE = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const HOY = '2026-12-26';

function api(
  rol: 'dueno' | 'barbero' = 'dueno',
  extra: Record<string, [number, unknown]> = {},
  agendar = true,
) {
  const dueno = rol === 'dueno';
  const agenda = {
    fecha: HOY,
    hoy: HOY,
    ahora: '11:02',
    rol,
    permisos: { confirmar: dueno, ver_celular: dueno, agendar },
    barberos: [
      {
        id: 'b1',
        nombre: 'Santiago',
        color: 0,
        turnos: [
          { desde: '09:00', hasta: '13:00' },
          { desde: '14:00', hasta: '19:00' },
        ],
        descanso: { desde: '13:00', hasta: '14:00' },
        permisos: [],
      },
    ],
    citas: [
      {
        id: 'c1',
        barbero_id: 'b1',
        servicio_id: 's1',
        fecha: HOY,
        hora: '15:00',
        duracion_min: 30,
        nombre: 'Camila',
        apellido: 'Rojas',
        servicio: 'Corte',
        precio: 20000,
        nota: '',
        estado: 'confirmada',
      },
    ],
    resumen: { citas: 1, por_confirmar: 0, atendidas: 0 },
  };
  return apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [{ ...CORTE, rol }] }],
    '/v1/barberias/1': [200, { ...CORTE, rol, estado: 'al_dia', moneda: 'COP' }],
    '/v1/barberias/1/servicios': [
      200,
      [
        { id: 's1', nombre: 'Corte', duracion_min: 30, precio: 20000, activo: true },
        { id: 's2', nombre: 'Tinte', duracion_min: 60, precio: 50000, activo: false },
      ],
    ],
    '/v1/barberias/1/barberos': [
      200,
      [{ id: 'b1', nombre: 'Santiago', color: 0, activo: true, servicios: ['s1'], horario: [{}] }],
    ],
    '/v1/barberias/1/agenda': [200, agenda],
    [`/v1/barberias/1/agenda?fecha=${HOY}`]: [200, agenda],
    ...extra,
  });
}

type Falsa = ReturnType<typeof api>;

const enviados = (falsa: Falsa) =>
  falsa.mock.calls
    .filter(([, o]) => o?.method === 'POST')
    .map(([url, o]) => ({
      url,
      cuerpo: JSON.parse(o!.body as string) as Record<string, unknown>,
      clave: (o!.headers as Record<string, string>)['Idempotency-Key'],
    }));

const NUEVA = `/b/el-corte/citas/nueva?fecha=${HOY}`;
const abrir = (ruta = NUEVA) => montar(ruta, authFalsa(ANA));
const tocar = (nombre: string | RegExp) =>
  fireEvent.click(screen.getByRole('radio', { name: nombre }));
const escribir = (etiqueta: string | RegExp, value: string) =>
  fireEvent.change(screen.getByLabelText(etiqueta), { target: { value } });
const guardar = (nombre = 'Agendar cita') =>
  fireEvent.click(screen.getByRole('button', { name: nombre }));

/** Servicio, barbero, una hora libre y el nombre. */
async function llenar(hora = '2:00 p. m.') {
  await screen.findByRole('heading', { name: 'Nueva cita' });
  tocar(/Corte/);
  tocar('Santiago');
  fireEvent.click(await screen.findByRole('button', { name: hora }));
  escribir('Nombre', 'Andrea');
}

test('solo ofrece servicios activos y pide elegir antes de sugerir horas', async () => {
  api();
  abrir();

  await screen.findByRole('heading', { name: 'Nueva cita' });
  expect(screen.getByRole('radio', { name: /Corte.*30 min/ })).toBeTruthy();
  expect(screen.queryByRole('radio', { name: /Tinte/ })).toBeNull();
  expect(
    screen.getByText('Elige el servicio y el barbero para ver las horas libres.'),
  ).toBeTruthy();
  expect(screen.queryByRole('navigation', { name: 'Panel' })).toBeNull();
});

test('envía lo escrito con una clave y vuelve a la agenda con el aviso', async () => {
  const falsa = api('dueno', { 'POST /v1/barberias/1/citas': [200, {}] });
  abrir();
  await llenar();
  escribir(/Nota/, 'Degradado');
  guardar();

  await screen.findByText('Cita agendada');
  const [envio] = enviados(falsa);
  expect(envio.url).toBe('/v1/barberias/1/citas');
  expect(envio.cuerpo).toEqual({
    barbero_id: 'b1',
    servicio_id: 's1',
    fecha: HOY,
    hora: '14:00',
    fuera_de_horario: false,
    nombre: 'Andrea',
    apellido: '',
    celular: '',
    autoriza: false,
    nota: 'Degradado',
  });
  expect(envio.clave).toMatch(/^[0-9a-f-]{36}$/);
});

test('reintentar repite la clave y cambiar la hora no', async () => {
  const falsa = api('dueno', {
    'POST /v1/barberias/1/citas': [503, { codigo: 'no_disponible' }],
  });
  abrir();
  await llenar();

  for (const intento of [1, 2]) {
    guardar();
    await waitFor(() => expect(enviados(falsa)).toHaveLength(intento));
    await screen.findByRole('button', { name: 'Agendar cita' });
  }
  fireEvent.click(screen.getByRole('button', { name: '2:30 p. m.' }));
  guardar();
  await waitFor(() => expect(enviados(falsa)).toHaveLength(3));

  const [primera, segunda, tercera] = enviados(falsa).map((e) => e.clave);
  expect(segunda).toBe(primera);
  expect(tercera).not.toBe(primera);
});

test('dice qué falta sin enviar, y el celular pide autorización', async () => {
  const falsa = api('dueno', { 'POST /v1/barberias/1/citas': [200, {}] });
  abrir();
  await screen.findByRole('heading', { name: 'Nueva cita' });
  guardar();
  for (const texto of [
    'Elige un servicio.',
    'Elige quién atiende.',
    'Elige una hora.',
    'Escribe el nombre.',
  ]) {
    expect(screen.getByText(texto)).toBeTruthy();
  }

  await llenar();
  escribir(/Celular/, '123');
  guardar();
  expect(screen.getByText('El celular tiene 10 dígitos y empieza por 3.')).toBeTruthy();
  escribir(/Celular/, '300 123 4567');
  guardar();
  expect(screen.getByText('Marca la autorización o borra el celular.')).toBeTruthy();
  expect(enviados(falsa)).toHaveLength(0);

  fireEvent.click(screen.getByRole('checkbox', { name: 'El cliente autoriza guardar sus datos' }));
  guardar();
  await waitFor(() => expect(enviados(falsa)).toHaveLength(1));
  expect(enviados(falsa)[0].cuerpo).toMatchObject({ celular: '300 123 4567', autoriza: true });
});

test('fuera del horario se puede agendar de todas formas', async () => {
  const falsa = api('dueno', { 'POST /v1/barberias/1/citas': [200, {}] });
  abrir();
  await llenar();
  escribir('Otra hora', '13:15');

  expect(
    screen.getAllByText('Cae en el descanso de Santiago, 1:00 p. m. a 2:00 p. m.'),
  ).not.toEqual([]);
  guardar('Agendar de todas formas');

  await waitFor(() => expect(enviados(falsa)).toHaveLength(1));
  expect(enviados(falsa)[0].cuerpo).toMatchObject({ hora: '13:15', fuera_de_horario: true });
});

test('un cruce no deja guardar', async () => {
  const falsa = api();
  abrir();
  await llenar();
  escribir('Otra hora', '15:15');
  guardar();

  expect(screen.getByRole('alert').textContent).toContain(
    'Se cruza con Camila, 3:00 p. m. a 3:30 p. m.',
  );
  expect(enviados(falsa)).toHaveLength(0);
});

test('si toman la hora al guardar, lo dice y vuelve a pedir el día', async () => {
  const falsa = api('dueno', {
    'POST /v1/barberias/1/citas': [409, { codigo: 'franja_ocupada' }],
  });
  abrir();
  await llenar();
  const pedidas = () =>
    falsa.mock.calls.filter(([url]) => url === `/v1/barberias/1/agenda?fecha=${HOY}`).length;
  const antes = pedidas();
  guardar();

  await screen.findByText('Alguien acaba de tomar esa hora. Elige otra.');
  await waitFor(() => expect(pedidas()).toBeGreaterThan(antes));
  expect(screen.getByRole('button', { name: '2:00 p. m.' }).getAttribute('aria-pressed')).toBe(
    'false',
  );
});

test('«Ahora» es el múltiplo de 5 anterior', async () => {
  api();
  abrir();
  await screen.findByRole('heading', { name: 'Nueva cita' });
  tocar(/Corte/);
  tocar('Santiago');

  fireEvent.click(await screen.findByRole('button', { name: 'Ahora, 11:00 a. m.' }));
  expect((screen.getByLabelText('Otra hora') as HTMLInputElement).value).toBe('11:00');
});

test('desde un hueco llegan el barbero y la hora', async () => {
  api();
  montar('/b/el-corte/panel', authFalsa(ANA));

  fireEvent.click(
    await screen.findByRole('link', { name: 'Agendar, libre de 9:00 a. m. a 1:00 p. m.' }),
  );

  await screen.findByRole('heading', { name: 'Nueva cita' });
  expect((screen.getByRole('radio', { name: 'Santiago' }) as HTMLInputElement).checked).toBe(true);
  expect((screen.getByLabelText('Otra hora') as HTMLInputElement).value).toBe('11:00');
});

test('con permiso, el barbero agenda sin escoger barbero', async () => {
  const falsa = api('barbero', { 'POST /v1/barberias/1/citas': [200, {}] });
  abrir();
  await screen.findByRole('heading', { name: 'Nueva cita' });

  expect(screen.queryByRole('group', { name: 'Barbero' })).toBeNull();
  tocar(/Corte/);
  fireEvent.click(await screen.findByRole('button', { name: '2:00 p. m.' }));
  escribir('Nombre', 'Andrea');
  guardar();

  await waitFor(() => expect(enviados(falsa)).toHaveLength(1));
  expect(enviados(falsa)[0].cuerpo).toMatchObject({ barbero_id: 'b1' });
});

test('sin permiso no hay botón ni huecos tocables, y la ruta vuelve a la agenda', async () => {
  api('barbero', {}, false);
  montar('/b/el-corte/panel', authFalsa(ANA));

  await screen.findByRole('button', { name: /Camila Rojas/ });
  expect(screen.queryByRole('link', { name: 'Nueva cita' })).toBeNull();
  expect(screen.queryByRole('link', { name: /Agendar, libre/ })).toBeNull();

  const vista = abrir();
  await within(vista.container).findByRole('button', { name: /Camila Rojas/ });
  expect(within(vista.container).queryByRole('heading', { name: 'Nueva cita' })).toBeNull();
});
