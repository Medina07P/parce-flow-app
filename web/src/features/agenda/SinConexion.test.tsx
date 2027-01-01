import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';
import { encolar, leerCola } from '../../sinConexion/cola';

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

function api(extra: Record<string, [number, unknown]> = {}) {
  return apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [CORTE] }],
    '/v1/barberias/1': [200, { ...CORTE, estado: 'al_dia', moneda: 'COP' }],
    '/v1/barberias/1/servicios': [200, [{ id: 's1', activo: true }]],
    '/v1/barberias/1/barberos': [
      200,
      [{ id: 'b1', nombre: 'Santiago', activo: true, servicios: ['s1'], horario: [{}] }],
    ],
    '/v1/barberias/1/solicitudes': [200, []],
    '/v1/barberias/1/agenda': [
      200,
      {
        fecha: '2026-12-26',
        hoy: '2026-12-26',
        ahora: '11:00',
        rol: 'dueno',
        permisos: { confirmar: true, ver_celular: true, agendar: true },
        barberos: [
          {
            id: 'b1',
            nombre: 'Santiago',
            color: 0,
            turnos: [{ desde: '09:00', hasta: '19:00' }],
            permisos: [],
          },
        ],
        citas: [cita('c2', '10:30', 'Julián', 'confirmada')],
        resumen: { citas: 1, por_confirmar: 0, atendidas: 0, ingresos: 0 },
      },
    ],
    ...extra,
  });
}

// La API falsa responde con el 26 de diciembre: el celular tiene que estar en ese día,
// o la copia se daría por vieja.
beforeEach(() => {
  vi.useFakeTimers({ toFake: ['Date'] });
  vi.setSystemTime(new Date(2026, 11, 26, 11, 0));
});
afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

const sinRed = () => {
  throw new TypeError('sin red');
};

test('sin red, «Atendida» queda por subir y sube al volver', async () => {
  const fetchFalso = api();
  montar('/b/el-corte/panel', authFalsa(ANA));
  const boton = await screen.findByRole('button', { name: /Julián Rojas/ });

  const conRed = fetchFalso.getMockImplementation()!;
  fetchFalso.mockImplementation(async () => sinRed());
  vi.spyOn(navigator, 'onLine', 'get').mockReturnValue(false);
  fireEvent.click(boton);
  fireEvent.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Atendida' }));

  await screen.findByText('Guardado en el celular. Falta subirlo.');
  expect(screen.getByRole('button', { name: /Julián Rojas/ }).textContent).toContain('Por subir');
  expect(leerCola()).toHaveLength(1);

  fetchFalso.mockImplementation(async (url, opciones) =>
    url === '/v1/barberias/1/citas/c2/estado'
      ? new Response(JSON.stringify(cita('c2', '10:30', 'Julián', 'completada')))
      : conRed(url, opciones),
  );
  vi.spyOn(navigator, 'onLine', 'get').mockReturnValue(true);
  fireEvent(window, new Event('online'));
  await waitFor(() => expect(leerCola()).toEqual([]));
});

const CON_CATALOGO: Record<string, [number, unknown]> = {
  '/v1/barberias/1/servicios': [
    200,
    [{ id: 's1', nombre: 'Corte', activo: true, duracion_min: 30, precio: 20000 }],
  ],
  '/v1/barberias/1/barberos': [
    200,
    [{ id: 'b1', nombre: 'Santiago', activo: true, color: 0, servicios: ['s1'], horario: [{}] }],
  ],
};

test('sin red, una cita nueva queda por subir en la agenda', async () => {
  const fetchFalso = api(CON_CATALOGO);
  montar('/b/el-corte/citas/nueva?barbero=b1&hora=14:00', authFalsa(ANA));
  fireEvent.click(await screen.findByRole('checkbox', { name: /Corte/ }));
  fireEvent.change(screen.getByLabelText('Nombre'), { target: { value: 'Pedro' } });
  fireEvent.change(screen.getByLabelText(/^Celular/), { target: { value: '300 111 2233' } });
  fireEvent.click(screen.getByLabelText('El cliente autoriza guardar sus datos'));
  fetchFalso.mockImplementation(async () => sinRed());
  fireEvent.click(screen.getByRole('button', { name: 'Agendar cita' }));

  await screen.findByText('Guardada en el celular. Falta subirla.');
  const [p] = leerCola();
  expect(p.cita).toMatchObject({ nombre: 'Pedro', celular: '+573001112233', hora: '14:00' });
  expect((await screen.findByRole('button', { name: /Pedro/ })).textContent).toContain('Por subir');
});

