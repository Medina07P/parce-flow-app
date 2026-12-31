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

function cargarApp(lista: string[], guardadas: string[]) {
  const oyentes: Record<string, Oyente> = {};
  const self = {
    addEventListener: (tipo: string, oyente: Oyente) => {
      oyentes[tipo] = oyente;
    },
    location: { origin: 'https://parceflow.com' },
    skipWaiting: vi.fn(),
    clients: { claim: vi.fn() },
  };
  const cache = {
    keys: async () => guardadas.map((u) => ({ url: `https://parceflow.com${u}` })),
    addAll: vi.fn(async () => {}),
    delete: vi.fn(async () => true),
  };
  const caches = {
    open: async () => cache,
    match: vi.fn(async (p: unknown) => (p === '/' ? new Response('app') : undefined)),
  };
  const red = vi.fn(async () => new Response(JSON.stringify(lista)));
  new Function('self', 'caches', 'fetch', codigo)(self, caches, red);
  return { oyentes, cache, caches, red };
}

test('al instalarse guarda lo nuevo y borra lo que ya no se publica', async () => {
  const { oyentes, cache } = cargarApp(['/', '/assets/b.js'], ['/', '/assets/a.js']);
  let pendiente: Promise<unknown> = Promise.resolve();
  oyentes.install({ waitUntil: (p: Promise<unknown>) => (pendiente = p) });
  await pendiente;
  expect(cache.addAll).toHaveBeenCalledWith(['/', '/assets/b.js']);
  expect(cache.delete).toHaveBeenCalledWith('/assets/a.js');
});

test('sin red, una pantalla se abre con la guardada', async () => {
  const { oyentes, red } = cargarApp([], []);
  red.mockRejectedValue(new TypeError('sin red'));
  let respuesta: Promise<Response> | undefined;
  oyentes.fetch({
    request: { method: 'GET', mode: 'navigate', url: 'https://parceflow.com/b/x/panel' },
    respondWith: (p: Promise<Response>) => (respuesta = p),
    waitUntil: () => {},
  });
  expect(await (await respuesta!).text()).toBe('app');
});

test('la API y lo ajeno no se tocan', () => {
  const { oyentes } = cargarApp([], []);
  for (const url of ['https://parceflow.com/v1/yo', 'https://otro.com/x']) {
    const respondWith = vi.fn();
    oyentes.fetch({ request: { method: 'GET', mode: 'cors', url }, respondWith });
    expect(respondWith).not.toHaveBeenCalled();
  }
});

test('un archivo guardado se encuentra aunque el servidor lo marque con Vary', async () => {
  const { oyentes, caches } = cargarApp([], []);
  let respuesta: Promise<Response> | undefined;
  const request = { method: 'GET', mode: 'cors', url: 'https://parceflow.com/assets/a.js' };
  oyentes.fetch({ request, respondWith: (p: Promise<Response>) => (respuesta = p) });
  await respuesta;
  expect(caches.match).toHaveBeenCalledWith(request, { cacheName: 'app', ignoreVary: true });
});
