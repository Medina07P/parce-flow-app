import { expect, test, vi } from 'vitest';
import codigo from '../public/avisos-sw.js?raw';

type Oyente = (evento: unknown) => void;

function cargar(guardada: string | undefined) {
  const oyentes: Record<string, Oyente> = {};
  const mostrar = vi.fn(async () => {});
  const abrir = vi.fn(async () => {});
  const self = {
    addEventListener: (tipo: string, oyente: Oyente) => {
      oyentes[tipo] = oyente;
    },
    registration: { showNotification: mostrar },
    clients: { openWindow: abrir },
  };
  const buscar = vi.fn(async () =>
    guardada === undefined ? undefined : new Response(guardada),
  );
  const caches = { open: async () => ({ match: buscar }) };
  new Function('self', 'caches', codigo)(self, caches);
  /** Dispara y espera lo que el service worker pidió esperar. */
  const disparar = async (tipo: string, evento: object) => {
    let pendiente: Promise<unknown> = Promise.resolve();
    oyentes[tipo]({ ...evento, waitUntil: (p: Promise<unknown>) => (pendiente = p) });
    await pendiente;
  };
  return { disparar, mostrar, abrir, buscar };
}

const DATOS = { titulo: 'Tu cita', cuerpo: 'Mañana', cita: 'u1' };

test('muestra el aviso con lo que llega', async () => {
  const sw = cargar(undefined);
  await sw.disparar('push', { data: { json: () => ({ data: DATOS }) } });
  expect(sw.mostrar).toHaveBeenCalledWith(
    'Tu cita',
    expect.objectContaining({ body: 'Mañana', tag: 'u1', data: { cita: 'u1' } }),
  );
});

test('un mensaje sin datos no rompe ni muestra nada', async () => {
  const sw = cargar(undefined);
  await sw.disparar('push', { data: null });
  await sw.disparar('push', { data: { json: () => ({}) } });
  expect(sw.mostrar).not.toHaveBeenCalled();
});

test('al tocarlo abre la cita guardada en este celular', async () => {
  for (const [guardada, destino] of [
    ['/c#abc', '/c#abc'],
    [undefined, '/'],
  ]) {
    const sw = cargar(guardada);
    const cerrar = vi.fn();
    await sw.disparar('notificationclick', {
      notification: { close: cerrar, data: { cita: 'u1' } },
    });
    expect(cerrar).toHaveBeenCalled();
    expect(sw.buscar).toHaveBeenCalledWith('/aviso/u1');
    expect(sw.abrir).toHaveBeenCalledWith(destino);
  }
});

test('el del equipo abre su ruta sin mirar lo guardado', async () => {
  const sw = cargar('/c#abc');
  const ruta = '/b/el-corte/panel?fecha=2027-01-01';
  await sw.disparar('push', { data: { json: () => ({ data: { ...DATOS, ruta } }) } });
  expect(sw.mostrar).toHaveBeenCalledWith(
    'Tu cita',
    expect.objectContaining({ data: { cita: 'u1', ruta } }),
  );
  await sw.disparar('notificationclick', {
    notification: { close: vi.fn(), data: { cita: 'u1', ruta } },
  });
  expect(sw.abrir).toHaveBeenCalledWith(ruta);
  expect(sw.buscar).not.toHaveBeenCalled();
});

test('una ruta de fuera de la app se ignora', async () => {
  const sw = cargar(undefined);
  await sw.disparar('notificationclick', {
    notification: { close: vi.fn(), data: { cita: 'u1', ruta: 'https://otro.com/b/x' } },
  });
  expect(sw.abrir).toHaveBeenCalledWith('/');
});
