/** Los avisos push en este celular (spec 12c). */
import { pedir } from './cliente';
import { configFirebase } from '../sesion/configFirebase';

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
    initializeApp(configFirebase());
  return getToken(getMessaging(app), {
    vapidKey: import.meta.env.VITE_FIREBASE_VAPID_KEY,
    serviceWorkerRegistration: registro,
  });
}

export const avisosActivos = (codigo: string) => localStorage.getItem(marca(codigo)) !== null;

export async function activarAvisos(codigo: string, premios = false): Promise<boolean> {
  const token = await obtenerToken();
  if (!token) return false;
  const { cita } = await pedir<{ cita: string }>(RUTA, null, {
    metodo: 'PUT',
    cabeceras: { 'X-Codigo-Cita': codigo },
    cuerpo: { token, premios },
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
  // El servidor borra la suscripción entera: el recordatorio para volver se vuelve a ofrecer.
  localStorage.removeItem(`volver:${codigo}`);
}

const VOLVER = '/publico/cita/volver';
const marcaVolver = (codigo: string) => `volver:${codigo}`;

export type Volver = { ofrece: boolean; activo: boolean; semanas: number | null };

export const verVolver = (codigo: string) =>
  pedir<Volver>(VOLVER, null, { cabeceras: { 'X-Codigo-Cita': codigo } });

export const volverEnEsteCelular = (codigo: string) =>
  localStorage.getItem(marcaVolver(codigo)) !== null;

/** Con `conNotificacion` pide el permiso del celular; sin él solo guarda la autorización. */
export async function guardarVolver(
  codigo: string,
  activo: boolean,
  semanas: number | null,
  conNotificacion = false,
): Promise<void> {
  // El permiso va primero tras el toque.
  const token = conNotificacion ? await obtenerToken() : null;
  const { cita } = await pedir<{ cita: string }>(VOLVER, null, {
    metodo: 'PUT',
    cabeceras: { 'X-Codigo-Cita': codigo },
    cuerpo: { activo, semanas, token },
  });
  if (token) {
    const cache = await caches.open('avisos');
    await cache.put(`/aviso/${cita}`, new Response(`/c#${codigo}`));
    localStorage.setItem(marcaVolver(codigo), token);
  }
  if (!activo) localStorage.removeItem(marcaVolver(codigo));
}

/* Los del equipo: por barbería y en este celular (spec 12c §3). */
const EQUIPO = 'avisos-equipo:';
/** `admin` no es una barbería: son los avisos del superadministrador. */
const rutaEquipo = (barberia: string) =>
  barberia === 'admin' ? '/admin/avisos' : `/barberias/${barberia}/avisos`;

export const avisosEquipoActivos = (barberia: string) =>
  localStorage.getItem(EQUIPO + barberia) !== null;

/** `sesion` se pide después del permiso, que tiene que ir primero tras el toque. */
export async function activarAvisosEquipo(
  barberia: string,
  sesion: () => Promise<string>,
): Promise<boolean> {
  const token = await obtenerToken();
  if (!token) return false;
  await pedir<void>(rutaEquipo(barberia), await sesion(), { metodo: 'PUT', cuerpo: { token } });
  localStorage.setItem(EQUIPO + barberia, token);
  return true;
}

export async function quitarAvisosEquipo(
  barberia: string,
  sesion: () => Promise<string>,
): Promise<void> {
  await pedir<void>(rutaEquipo(barberia), await sesion(), {
    metodo: 'DELETE',
    cuerpo: { token: localStorage.getItem(EQUIPO + barberia) ?? '' },
  });
  localStorage.removeItem(EQUIPO + barberia);
}

/** Con el servidor dormido la respuesta tarda: salir no la espera más que esto. */
const ESPERA_AL_SALIR = 3000;

/** Antes de salir: este celular deja de recibir en todas las barberías. Nunca falla. */
export async function olvidarAvisosEquipo(sesion: () => Promise<string>): Promise<void> {
  const barberias = Object.keys(localStorage)
    .filter((clave) => clave.startsWith(EQUIPO))
    .map((clave) => clave.slice(EQUIPO.length));
  if (barberias.length === 0) return;
  let reloj: ReturnType<typeof setTimeout> | undefined;
  try {
    await Promise.race([
      Promise.all(barberias.map((b) => quitarAvisosEquipo(b, sesion))),
      new Promise<never>((_, fallar) => (reloj = setTimeout(fallar, ESPERA_AL_SALIR))),
    ]);
  } catch {
    // Sin poder avisar a la API, se anula en el navegador: Firebase lo dará por desaparecido.
    barberias.forEach((b) => localStorage.removeItem(EQUIPO + b));
    try {
      const registro = await navigator.serviceWorker.getRegistration();
      await (await registro?.pushManager.getSubscription())?.unsubscribe();
    } catch {
      /* Salir no se bloquea por esto. */
    }
  } finally {
    clearTimeout(reloj);
  }
}