test('lo que el servidor rechazó se muestra y se puede reintentar o descartar', async () => {
  encolar({
    tipo: 'crear',
    clave: 'k1',
    barberia: '1',
    cuerpo: {} as never,
    cita: { ...cita('local:k1', '14:00', 'Pedro', 'confirmada'), apellido: '' } as never,
    rechazo: { codigo: 'franja_ocupada' },
  });
  api();
  montar('/b/el-corte/panel', authFalsa(ANA));

  await screen.findByText('Esa hora ya la tomaron.');
  // Sin apellido no queda un espacio antes de la coma.
  expect(screen.getByRole('alert').textContent).not.toContain(' ,');
  expect(screen.getByRole('link', { name: 'Elegir otra hora' }).getAttribute('href')).toBe(
    '/b/el-corte/citas/nueva?pendiente=k1&fecha=2026-12-26',
  );
  fireEvent.click(screen.getByRole('button', { name: 'Descartar' }));
  fireEvent.click(screen.getByRole('button', { name: 'Sí, descartar' }));
  expect(leerCola()).toEqual([]);
});

test('al abrir la agenda se guardan los siete días siguientes', async () => {
  const fetchFalso = api();
  montar('/b/el-corte/panel', authFalsa(ANA));
  await waitFor(() => {
    const fechas = fetchFalso.mock.calls.map(([url]) => url).filter((u) => u.includes('?fecha='));
    expect(new Set(fechas).size).toBe(8);
  });
});

test('sin red y sin copia de ese día, se puede volver a hoy', async () => {
  const fetchFalso = api();
  montar('/b/el-corte/panel', authFalsa(ANA));
  await screen.findByRole('button', { name: /Julián Rojas/ });
  fetchFalso.mockImplementation(async () => sinRed());
  vi.spyOn(navigator, 'onLine', 'get').mockReturnValue(false);
  fireEvent(window, new Event('offline'));
  expect(screen.getByText(/las citas nuevas y la asistencia suben/)).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Día siguiente' }));
  await screen.findByText('Revisa tu internet y vuelve a intentarlo.');
  fireEvent.click(screen.getByRole('button', { name: 'Volver a hoy' }));
  await screen.findByRole('button', { name: /Julián Rojas/ });
});

test('salir con cambios pendientes avisa y, al confirmar, borra lo guardado', async () => {
  encolar({
    tipo: 'estado',
    clave: 'k1',
    barberia: '1',
    cita: cita('c2', '10:30', 'Julián', 'confirmada') as never,
    hacia: 'completada',
  });
  const auth = authFalsa(ANA);
  api();
  montar('/b/el-corte/mas', auth);
  fireEvent.click(await screen.findByRole('button', { name: 'Salir' }));
  expect(screen.getByText(/se pierde 1 cambio/)).toBeTruthy();
  expect(auth.salir).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole('button', { name: 'Salir y perderlo' }));
  await waitFor(() => expect(auth.salir).toHaveBeenCalled());
  expect(leerCola()).toEqual([]);
});

test('sin red, la hora avanza y la cita que ya empezó se puede marcar', async () => {
  const fetchFalso = api();
  montar('/b/el-corte/panel', authFalsa(ANA));
  await screen.findByRole('button', { name: /Julián Rojas/ });
  // La agenda se cargó a las 11:00; una hora después ya no hay señal.
  fetchFalso.mockImplementation(async () => sinRed());
  vi.setSystemTime(new Date(2026, 11, 26, 12, 0));
  fireEvent.click(screen.getByRole('button', { name: /Julián Rojas/ }));
  await screen.findByText('12:00 p. m.');
});

test('al volver la señal se vuelve a escuchar y se quita el aviso', async () => {
  const fetchFalso = api({ '/v1/barberias/1/senal': [200, { senal: '' }] });
  const conRed = fetchFalso.getMockImplementation()!;
  fetchFalso.mockImplementation(async (url, opciones) =>
    url === '/v1/barberias/1/senal' ? sinRed() : conRed(url, opciones),
  );
  montar('/b/el-corte/panel', authFalsa(ANA));
  await screen.findByText('No se está actualizando sola.');

  fetchFalso.mockImplementation(conRed);
  fireEvent(window, new Event('online'));
  await waitFor(() => expect(screen.queryByText('No se está actualizando sola.')).toBeNull());
});
