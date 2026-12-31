import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { apiFalsa } from '../pruebas/montar';
import { activarAvisos, avisosActivos, permisoBloqueado, quitarAvisos, soporte } from './avisos';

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
  expect(JSON.parse(String(opciones?.body))).toEqual({ token: 'token-del-celular' });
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
