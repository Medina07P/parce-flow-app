import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const CORTE = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };

const cita = (id: string, hora: string, nombre: string, estado: string) => ({
  id,
  barbero_id: 'b1',
  fecha: '2026-12-26',
  hora,
  duracion_min: 30,
  nombre,
  apellido: 'Rojas',
  servicio: 'Corte',
  precio: 20000,
  nota: '',
  estado,
  celular: '573000000001',
});

function api(rol: 'dueno' | 'barbero', extra: Record<string, [number, unknown]> = {}) {
  const dueno = rol === 'dueno';
  return apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [{ ...CORTE, rol }] }],
    '/v1/barberias/1': [200, { ...CORTE, rol, estado: 'al_dia', moneda: 'COP' }],
    '/v1/barberias/1/servicios': [200, [{ id: 's1', activo: true }]],
    '/v1/barberias/1/barberos': [
      200,
      [{ id: 'b1', nombre: 'Santiago', activo: true, servicios: ['s1'], horario: [{}] }],
    ],
    '/v1/barberias/1/solicitudes': dueno ? [200, [{}, {}]] : [403, { codigo: 'sin_permiso' }],
    '/v1/barberias/1/agenda': [
      200,
      {
        fecha: '2026-12-26',
        hoy: '2026-12-26',
        ahora: '11:00',
        rol,
        permisos: { confirmar: dueno, ver_celular: dueno, agendar: dueno },
        barberos: [
          {
            id: 'b1',
            nombre: 'Santiago',
            color: 0,
            turnos: [{ desde: '09:00', hasta: '19:00' }],
            permisos: [],
          },
        ],
        citas: [
          cita('c1', '09:00', 'Camila', 'completada'),
          cita('c2', '11:30', 'Julián', 'reservada'),
        ],
        resumen: { citas: 2, por_confirmar: 1, atendidas: 1, ...(dueno && { ingresos: 20000 }) },
      },
    ],
    ...extra,
  });
}

const abrir = async (nombre: RegExp) => {
  fireEvent.click(await screen.findByRole('button', { name: nombre }));
  return within(screen.getByRole('dialog'));
};

