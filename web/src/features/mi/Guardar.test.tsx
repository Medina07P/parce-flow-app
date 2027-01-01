import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { MemoryRouter } from 'react-router';
import { describe, expect, it } from 'vitest';
import { apiFalsa, authFalsa, montar } from '../../pruebas/montar';
import { ProveedorSesion } from '../../sesion/contexto';
import { BotonGuardar } from './BotonGuardar';

const LEO = { correo: 'leo@b.co', verificado: false };
const CUENTA: [number, unknown] = [200, { nombre: 'Leo', celular: null }];
const VACIO: [number, unknown] = [200, { proximas: [], historial: [], hay_mas: false }];
const enlace = (nombre: string) => screen.findByRole('link', { name: nombre });

describe('guardar una cita', () => {
  it('con sesión la guarda y lleva al perfil', async () => {
    const fetch = apiFalsa({
      'POST /v1/mi/citas': [204, null],
      'GET /v1/mi/cuenta': CUENTA,
      'GET /v1/mi/citas?pagina=0': VACIO,
    });
    montar('/mi/guardar#abc', authFalsa(LEO));
    expect(await screen.findByRole('heading', { name: 'Mi perfil' })).toBeTruthy();
    const [, opciones] = fetch.mock.calls.find(([, o]) => o?.method === 'POST')!;
    expect(opciones?.headers).toMatchObject({ 'X-Codigo-Cita': 'abc' });
  });

  it('sin sesión pide entrar, sin llamar a la API', () => {
    const fetch = apiFalsa({});
    montar('/mi/guardar#abc', authFalsa(null));
    expect(screen.getByRole('button', { name: /Continuar con Google/ })).toBeTruthy();
    expect(fetch).not.toHaveBeenCalled();
  });

  it('sin perfil lo crea y luego guarda', async () => {
    const respuestas: Record<string, [number, unknown]> = {
      'POST /v1/mi/citas': [404, { codigo: 'no_encontrada' }],
      'PUT /v1/mi/cuenta': CUENTA,
      'GET /v1/mi/cuenta': CUENTA,
      'GET /v1/mi/citas?pagina=0': VACIO,
    };
    const fetch = apiFalsa(respuestas);
    montar('/mi/guardar#abc', authFalsa(LEO));
    fireEvent.change(await screen.findByLabelText('Nombre'), { target: { value: 'Leo' } });
    fireEvent.click(screen.getByRole('checkbox', { name: /Acepto/ }));
    respuestas['POST /v1/mi/citas'] = [204, null];
    fireEvent.click(screen.getByRole('button', { name: 'Crear mi perfil' }));
    expect(await screen.findByRole('heading', { name: 'Mi perfil' })).toBeTruthy();
    expect(fetch.mock.calls.filter(([, o]) => o?.method === 'POST')).toHaveLength(2);
  });

  it.each([
    ['cita_de_otra_cuenta', 'Esa cita ya está guardada en otra cuenta.'],
    ['cita_no_encontrada', 'No encontramos esa cita.'],
  ])('explica %s', async (codigo, texto) => {
    apiFalsa({ 'POST /v1/mi/citas': [409, { codigo }] });
    montar('/mi/guardar#abc', authFalsa(LEO));
    expect(await screen.findByText(texto)).toBeTruthy();
    expect((await enlace('Ir a mi perfil')).getAttribute('href')).toBe('/mi');
  });
});

describe('desde la página de la cita', () => {
  const CITA = {
    slug: 'el-corte',
    barberia: 'El Corte',
    nombre: 'Camila',
    servicio: 'Corte',
    barbero: 'Santiago',
    precio: 20000,
    moneda: 'COP',
    duracion_min: 30,
    fecha: '2027-01-08',
    hora: '15:00',
    inicio_utc: '2027-01-08T20:00:00Z',
    hoy: '2027-01-01',
    estado: 'confirmada',
    pasada: false,
    en_plazo: true,
    asiste: false,
    movida: false,
    cancelar_hasta_fecha: '2027-01-08',
    cancelar_hasta_hora: '13:00',
    calificable: 'no',
    paleta: 'chiva',
    direccion: '',
  };

  it('ofrece guardarla', async () => {
    apiFalsa({ '/v1/publico/cita': [200, CITA] });
    montar('/c#abc', authFalsa(null));
    expect((await enlace('Guardar en mi perfil')).getAttribute('href')).toBe('/mi/guardar#abc');
  });
});

describe('al reservar', () => {
  it('BotonGuardar con sesión guarda solo', async () => {
    const fetch = apiFalsa({ 'POST /v1/mi/citas': [204, null] });
    render(
      <ProveedorSesion auth={authFalsa(LEO)}>
        <MemoryRouter>
          <BotonGuardar codigo="abc" alReservar />
        </MemoryRouter>
      </ProveedorSesion>,
    );
    expect(await screen.findByText(/Guardada en tu perfil/)).toBeTruthy();
    expect(fetch).toHaveBeenCalledTimes(1);
  });

  it('si no se puede, queda el enlace', async () => {
    const fetch = apiFalsa({ 'POST /v1/mi/citas': [404, { codigo: 'no_encontrada' }] });
    render(
      <ProveedorSesion auth={authFalsa(LEO)}>
        <MemoryRouter>
          <BotonGuardar codigo="abc" alReservar />
        </MemoryRouter>
      </ProveedorSesion>,
    );
    await waitFor(() => expect(fetch).toHaveBeenCalled());
    expect((await enlace('Guardar en mi perfil')).getAttribute('href')).toBe('/mi/guardar#abc');
  });
});
