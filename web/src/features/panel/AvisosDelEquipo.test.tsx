import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, expect, test, vi } from 'vitest';
import * as avisos from '../../api/avisos';
import { apiFalsa, authFalsa, montar, ANA } from '../../pruebas/montar';
import { ProveedorSesion } from '../../sesion/contexto';
import { AvisosDelEquipo } from './AvisosDelEquipo';

vi.mock('../../api/avisos', () => ({
  soporte: vi.fn(),
  permisoBloqueado: vi.fn(),
  avisosEquipoActivos: vi.fn(),
  activarAvisosEquipo: vi.fn(),
  quitarAvisosEquipo: vi.fn(),
  olvidarAvisosEquipo: vi.fn(),
}));

beforeEach(() => {
  vi.mocked(avisos.soporte).mockReturnValue('si');
  vi.mocked(avisos.permisoBloqueado).mockReturnValue(false);
  vi.mocked(avisos.avisosEquipoActivos).mockReturnValue(false);
  vi.mocked(avisos.activarAvisosEquipo).mockReset().mockResolvedValue(true);
  vi.mocked(avisos.quitarAvisosEquipo).mockReset().mockResolvedValue();
  vi.mocked(avisos.olvidarAvisosEquipo).mockReset().mockResolvedValue();
});

const pintar = () =>
  render(
    <ProveedorSesion auth={authFalsa(ANA)}>
      <AvisosDelEquipo barberia="1" />
    </ProveedorSesion>,
  );
const boton = () => screen.queryByRole('button', { name: 'Avisarme de las reservas' });

test('activa y quita', async () => {
  pintar();
  fireEvent.click(boton()!);
  await screen.findByText('Recibes avisos en este celular');
  expect(avisos.activarAvisosEquipo).toHaveBeenCalledWith('1', expect.any(Function));
  fireEvent.click(screen.getByRole('button', { name: 'Quitar' }));
  await screen.findByRole('button', { name: 'Avisarme de las reservas' });
  expect(avisos.quitarAvisosEquipo).toHaveBeenCalledWith('1', expect.any(Function));
});

test('sin soporte no muestra nada', () => {
  vi.mocked(avisos.soporte).mockReturnValue('no');
  expect(pintar().container.textContent).toBe('');
});

test('en iPhone explica cómo instalar', () => {
  vi.mocked(avisos.soporte).mockReturnValue('instalar');
  pintar();
  expect(screen.getByText(/Agregar a inicio/)).toBeTruthy();
  expect(boton()).toBeNull();
});

test('con el permiso bloqueado dice cómo desbloquear', () => {
  vi.mocked(avisos.permisoBloqueado).mockReturnValue(true);
  pintar();
  expect(screen.getByText(/están bloqueadas/)).toBeTruthy();
  expect(boton()).toBeNull();
});

test('si falla lo dice y deja reintentar', async () => {
  vi.mocked(avisos.activarAvisosEquipo).mockRejectedValue(new Error('x'));
  pintar();
  fireEvent.click(boton()!);
  await screen.findByText('No se pudo activar. Intenta de nuevo.');
  // El motivo sirve para saber qué pasó en ese celular.
  expect(screen.getByRole('alert').textContent).toContain('Detalle: Error: x');
  expect(boton()).toBeTruthy();
});

test('salir deja de avisar antes de cerrar la sesión', async () => {
  apiFalsa({ '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [] }] });
  const auth = authFalsa(ANA);
  const orden: string[] = [];
  let dadaDeBaja = () => {};
  vi.mocked(avisos.olvidarAvisosEquipo).mockImplementation(
    () =>
      new Promise((listo) => {
        dadaDeBaja = () => {
          orden.push('avisos');
          listo();
        };
      }),
  );
  vi.mocked(auth.salir).mockImplementation(async () => void orden.push('salir'));
  montar('/b/el-corte/mas', auth);
  fireEvent.click(await screen.findByRole('button', { name: 'Salir' }));
  // Mientras tanto se ve que está saliendo y no se puede tocar dos veces.
  const boton = await screen.findByRole('button', { name: 'Saliendo…' });
  expect(boton.hasAttribute('disabled')).toBe(true);
  dadaDeBaja();
  await waitFor(() => expect(orden).toEqual(['avisos', 'salir']));
});