test('pinta el día, el resumen, las citas, los huecos y el menú', async () => {
  api('dueno');
  montar('/b/el-corte/panel', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Hoy, 26 dic' });
  // Hoy la agenda solo cuenta; los ingresos de hoy están en «Más».
  expect(screen.getByText('2 citas · 1 por confirmar')).toBeTruthy();
  expect(screen.getByText('parce-flow')).toBeTruthy();
  expect(document.querySelector('[data-sin-marca]')).toBeNull();
  expect(screen.queryByText(/20\.000 en ingresos/)).toBeNull();
  expect(screen.getByRole('button', { name: /Julián Rojas/ }).textContent).toContain(
    'Por confirmar',
  );
  expect(screen.getByText('9:30 a. m. a 11:30 a. m.')).toBeTruthy();
  const menu = within(screen.getByRole('navigation', { name: 'Panel' }));
  expect(menu.getByRole('link', { name: /Agenda/ }).getAttribute('aria-current')).toBe('page');
  await waitFor(() =>
    expect(menu.getByRole('link', { name: /Solicitudes/ }).textContent).toContain('2'),
  );
});

test('el barbero sin permiso no ve ingresos, solicitudes ni acciones antes de la hora', async () => {
  api('barbero');
  montar('/b/el-corte/panel', authFalsa(ANA));

  const hoja = await abrir(/Julián Rojas/);
  expect(screen.queryByText('Ingresos')).toBeNull();
  expect(screen.queryByRole('link', { name: /Solicitudes/ })).toBeNull();
  expect(hoja.queryByRole('button', { name: 'Confirmar' })).toBeNull();
  expect(hoja.getByText('La asistencia se marca desde las 11:30 a. m.')).toBeTruthy();
});

test('confirmar envía el estado visto y la clave, y avisa', async () => {
  const fetchFalso = api('dueno', {
    'POST /v1/barberias/1/citas/c2/estado': [200, cita('c2', '11:30', 'Julián', 'confirmada')],
  });
  montar('/b/el-corte/panel', authFalsa(ANA));

  const hoja = await abrir(/Julián Rojas/);
  fireEvent.click(hoja.getByRole('button', { name: 'Confirmar' }));

  await screen.findByText('Cita confirmada');
  const [, opciones] = fetchFalso.mock.calls.find(([, o]) => o?.method === 'POST')!;
  expect(JSON.parse(opciones!.body as string)).toEqual({
    estado: 'confirmada',
    estado_visto: 'reservada',
  });
  expect((opciones!.headers as Record<string, string>)['Idempotency-Key']).toMatch(
    /^[0-9a-f-]{36}$/,
  );
  expect(screen.queryByRole('dialog')).toBeNull();
});

test('cancelar pide confirmación antes de enviar', async () => {
  const fetchFalso = api('dueno', {
    'POST /v1/barberias/1/citas/c2/estado': [200, cita('c2', '11:30', 'Julián', 'cancelada')],
  });
  montar('/b/el-corte/panel', authFalsa(ANA));

  fireEvent.click((await abrir(/Julián Rojas/)).getByRole('button', { name: 'Cancelar la cita' }));
  const hoja = within(screen.getByRole('dialog'));
  expect(hoja.getByRole('heading', { name: '¿Cancelar la cita de Julián?' })).toBeTruthy();
  expect(fetchFalso.mock.calls.every(([, o]) => o?.method !== 'POST')).toBe(true);
  fireEvent.click(hoja.getByRole('button', { name: 'Sí, cancelar la cita' }));

  await screen.findByText('Cita cancelada');
});

test('si la cita ya cambió, lo dice y vuelve a pedir el día', async () => {
  const fetchFalso = api('dueno', {
    'POST /v1/barberias/1/citas/c2/estado': [409, { codigo: 'cita_cambio' }],
  });
  montar('/b/el-corte/panel', authFalsa(ANA));

  fireEvent.click((await abrir(/Julián Rojas/)).getByRole('button', { name: 'Confirmar' }));

  expect((await screen.findByRole('alert')).textContent).toContain('Esta cita ya cambió');
  await waitFor(() =>
    expect(
      fetchFalso.mock.calls.filter(([url]) => url === '/v1/barberias/1/agenda').length,
    ).toBeGreaterThan(2),
  );
});

test('las flechas piden el día siguiente', async () => {
  const fetchFalso = api('dueno', {
    '/v1/barberias/1/agenda?fecha=2026-12-27': [
      200,
      {
        fecha: '2026-12-27',
        hoy: '2026-12-26',
        ahora: '11:00',
        rol: 'dueno',
        permisos: { confirmar: true, ver_celular: true, agendar: true },
        barberos: [],
        citas: [],
        resumen: { citas: 0, por_confirmar: 0, atendidas: 0, ingresos: 0 },
      },
    ],
  });
  montar('/b/el-corte/panel', authFalsa(ANA));

  fireEvent.click(await screen.findByRole('button', { name: 'Día siguiente' }));

  await waitFor(() =>
    expect(fetchFalso).toHaveBeenCalledWith(
      '/v1/barberias/1/agenda?fecha=2026-12-27',
      expect.anything(),
    ),
  );
  expect(screen.getByRole('button', { name: 'Volver a hoy' })).toBeTruthy();
});

test('un día sin citas ofrece copiar el enlace de reservas', async () => {
  api('dueno', {
    '/v1/barberias/1/agenda': [
      200,
      {
        fecha: '2026-12-26',
        hoy: '2026-12-26',
        ahora: '11:00',
        rol: 'dueno',
        permisos: { confirmar: true, ver_celular: true, agendar: true },
        barberos: [],
        citas: [],
        resumen: { citas: 0, por_confirmar: 0, atendidas: 0, ingresos: 0 },
      },
    ],
  });
  montar('/b/el-corte/panel', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Sin citas este día' });
  expect(screen.getByRole('button', { name: 'Copiar enlace de reservas' })).toBeTruthy();
});

test('la hoja ofrece escribir al cliente por WhatsApp', async () => {
  api('dueno');
  montar('/b/el-corte/panel', authFalsa(ANA));

  const hoja = await abrir(/Julián Rojas/);
  const enlace = hoja.getByRole('link', { name: 'Escribir para confirmar por WhatsApp' });
  expect(enlace.getAttribute('href')).toContain('https://wa.me/573000000001?text=');
});

test('al llegar desde la ficha de un cliente abre esa cita', async () => {
  api('dueno');
  montar({ pathname: '/b/el-corte/panel', state: { cita: 'c2', barbero: 'b1' } }, authFalsa(ANA));

  expect(await screen.findByRole('dialog', { name: 'Cita de Julián Rojas' })).toBeTruthy();
});

test('la hoja muestra los gustos del cliente y deja editarlos ahí mismo', async () => {
  api('barbero', {
    '/v1/barberias/1/citas/c2/nota': [
      200,
      { con_ficha: true, texto: 'Máquina 2 a los lados.', autor: null, cambiada: '2026-12-12' },
    ],
  });
  montar('/b/el-corte/panel', authFalsa(ANA));

  const hoja = await abrir(/Julián Rojas/);
  await hoja.findByText('Máquina 2 a los lados.');
  fireEvent.click(hoja.getByRole('button', { name: 'Editar nota' }));

  expect(screen.getAllByRole('dialog')).toHaveLength(1);
  expect((hoja.getByLabelText('Nota') as HTMLTextAreaElement).value).toBe('Máquina 2 a los lados.');
});

test('una cita sin ficha no ofrece anotar gustos', async () => {
  const fetchFalso = api('dueno', {
    '/v1/barberias/1/citas/c2/nota': [200, { con_ficha: false, texto: '' }],
  });
  montar('/b/el-corte/panel', authFalsa(ANA));

  const hoja = await abrir(/Julián Rojas/);
  await waitFor(() =>
    expect(fetchFalso).toHaveBeenCalledWith('/v1/barberias/1/citas/c2/nota', expect.anything()),
  );

  expect(hoja.queryByRole('heading', { name: 'Gustos' })).toBeNull();
});

test('la semana de la fecha se abre con un toque', async () => {
  const fetchFalso = api('dueno');
  montar('/b/el-corte/panel', authFalsa(ANA));

  // El 26 de diciembre de 2026 es sábado: la semana va del lunes 21 al domingo 27.
  const semana = within(await screen.findByRole('group', { name: 'Semana' }));
  expect(semana.getAllByRole('button')).toHaveLength(7);
  expect(semana.getByRole('button', { name: 'sáb 26' }).getAttribute('aria-pressed')).toBe('true');
  fireEvent.click(semana.getByRole('button', { name: 'lun 21' }));

  await waitFor(() =>
    expect(fetchFalso).toHaveBeenCalledWith(
      '/v1/barberias/1/agenda?fecha=2026-12-21',
      expect.anything(),
    ),
  );
});

test('en otro día el dueño ve los ingresos de ese día', async () => {
  api('dueno', {
    '/v1/barberias/1/agenda?fecha=2026-12-25': [
      200,
      {
        fecha: '2026-12-25',
        hoy: '2026-12-26',
        ahora: '11:00',
        rol: 'dueno',
        permisos: { confirmar: true, ver_celular: true, agendar: true },
        barberos: [],
        citas: [],
        resumen: { citas: 3, por_confirmar: 0, atendidas: 3, ingresos: 90000 },
      },
    ],
  });
  montar('/b/el-corte/panel?fecha=2026-12-25', authFalsa(ANA));

  expect(await screen.findByText(/3 citas · 0 por confirmar · .*90\.000 en ingresos/)).toBeTruthy();
});

const atendida = (cambio: object) => ({
  '/v1/barberias/1/agenda': [
    200,
    {
      fecha: '2026-12-26',
      hoy: '2026-12-26',
      ahora: '11:00',
      rol: 'dueno',
      permisos: { confirmar: true, ver_celular: true, agendar: true },
      barberos: [{ id: 'b1', nombre: 'Santiago', color: 0, turnos: [], permisos: [] }],
      citas: [{ ...cita('c1', '09:00', 'Camila', 'completada'), ...cambio }],
      resumen: { citas: 1, por_confirmar: 0, atendidas: 1 },
    },
  ] as [number, unknown],
});

test.each([
  ['con celular pide la calificación', { codigo: 'abc' }, 'link', 'Pedir calificación'],
  [
    'sin celular copia el enlace',
    { codigo: 'abc', celular: undefined },
    'button',
    'Copiar enlace para calificar',
  ],
] as const)('una atendida %s', async (_, cambio, rol, nombre) => {
  api('dueno', atendida(cambio));
  montar('/b/el-corte/panel', authFalsa(ANA));

  const hoja = await abrir(/Camila/);
  hoja.getByRole(rol, { name: nombre });
});

test('una atendida ya calificada muestra sus estrellas', async () => {
  api('dueno', atendida({ estrellas: 4 }));
  montar('/b/el-corte/panel', authFalsa(ANA));

  const hoja = await abrir(/Camila/);
  hoja.getByRole('img', { name: '4 de 5 estrellas' });
  expect(hoja.queryByRole('link', { name: 'Pedir calificación' })).toBeNull();
});

const conCaja = (caja: boolean) =>
  api('dueno', {
    '/v1/barberias/1/agenda': [
      200,
      {
        fecha: '2026-12-26',
        hoy: '2026-12-26',
        ahora: '12:00',
        rol: 'dueno',
        caja,
        permisos: { confirmar: true, ver_celular: true, agendar: true },
        barberos: [{ id: 'b1', nombre: 'Santiago', color: 0, turnos: [], permisos: [] }],
        citas: [
          {
            ...cita('c2', '11:30', 'Julián', caja ? 'completada' : 'confirmada'),
            en_caja: caja,
          },
        ],
        resumen: { citas: 1, por_confirmar: 0, atendidas: 0, ingresos: 0 },
      },
    ],
    'PUT /v1/barberias/1/citas/c2/pago': [200, cita('c2', '11:30', 'Julián', 'completada')],
    'POST /v1/barberias/1/citas/c2/estado': [200, cita('c2', '11:30', 'Julián', 'completada')],
  });

test('con la caja encendida se anota cómo pagó', async () => {
  const fetchFalso = conCaja(true);
  montar('/b/el-corte/panel', authFalsa(ANA));

  const hoja = await abrir(/Julián Rojas/);
  expect(hoja.getByText('¿Cómo pagó?')).toBeTruthy();
  fireEvent.click(hoja.getByRole('button', { name: 'Nequi' }));

  await screen.findByText('Pago en Nequi anotado.');
  const [, opciones] = fetchFalso.mock.calls.find(([, o]) => o?.method === 'PUT')!;
  expect(JSON.parse(opciones!.body as string)).toEqual({ medio: 'nequi' });
});

test('con la caja apagada, atender cierra la hoja como siempre', async () => {
  conCaja(false);
  montar('/b/el-corte/panel', authFalsa(ANA));

  const hoja = await abrir(/Julián Rojas/);
  expect(hoja.queryByText('¿Cómo pagó?')).toBeNull();
  fireEvent.click(hoja.getByRole('button', { name: 'Atendida' }));

  await screen.findByText('Marcada como atendida');
  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
});

test('al apagar la caja no se pregunta el pago ni en las citas que ya entraron', async () => {
  api('dueno', {
    '/v1/barberias/1/agenda': [
      200,
      {
        fecha: '2026-12-26',
        hoy: '2026-12-26',
        ahora: '12:00',
        rol: 'dueno',
        caja: false,
        permisos: { confirmar: true, ver_celular: true, agendar: true },
        barberos: [{ id: 'b1', nombre: 'Santiago', color: 0, turnos: [], permisos: [] }],
        citas: [{ ...cita('c2', '11:30', 'Julián', 'completada'), en_caja: true }],
        resumen: { citas: 1, por_confirmar: 0, atendidas: 1, ingresos: 0 },
      },
    ],
  });
  montar('/b/el-corte/panel', authFalsa(ANA));

  const hoja = await abrir(/Julián Rojas/);
  expect(hoja.queryByText('¿Cómo pagó?')).toBeNull();
});

const ESPERA = [
  { id: 'e1', nombre: 'Laura', celular: '+573000000009', servicio: 'Corte', barbero: null },
  { id: 'e2', nombre: 'Pedro', celular: null, servicio: 'Barba', barbero: 'Santiago' },
];

test('muestra quién espera ese día, con WhatsApp solo si hay celular', async () => {
  api('dueno', { '/v1/barberias/1/espera?fecha=2026-12-26': [200, ESPERA] });
  montar('/b/el-corte/panel', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'En espera (2)' });
  const enlaces = screen.getAllByRole('link', { name: 'WhatsApp' });
  expect(enlaces).toHaveLength(1);
  expect(enlaces[0].getAttribute('href')).toContain('https://wa.me/573000000009?text=');
});

test('quitar saca a la persona de la lista', async () => {
  const fetchFalso = api('dueno', {
    '/v1/barberias/1/espera?fecha=2026-12-26': [200, ESPERA],
    'DELETE /v1/barberias/1/espera/e1': [200, { quitada: true }],
  });
  montar('/b/el-corte/panel', authFalsa(ANA));

  fireEvent.click(await screen.findByRole('button', { name: 'Quitar a Laura de la espera' }));
  await screen.findByText('Quitado de la lista');
  expect(fetchFalso.mock.calls.some(([, o]) => o?.method === 'DELETE')).toBe(true);
});
