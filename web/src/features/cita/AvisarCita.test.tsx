import { fireEvent, render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router';
import { beforeEach, expect, test, vi } from 'vitest';
import * as avisos from '../../api/avisos';
import { apiFalsa, authFalsa, montar } from '../../pruebas/montar';
import { Tiquete } from '../reserva/Tiquete';
import { AvisarCita } from './AvisarCita';
import { ProveedorSesion } from '../../sesion/contexto';

// Tiene sus propias pruebas; aquí solo estorbaría al contar las llamadas.
vi.mock('./RecordarVolver', () => ({ RecordarVolver: () => null }));

vi.mock('../../api/avisos', () => ({
  soporte: vi.fn(),
  permisoBloqueado: vi.fn(),
  avisosActivos: vi.fn(),
  activarAvisos: vi.fn(),
  quitarAvisos: vi.fn(),
}));

beforeEach(() => {
  vi.mocked(avisos.soporte).mockReturnValue('si');
  vi.mocked(avisos.permisoBloqueado).mockReturnValue(false);
  vi.mocked(avisos.avisosActivos).mockReturnValue(false);
  vi.mocked(avisos.activarAvisos).mockReset().mockResolvedValue(true);
  vi.mocked(avisos.quitarAvisos).mockReset().mockResolvedValue();
});

const pedir = () => screen.queryByRole('button', { name: 'Avisarme antes de mi cita' });

test('activa y quita', async () => {
  render(<AvisarCita codigo="abc" />);
  fireEvent.click(pedir()!);
  await screen.findByText('Te avisaremos antes de tu cita');
  expect(avisos.activarAvisos).toHaveBeenCalledWith('abc');
  fireEvent.click(screen.getByRole('button', { name: 'Quitar' }));
  await screen.findByRole('button', { name: 'Avisarme antes de mi cita' });
  expect(avisos.quitarAvisos).toHaveBeenCalledWith('abc');
});

test('sin soporte no muestra nada', () => {
  vi.mocked(avisos.soporte).mockReturnValue('no');
  const { container } = render(<AvisarCita codigo="abc" />);
  expect(container.textContent).toBe('');
});

test('en iPhone explica cómo instalar', () => {
  vi.mocked(avisos.soporte).mockReturnValue('instalar');
  render(<AvisarCita codigo="abc" />);
  screen.getByText(/Agregar a inicio/);
  expect(pedir()).toBeNull();
});

test('con el permiso bloqueado dice cómo desbloquearlo', () => {
  vi.mocked(avisos.permisoBloqueado).mockReturnValue(true);
  render(<AvisarCita codigo="abc" />);
  screen.getByText(/Las notificaciones están bloqueadas/);
  expect(pedir()).toBeNull();
});

test('si falla lo dice y deja reintentar', async () => {
  vi.mocked(avisos.activarAvisos).mockRejectedValue(new Error('x'));
  render(<AvisarCita codigo="abc" />);
  fireEvent.click(pedir()!);
  expect((await screen.findByRole('alert')).textContent).toBe(
    'No se pudo activar. Intenta de nuevo.Detalle: Error: x',
  );
  expect(pedir()).not.toBeNull();
});

test('mientras está, la web instalada abre en esta cita', () => {
  document.head.innerHTML = '<link rel="manifest" href="/manifest.webmanifest">';
  const manifiesto = () => document.querySelector('link[rel="manifest"]')?.getAttribute('href');
  const { unmount } = render(<AvisarCita codigo="abc" />);
  expect(manifiesto()).toBe('/manifest-cita.webmanifest');
  unmount();
  expect(manifiesto()).toBe('/manifest.webmanifest');
});

const CITA = {
  slug: 'el-corte',
  barberia: 'El Corte',
  whatsapp: null,
  moneda: 'COP',
  nombre: 'Camila',
  servicio: 'Corte',
  barbero: 'Santiago',
  precio: 20000,
  duracion_min: 30,
  fecha: '2027-01-05',
  hora: '15:00',
  inicio_utc: '2027-01-05T20:00:00Z',
  hoy: '2026-12-30',
  estado: 'confirmada',
  cancelada_por: null,
  asiste: false,
  movida: false,
  pasada: false,
  en_plazo: true,
  cancelar_hasta_fecha: '2027-01-05',
  cancelar_hasta_hora: '13:00',
  calificable: 'no',
  calificacion: null,
};

test.each([
  ['en pie', {}, true],
  ['cancelada', { estado: 'cancelada', cancelada_por: 'dueno' }, false],
  ['pasada', { pasada: true }, false],
])('en el enlace de una cita %s', async (_, cambio, sale) => {
  apiFalsa({ '/v1/publico/cita': [200, { ...CITA, ...cambio }] });
  montar('/c#abc', authFalsa(null));
  await screen.findByText('A nombre de');
  expect(pedir() !== null).toBe(sale);
});

test('se ofrece al terminar la reserva', () => {
  render(
    <ProveedorSesion auth={authFalsa(null)}>
      <MemoryRouter>
      <Tiquete
        cita={{ ...CITA, confirmada: true, codigo: 'abc' }}
        barberia="El Corte"
        whatsapp={null}
        moneda="COP"
        aNombreDe="Camila"
        otra={() => {}}
      />
      </MemoryRouter>
    </ProveedorSesion>,
  );
  expect(pedir()).not.toBeNull();
});

test('los premios van aparte y sin marcar', async () => {
  render(<AvisarCita codigo="abc" premios />);
  const casilla = screen.getByRole('checkbox', { name: 'Avisarme también de mis premios' });
  expect((casilla as HTMLInputElement).checked).toBe(false);
  fireEvent.click(casilla);
  fireEvent.click(pedir()!);
  await screen.findByText('Te avisaremos antes de tu cita');
  expect(avisos.activarAvisos).toHaveBeenCalledWith('abc', true);
});
