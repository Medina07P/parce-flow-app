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
    .filter(([url, o]) => o?.method === 'POST' && !url.endsWith('/inasistencias') && !url.endsWith('/buscar'))
    .map(([url, o]) => ({
      url,
      cuerpo: JSON.parse(o!.body as string) as Record<string, unknown>,
      clave: (o!.headers as Record<string, string>)['Idempotency-Key'],
    }));

const NUEVA = `/b/el-corte/citas/nueva?fecha=${HOY}`;
const abrir = (ruta = NUEVA) => montar(ruta, authFalsa(ANA));
const tocar = (nombre: string | RegExp) =>
  fireEvent.click(screen.getByRole('radio', { name: nombre }));
const marcar = (nombre: string | RegExp) =>
  fireEvent.click(screen.getByRole('checkbox', { name: nombre }));
const escribir = (etiqueta: string | RegExp, value: string) =>
  fireEvent.change(screen.getByLabelText(etiqueta), { target: { value } });
const guardar = (nombre = 'Agendar cita') =>
  fireEvent.click(screen.getByRole('button', { name: nombre }));

/** Servicio, barbero, una hora libre y el nombre. */
async function llenar(hora = '2:00 p. m.') {
  await screen.findByRole('heading', { name: 'Nueva cita' });
  marcar(/Corte/);
  tocar('Santiago');
  fireEvent.click(await screen.findByRole('button', { name: hora }));
  escribir('Nombre', 'Andrea');
}

