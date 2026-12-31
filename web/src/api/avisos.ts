/** Los avisos push en este celular (spec 12c). */
import { pedir } from './cliente';

const RUTA = '/publico/cita/avisos';
const marca = (codigo: string) => `avisos:${codigo}`;

/** `instalar`: en iPhone solo llegan con la web agregada a la pantalla de inicio. */
export type Soporte = 'si' | 'no' | 'instalar';

export function soporte(): Soporte {
  if (!import.meta.env.VITE_FIREBASE_VAPID_KEY) return 'no';
  const ios =
    /iPad|iPhone|iPod/.test(navigator.userAgent) ||
    // El iPad se presenta como un Mac, pero con pantalla táctil.
    (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);
  if (ios && !window.matchMedia?.('(display-mode: standalone)').matches) return 'instalar';
  return 'serviceWorker' in navigator && 'PushManager' in window && 'Notification' in window
    ? 'si'
    : 'no';
}

export const permisoBloqueado = () =>
  typeof Notification !== 'undefined' && Notification.permission === 'denied';

/** `null` si la persona no da el permiso. */
async function obtenerToken(): Promise<string | null> {
  // Lo primero tras el toque: Safari no deja preguntar después de esperar otra cosa.
  if ((await Notification.requestPermission()) !== 'granted') return null;
  await navigator.serviceWorker.register('/avisos-sw.js');
  const registro = await navigator.serviceWorker.ready;
  const [{ getApps, initializeApp }, { getMessaging, getToken }] = await Promise.all([
    import('firebase/app'),
    import('firebase/messaging'),
  ]);
  const app =
    getApps()[0] ??
    initializeApp({
      apiKey: import.meta.env.VITE_FIREBASE_API_KEY,
      authDomain: import.meta.env.VITE_FIREBASE_AUTH_DOMAIN,
      projectId: import.meta.env.VITE_FIREBASE_PROJECT_ID,
      appId: import.meta.env.VITE_FIREBASE_APP_ID,
      messagingSenderId: import.meta.env.VITE_FIREBASE_SENDER_ID,
    });
  return getToken(getMessaging(app), {
    vapidKey: import.meta.env.VITE_FIREBASE_VAPID_KEY,
    serviceWorkerRegistration: registro,
  });
}

export const avisosActivos = (codigo: string) => localStorage.getItem(marca(codigo)) !== null;

export async function activarAvisos(codigo: string): Promise<boolean> {
  const token = await obtenerToken();
  if (!token) return false;
  const { cita } = await pedir<{ cita: string }>(RUTA, null, {
    metodo: 'PUT',
    cabeceras: { 'X-Codigo-Cita': codigo },
    cuerpo: { token },
  });
  // El aviso solo trae la cita: aquí queda qué enlace abrir al tocarlo.
  const cache = await caches.open('avisos');
  await cache.put(`/aviso/${cita}`, new Response(`/c#${codigo}`));
  localStorage.setItem(marca(codigo), token);
  return true;
}

export async function quitarAvisos(codigo: string): Promise<void> {
  await pedir<void>(RUTA, null, {
    metodo: 'DELETE',
    cabeceras: { 'X-Codigo-Cita': codigo },
    cuerpo: { token: localStorage.getItem(marca(codigo)) ?? '' },
  });
  localStorage.removeItem(marca(codigo));
}
