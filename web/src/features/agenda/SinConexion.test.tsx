import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';
import { leerCola } from '../../sinConexion/cola';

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
      [{ id: 'b1', nombre: 'Santiago', activo: true, horario: [{}] }],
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