test('solo ofrece servicios activos y pide elegir antes de sugerir horas', async () => {
  api();
  abrir();

  await screen.findByRole('heading', { name: 'Nueva cita' });
  expect(screen.getByRole('checkbox', { name: /Corte.*30 min/ })).toBeTruthy();
  expect(screen.queryByRole('checkbox', { name: /Tinte/ })).toBeNull();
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
    servicios: ['s1'],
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
  marcar(/Corte/);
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
  marcar(/Corte/);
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

const VIEJA = {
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
  celular: '573001234567',
};
const MOVER = `/b/el-corte/citas/c1?fecha=${HOY}`;

const cambios = (falsa: Falsa) =>
  falsa.mock.calls
    .filter(([, o]) => o?.method === 'PUT')
    .map(([url, o]) => ({
      url,
      cuerpo: JSON.parse(o!.body as string) as Record<string, unknown>,
      clave: (o!.headers as Record<string, string>)['Idempotency-Key'],
    }));

async function moverALasDos() {
  await screen.findByRole('heading', { name: 'Reprogramar' });
  fireEvent.click(await screen.findByRole('button', { name: '2:00 p. m.' }));
  guardar('Guardar cambio');
}

test('reprogramar llega lleno y no deja tocar los datos del cliente', async () => {
  api();
  abrir(MOVER);

  await screen.findByRole('heading', { name: 'Reprogramar' });
  expect((screen.getByRole('checkbox', { name: /Corte/ }) as HTMLInputElement).checked).toBe(true);
  expect((screen.getByRole('radio', { name: 'Santiago' }) as HTMLInputElement).checked).toBe(true);
  expect((screen.getByLabelText('Otra hora') as HTMLInputElement).value).toBe('15:00');
  // Arriba y en la boleta.
  expect(screen.getAllByText('Camila Rojas')).toHaveLength(2);
  expect(screen.queryByLabelText('Nombre')).toBeNull();
  expect(screen.queryByRole('button', { name: /Ahora/ })).toBeNull();
  // Su propia hora no cuenta como cruce.
  expect(screen.queryByRole('alert')).toBeNull();
});

test('guardar el cambio envía lo visto y ofrece avisar por WhatsApp', async () => {
  const falsa = api('dueno', {
    'PUT /v1/barberias/1/citas/c1': [200, { ...VIEJA, hora: '14:00' }],
  });
  abrir(MOVER);
  await moverALasDos();

  await screen.findByText('Cita reprogramada');
  const [envio] = cambios(falsa);
  expect(envio.cuerpo).toEqual({
    barbero_id: 'b1',
    servicios: ['s1'],
    fecha: HOY,
    hora: '14:00',
    fuera_de_horario: false,
    visto: { estado: 'confirmada', barbero_id: 'b1', fecha: HOY, hora: '15:00' },
  });
  expect(envio.clave).toMatch(/^[0-9a-f-]{36}$/);
  // La hoja se abre en un efecto: puede llegar después del aviso.
  const hoja = within(await screen.findByRole('dialog'));
  expect(hoja.getByRole('heading', { name: 'Avísale a Camila' })).toBeTruthy();
  expect(
    hoja.getByRole('link', { name: 'Avisar el cambio por WhatsApp' }).getAttribute('href'),
  ).toContain('https://wa.me/573001234567');
  fireEvent.click(hoja.getByRole('button', { name: 'Ahora no' }));
  expect(screen.queryByRole('dialog')).toBeNull();
});

test('sin celular no ofrece avisar', async () => {
  api('dueno', {
    'PUT /v1/barberias/1/citas/c1': [200, { ...VIEJA, celular: undefined }],
  });
  abrir(MOVER);
  await moverALasDos();

  await screen.findByText('Cita reprogramada');
  expect(screen.queryByRole('dialog')).toBeNull();
});

test('si la cita cambió mientras tanto, lo dice y la vuelve a cargar', async () => {
  const falsa = api('dueno', {
    'PUT /v1/barberias/1/citas/c1': [409, { codigo: 'cita_cambio' }],
  });
  abrir(MOVER);
  await screen.findByRole('heading', { name: 'Reprogramar' });
  const pedidas = () =>
    falsa.mock.calls.filter(([url]) => url === `/v1/barberias/1/agenda?fecha=${HOY}`).length;
  const antes = pedidas();
  await moverALasDos();

  await screen.findByText(
    'Esta cita cambió mientras la editabas. Así quedó; revisa y vuelve a guardar.',
  );
  await screen.findByRole('heading', { name: 'Reprogramar' });
  expect(pedidas()).toBeGreaterThan(antes);
});

test('una cita que ya no está en el día lo dice', async () => {
  api();
  abrir(`/b/el-corte/citas/otra?fecha=${HOY}`);

  await screen.findByRole('heading', { name: 'Esta cita ya cambió' });
  expect(screen.getByRole('link', { name: 'Ir a la agenda' })).toBeTruthy();
});

test('la hoja ofrece reprogramar solo con permiso y con la cita abierta', async () => {
  api();
  montar('/b/el-corte/panel', authFalsa(ANA));
  fireEvent.click(await screen.findByRole('button', { name: /Camila Rojas/ }));
  const enlace = within(screen.getByRole('dialog')).getByRole('link', { name: 'Reprogramar' });
  fireEvent.click(enlace);
  await screen.findByRole('heading', { name: 'Reprogramar' });
});

test('sin permiso la hoja no ofrece reprogramar', async () => {
  api('barbero', {}, false);
  montar('/b/el-corte/panel', authFalsa(ANA));
  fireEvent.click(await screen.findByRole('button', { name: /Camila Rojas/ }));

  expect(
    within(screen.getByRole('dialog')).queryByRole('link', { name: 'Reprogramar' }),
  ).toBeNull();
});

test('al completar el celular dice cuántas veces ha faltado', async () => {
  const falsa = api('dueno', {
    'POST /v1/barberias/1/clientes/inasistencias': [200, { inasistencias: 2 }],
  });
  abrir();
  await screen.findByRole('heading', { name: 'Nueva cita' });

  escribir(/Celular/, '300 111');
  expect(falsa.mock.calls.some(([url]) => url.endsWith('/inasistencias'))).toBe(false);
  escribir(/Celular/, '300 111 1111');
  expect(await screen.findByText('Este cliente no asistió 2 veces.')).toBeTruthy();
  escribir(/Celular/, '300 111 111');
  expect(screen.queryByText(/no asistió/)).toBeNull();
});

const DOS = {
  '/v1/barberias/1/servicios': [
    200,
    [
      { id: 's1', nombre: 'Corte', duracion_min: 30, precio: 20000, activo: true },
      { id: 's3', nombre: 'Barba', duracion_min: 15, precio: 10000, activo: true },
    ],
  ],
  '/v1/barberias/1/barberos': [
    200,
    [
      {
        id: 'b1',
        nombre: 'Santiago',
        color: 0,
        activo: true,
        servicios: ['s1', 's3'],
        horario: [{}],
      },
    ],
  ],
} as Record<string, [number, unknown]>;

test('agenda varios servicios y la boleta los suma', async () => {
  const falsa = api('dueno', { ...DOS, 'POST /v1/barberias/1/citas': [200, {}] });
  abrir();
  await screen.findByRole('heading', { name: 'Nueva cita' });
  marcar(/Corte/);
  marcar(/Barba/);
  tocar('Santiago');
  fireEvent.click(await screen.findByRole('button', { name: '2:00 p. m.' }));
  escribir(/^Nombre/, 'Andrea');
  screen.getByText(/45 min/);
  screen.getByText(/30\.000/);
  guardar();

  await screen.findByText('Cita agendada');
  expect(enviados(falsa)[0].cuerpo.servicios).toEqual(['s1', 's3']);
});

test('avisa si nadie hace los servicios juntos', async () => {
  api('dueno', {
    ...DOS,
    '/v1/barberias/1/barberos': [
      200,
      [
        { id: 'b1', nombre: 'Santiago', color: 0, activo: true, servicios: ['s1'], horario: [{}] },
        { id: 'b2', nombre: 'Mateo', color: 1, activo: true, servicios: ['s3'], horario: [{}] },
      ],
    ],
  });
  abrir();
  await screen.findByRole('heading', { name: 'Nueva cita' });
  marcar(/Corte/);
  marcar(/Barba/);
  screen.getByText('Ningún barbero hace esos servicios juntos. Agéndalos por separado.');
});

const CAMILA = { id: 'x1', nombre: 'Camila', apellido: 'Rojas', celular: '+573001112233' };
const BUSCAR = 'POST /v1/barberias/1/clientes/buscar';

test('al tocar un cliente sugerido se llenan sus datos', async () => {
  const falsa = api('dueno', {
    [BUSCAR]: [200, [CAMILA]],
    'POST /v1/barberias/1/citas': [200, {}],
  });
  abrir();
  await llenar();
  escribir('Nombre', 'cami');
  fireEvent.click(await screen.findByRole('button', { name: /Camila Rojas.*300 111 2233/ }));
  expect(screen.queryByRole('button', { name: /Camila Rojas.*300/ })).toBeNull();
  guardar();

  await screen.findByText('Cita agendada');
  expect(enviados(falsa)[0].cuerpo).toMatchObject({
    nombre: 'Camila',
    apellido: 'Rojas',
    celular: '3001112233',
    autoriza: true,
  });
});

test('cambiar el celular del cliente elegido pide autorizar de nuevo', async () => {
  api('dueno', { [BUSCAR]: [200, [CAMILA]] });
  abrir();
  await llenar();
  escribir(/^Celular/, '300');
  fireEvent.click(await screen.findByRole('button', { name: /Camila Rojas/ }));
  const autoriza = screen.getByLabelText<HTMLInputElement>('El cliente autoriza guardar sus datos');
  expect(autoriza.checked).toBe(true);
  escribir(/^Celular/, '3001112234');
  expect(autoriza.checked).toBe(false);
});

test('quien no ve celulares no busca', async () => {
  const falsa = api('barbero', { [BUSCAR]: [200, [CAMILA]] });
  abrir();
  await screen.findByRole('heading', { name: 'Nueva cita' });
  escribir('Nombre', 'cami');
  await new Promise((listo) => setTimeout(listo, 450));
  expect(falsa.mock.calls.filter(([url]) => url.endsWith('/buscar'))).toEqual([]);
});
