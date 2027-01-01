import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const LEO = { correo: 'leo@b.co', verificado: false };
const CUENTA: [number, unknown] = [200, { nombre: 'Leo Díaz', celular: '+573001234567' }];

function cita(id: string, cambios: Record<string, unknown> = {}) {
  return {
    cita: id,
    codigo: `codigo-${id}`,
    barberia: 'El Corte',
    barbero: 'Santiago',
    servicio: 'Corte',
    precio: 20000,
    moneda: 'COP',
    fecha: '2027-01-08',
    hora: '15:00',
    estado: 'confirmada',
    pasada: false,
    calificable: 'no',
    calificacion: null,
    ...cambios,
  };
}

const citas = (cambios: Record<string, unknown> = {}): [number, unknown] => [
  200,
  { proximas: [], historial: [], hay_mas: false, ...cambios },
];

describe('mi perfil', () => {
  it('sin sesión ofrece entrar, sin pedir nada', () => {
    const fetch = apiFalsa({});
    montar('/mi', authFalsa(null));
    expect(screen.getByRole('button', { name: /Continuar con Google/ })).toBeTruthy();
    expect(fetch).not.toHaveBeenCalled();
  });

  it('la primera vez pide el nombre y aceptar la política', async () => {
    const respuestas: Record<string, [number, unknown]> = {
      'GET /v1/mi/cuenta': [404, { codigo: 'no_encontrada' }],
      'PUT /v1/mi/cuenta': CUENTA,
      'GET /v1/mi/barberias': [200, []],
      'GET /v1/mi/citas?pagina=0': citas(),
    };
    const fetch = apiFalsa(respuestas);
    montar('/mi', authFalsa(LEO));
    fireEvent.change(await screen.findByLabelText('Nombre'), { target: { value: 'Leo Díaz' } });
    const acepto = screen.getByRole('checkbox', { name: /Acepto/ });
    expect((acepto as HTMLInputElement).required).toBe(true);
    fireEvent.click(acepto);
    // Ya creada, la API la devuelve.
    respuestas['GET /v1/mi/cuenta'] = CUENTA;
    fireEvent.click(screen.getByRole('button', { name: 'Crear mi perfil' }));
    expect(await screen.findByText(/Todavía no tienes citas guardadas/)).toBeTruthy();
    const envio = fetch.mock.calls.find(([, o]) => o?.method === 'PUT');
    expect(JSON.parse(String(envio?.[1]?.body))).toEqual({
      nombre: 'Leo Díaz',
      celular: '',
      acepta: true,
    });
  });

  it('muestra las próximas y el historial, cada cita con su enlace', async () => {
    apiFalsa({
      'GET /v1/mi/cuenta': CUENTA,
      'GET /v1/mi/barberias': [200, []],
      'GET /v1/mi/citas?pagina=0': citas({
        proximas: [cita('1')],
        historial: [
          cita('2', {
            estado: 'completada',
            pasada: true,
            calificable: 'disponible',
            fecha: '2026-12-20',
          }),
          cita('3', {
            estado: 'completada',
            pasada: true,
            calificable: 'hecha',
            calificacion: { estrellas: 4, comentario: '' },
          }),
        ],
      }),
    });
    montar('/mi', authFalsa(LEO));
    const proximas = await screen.findByRole('region', { name: 'Próximas' });
    expect(within(proximas).getByRole('link', { name: /Ver cita/ }).getAttribute('href')).toBe('/c#codigo-1');
    expect(within(proximas).getByText('El Corte')).toBeTruthy();
    const historial = screen.getByRole('region', { name: 'Historial' });
    expect(within(historial).getByRole('link', { name: /Calificar/ }).getAttribute('href')).toBe('/c#codigo-2');
    expect(within(historial).getByRole('img', { name: '4 de 5 estrellas' })).toBeTruthy();
  });

  it('quitar del perfil pide confirmar', async () => {
    const fetch = apiFalsa({
      'GET /v1/mi/cuenta': CUENTA,
      'GET /v1/mi/barberias': [200, []],
      'GET /v1/mi/citas?pagina=0': citas({ proximas: [cita('1')] }),
      'DELETE /v1/mi/citas/1': [204, null],
    });
    montar('/mi', authFalsa(LEO));
    fireEvent.click(await screen.findByRole('button', { name: 'Quitar del perfil' }));
    expect(fetch.mock.calls.some(([, o]) => o?.method === 'DELETE')).toBe(false);
    fireEvent.click(screen.getByRole('button', { name: 'Sí, quitarla' }));
    await waitFor(() =>
      expect(fetch).toHaveBeenCalledWith(
        '/v1/mi/citas/1',
        expect.objectContaining({ method: 'DELETE' }),
      ),
    );
  });

  it('trae más historial', async () => {
    apiFalsa({
      'GET /v1/mi/cuenta': CUENTA,
      'GET /v1/mi/barberias': [200, []],
      'GET /v1/mi/citas?pagina=0': citas({
        historial: [cita('1', { pasada: true, barbero: 'Julián' })],
        hay_mas: true,
      }),
      'GET /v1/mi/citas?pagina=1': citas({
        historial: [cita('2', { pasada: true, barbero: 'Andrés' })],
      }),
    });
    montar('/mi', authFalsa(LEO));
    fireEvent.click(await screen.findByRole('button', { name: 'Ver más' }));
    expect(await screen.findByText(/Andrés/)).toBeTruthy();
    expect(screen.getByText(/Julián/)).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Ver más' })).toBeNull();
  });

  it('sin red lo dice y deja reintentar', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn(async () => {
        throw new TypeError('sin red');
      }),
    );
    montar('/mi', authFalsa(LEO));
    expect(await screen.findByRole('button', { name: 'Reintentar' })).toBeTruthy();
  });

  it('instalada desde aquí, abre en el perfil', () => {
    apiFalsa({});
    document.head.innerHTML = '<link rel="manifest" href="/manifest.webmanifest">';
    const manifiesto = () => document.querySelector('link[rel="manifest"]')?.getAttribute('href');
    const { unmount } = montar('/mi', authFalsa(null));
    expect(manifiesto()).toBe('/manifest-cliente.webmanifest');
    unmount();
    expect(manifiesto()).toBe('/manifest.webmanifest');
  });

  async function eliminar(yo: [number, unknown]) {
    const fetch = apiFalsa({
      'GET /v1/mi/cuenta': CUENTA,
      'GET /v1/mi/barberias': [200, []],
      'GET /v1/mi/citas?pagina=0': citas(),
      'DELETE /v1/mi/cuenta': [204, null],
      'GET /v1/yo': yo,
    });
    const auth = authFalsa(LEO);
    montar('/mi', auth);
    fireEvent.click(await screen.findByRole('button', { name: 'Eliminar mi cuenta' }));
    fireEvent.click(screen.getByRole('button', { name: 'Sí, eliminarla' }));
    await waitFor(() =>
      expect(fetch).toHaveBeenCalledWith('/v1/yo', expect.anything()),
    );
    return auth;
  }

  it('al eliminar borra también el acceso si no es de ningún equipo', async () => {
    const auth = await eliminar([200, { es_superadmin: false, barberias: [] }]);
    await waitFor(() => expect(auth.borrarUsuario).toHaveBeenCalled());
  });

  it('un correo sin verificar tampoco es de ningún equipo', async () => {
    const auth = await eliminar([403, { codigo: 'correo_sin_verificar' }]);
    await waitFor(() => expect(auth.borrarUsuario).toHaveBeenCalled());
  });

  it('a quien está en un equipo solo le cierra la sesión', async () => {
    const auth = await eliminar([200, { es_superadmin: false, barberias: [{ slug: 'x' }] }]);
    await waitFor(() => expect(auth.salir).toHaveBeenCalled());
    expect(auth.borrarUsuario).not.toHaveBeenCalled();
  });

  const perfilCon = (cumple: unknown) =>
    apiFalsa({
      'GET /v1/mi/cuenta': CUENTA,
      'GET /v1/mi/barberias': [200, []],
      'GET /v1/mi/citas?pagina=0': citas(),
      'GET /v1/mi/cumple': [200, cumple],
      'PUT /v1/mi/cumple': [204, null],
    });

  it('sin barberías con cortesía no pide el cumpleaños', async () => {
    const fetch = perfilCon({ cumple: null, barberias: [] });
    montar('/mi', authFalsa(LEO));
    await screen.findByRole('heading', { name: 'Mi cuenta' });
    await waitFor(() =>
      expect(fetch).toHaveBeenCalledWith('/v1/mi/cumple', expect.anything()),
    );
    expect(screen.queryByText('Tu cumpleaños')).toBeNull();
  });

  it('dice quién regala qué y guarda el día y el mes', async () => {
    const fetch = perfilCon({
      cumple: null,
      barberias: [{ nombre: 'El Corte', descuento: null, texto: 'Una bebida' }],
    });
    montar('/mi', authFalsa(LEO));
    const grupo = await screen.findByRole('group', { name: 'Tu cumpleaños' });
    expect(grupo.textContent).toContain('El Corte: Una bebida');
    expect(grupo.textContent).toContain('al menos 7 días antes');
    expect(grupo.textContent).toContain('vale la de ella');
    fireEvent.change(within(grupo).getByLabelText('Día'), { target: { value: '24' } });
    fireEvent.change(within(grupo).getByLabelText('Mes'), { target: { value: '3' } });
    fireEvent.click(within(grupo).getByRole('button', { name: 'Guardar cumpleaños' }));
    expect(await screen.findByText('Cumpleaños guardado.')).toBeTruthy();
    const envio = fetch.mock.calls.find(([, o]) => o?.method === 'PUT');
    expect(JSON.parse(String(envio?.[1]?.body))).toEqual({ cumple: { dia: 24, mes: 3 } });
  });

  const barberia = (cambios: Record<string, unknown> = {}) => ({
    id: 'b1',
    nombre: 'El Corte',
    slug: 'el-corte',
    visitas: 3,
    promedio: 4.5,
    ultima_visita: '2026-12-20',
    favorita: false,
    ...cambios,
  });

  it('muestra cada barbería con sus visitas y deja volver a reservar', async () => {
    apiFalsa({
      'GET /v1/mi/cuenta': CUENTA,
      'GET /v1/mi/citas?pagina=0': citas(),
      'GET /v1/mi/barberias': [
        200,
        [
          barberia(),
          barberia({ id: 'b2', nombre: 'La Once', visitas: 0, promedio: null, ultima_visita: null }),
        ],
      ],
    });
    montar('/mi', authFalsa(LEO));
    const seccion = await screen.findByRole('region', { name: 'Mis barberías' });
    expect(within(seccion).getByText(/3 visitas/)).toBeTruthy();
    expect(within(seccion).getByText(/4,5/)).toBeTruthy();
    expect(within(seccion).getByText(/Aún sin visitas/)).toBeTruthy();
    expect(
      within(seccion).getAllByRole('link', { name: 'Reservar de nuevo' })[0].getAttribute('href'),
    ).toBe('/b/el-corte');
  });

  it('marca una favorita', async () => {
    const respuestas: Record<string, [number, unknown]> = {
      'GET /v1/mi/cuenta': CUENTA,
      'GET /v1/mi/citas?pagina=0': citas(),
      'GET /v1/mi/barberias': [200, [barberia()]],
      'PUT /v1/mi/barberias/b1/favorita': [204, null],
    };
    apiFalsa(respuestas);
    montar('/mi', authFalsa(LEO));
    const boton = await screen.findByRole('button', { name: 'Favorita: El Corte' });
    expect(boton.getAttribute('aria-pressed')).toBe('false');
    respuestas['GET /v1/mi/barberias'] = [200, [barberia({ favorita: true })]];
    fireEvent.click(boton);
    await waitFor(() => expect(boton.getAttribute('aria-pressed')).toBe('true'));
  });
});
