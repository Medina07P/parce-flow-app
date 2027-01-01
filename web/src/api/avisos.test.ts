import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { apiFalsa } from '../pruebas/montar';
import {
  activarAvisos,
  activarAvisosEquipo,
  avisosActivos,
  avisosEquipoActivos,
  olvidarAvisosEquipo,
  permisoBloqueado,
  quitarAvisos,
  soporte,
} from './avisos';

const getToken = vi.fn(async () => 'token-del-celular');
vi.mock('firebase/app', () => ({ getApps: () => [], initializeApp: () => ({}) }));
vi.mock('firebase/messaging', () => ({ getMessaging: () => ({}), getToken }));

const RUTA = '/v1/publico/cita/avisos';
const guardado = new Map<string, Response>();
const registrar = vi.fn(async () => ({}));

function navegador(permiso: NotificationPermission, userAgent = 'Mozilla/5.0 (Linux; Android 16)') {
  vi.stubGlobal('navigator', {
    userAgent,
    platform: 'Linux',
    maxTouchPoints: 5,
    serviceWorker: { register: registrar, ready: Promise.resolve({}) },
  });
  vi.stubGlobal('PushManager', class {});
  vi.stubGlobal('Notification', {
    permission: permiso,
    requestPermission: vi.fn(async () => permiso),
  });
  vi.stubGlobal('caches', {
    open: async () => ({
      put: async (ruta: string, respuesta: Response) => void guardado.set(ruta, respuesta),
    }),
  });
}

beforeEach(() => vi.stubEnv('VITE_FIREBASE_VAPID_KEY', 'clave'));
afterEach(() => {
  vi.unstubAllGlobals();
  vi.unstubAllEnvs();
  vi.clearAllMocks();
  localStorage.clear();
  guardado.clear();
});

test('sin clave web o sin soporte no se ofrece', () => {
  navegador('default');
  expect(soporte()).toBe('si');
  vi.stubEnv('VITE_FIREBASE_VAPID_KEY', '');
  expect(soporte()).toBe('no');
  vi.stubEnv('VITE_FIREBASE_VAPID_KEY', 'clave');
  vi.stubGlobal('navigator', { userAgent: 'x', platform: 'x', maxTouchPoints: 0 });
  expect(soporte()).toBe('no');
});

test('en iPhone sin instalar pide instalar primero', () => {
  navegador('default', 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0)');
  expect(soporte()).toBe('instalar');
  vi.stubGlobal('matchMedia', () => ({ matches: true }));
  expect(soporte()).toBe('si');
});

test('activar registra el celular y recuerda a qué enlace abrir', async () => {
  navegador('granted');
  const falsa = apiFalsa({ [`PUT ${RUTA}`]: [200, { cita: 'u1' }] });
  expect(await activarAvisos('abc')).toBe(true);
  expect(registrar).toHaveBeenCalledWith('/avisos-sw.js');
  const [, opciones] = falsa.mock.calls[0];
  expect(opciones?.headers).toMatchObject({ 'X-Codigo-Cita': 'abc' });
  expect(JSON.parse(String(opciones?.body))).toEqual({ token: 'token-del-celular', premios: false });
  expect(await guardado.get('/aviso/u1')?.text()).toBe('/c#abc');
  expect(avisosActivos('abc')).toBe(true);

  falsa.mockImplementation(async () => new Response(null, { status: 204 }));
  await quitarAvisos('abc');
  expect(falsa.mock.calls[1][1]?.method).toBe('DELETE');
  expect(avisosActivos('abc')).toBe(false);
});

test('sin permiso no se llama a la API', async () => {
  navegador('denied');
  const falsa = apiFalsa({});
  expect(await activarAvisos('abc')).toBe(false);
  expect(permisoBloqueado()).toBe(true);
  expect(falsa).not.toHaveBeenCalled();
  expect(getToken).not.toHaveBeenCalled();
});

const EQUIPO = '/v1/barberias/1/avisos';
const sesion = vi.fn(async () => 'sesion');
const sinCuerpo = () => new Response(null, { status: 204 });

test('el equipo activa con su sesión y queda la marca de esa barbería', async () => {
  navegador('granted');
  const falsa = apiFalsa({});
  falsa.mockImplementation(async () => sinCuerpo());
  expect(await activarAvisosEquipo('1', sesion)).toBe(true);
  expect(falsa.mock.calls[0][0]).toBe(EQUIPO);
  expect(falsa.mock.calls[0][1]?.method).toBe('PUT');
  expect(falsa.mock.calls[0][1]?.headers).toMatchObject({ Authorization: 'Bearer sesion' });
  expect(avisosEquipoActivos('1')).toBe(true);
  expect(avisosEquipoActivos('2')).toBe(false);
});

test('sin permiso el equipo no llama a la API', async () => {
  navegador('denied');
  const falsa = apiFalsa({});
  expect(await activarAvisosEquipo('1', sesion)).toBe(false);
  expect(falsa).not.toHaveBeenCalled();
});

test('al salir se quita de todas las barberías y no toca los del cliente', async () => {
  navegador('granted');
  localStorage.setItem('avisos-equipo:1', 't');
  localStorage.setItem('avisos-equipo:2', 't');
  localStorage.setItem('avisos:abc', 't');
  const falsa = apiFalsa({});
  falsa.mockImplementation(async () => sinCuerpo());
  await olvidarAvisosEquipo(sesion);
  expect(falsa.mock.calls.map(([ruta, o]) => `${o?.method} ${ruta}`).sort()).toEqual([
    'DELETE /v1/barberias/1/avisos',
    'DELETE /v1/barberias/2/avisos',
  ]);
  expect(Object.keys(localStorage)).toEqual(['avisos:abc']);
});

test('si no puede avisar a la API, anula la suscripción del navegador', async () => {
  const anular = vi.fn(async () => true);
  vi.stubGlobal('navigator', {
    serviceWorker: {
      getRegistration: async () => ({
        pushManager: { getSubscription: async () => ({ unsubscribe: anular }) },
      }),
    },
  });
  localStorage.setItem('avisos-equipo:1', 't');
  apiFalsa({});
  await olvidarAvisosEquipo(sesion);
  expect(anular).toHaveBeenCalled();
  expect(avisosEquipoActivos('1')).toBe(false);
});

test('sin avisos activados, salir no pide la sesión', async () => {
  await olvidarAvisosEquipo(sesion);
  expect(sesion).not.toHaveBeenCalled();
});

test('si la API tarda, no espera más de tres segundos', async () => {
  vi.useFakeTimers();
  vi.stubGlobal('navigator', { serviceWorker: { getRegistration: async () => undefined } });
  localStorage.setItem('avisos-equipo:1', 't');
  vi.stubGlobal(
    'fetch',
    vi.fn(() => new Promise<Response>(() => {})),
  );
  let listo = false;
  void olvidarAvisosEquipo(sesion).then(() => (listo = true));
  await vi.advanceTimersByTimeAsync(3000);
  expect(listo).toBe(true);
  expect(avisosEquipoActivos('1')).toBe(false);
  vi.useRealTimers();
});
