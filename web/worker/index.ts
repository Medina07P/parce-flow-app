import { existe } from './rutas';
import { vistaPrevia } from './vistaPrevia';

/** Sirve la web y reenvía `/v1` a Cloud Run (ADR 013). */
interface Env {
  ASSETS: { fetch(peticion: Request): Promise<Response> };
  API_URL: string;
  PROXY_SECRETO: string;
  FIREBASE_AUTH_DOMAIN: string;
}

function reenviar(peticion: Request, { pathname, search }: URL, env: Env) {
  const envio = new Request(new URL(pathname + search, env.API_URL), peticion);
  // `set` pisa lo que haya escrito el cliente.
  envio.headers.set('x-proxy-secreto', env.PROXY_SECRETO);
  envio.headers.set('x-cliente-ip', peticion.headers.get('cf-connecting-ip') ?? '');
  envio.headers.set('x-peticion-id', peticion.headers.get('cf-ray') ?? crypto.randomUUID());
  envio.headers.delete('cookie');
  return fetch(envio, { redirect: 'manual' });
}

/** Los únicos que se pueden incrustar además del inicio de sesión y la verificación. */
const REPRODUCTORES =
  'https://www.youtube-nocookie.com https://www.tiktok.com https://www.instagram.com https://www.facebook.com https://drive.google.com';

function asegurar(respuesta: Response, env: Env) {
  const salida = new Response(respuesta.body, respuesta);
  const csp = [
    "default-src 'self'",
    "script-src 'self' https://apis.google.com https://challenges.cloudflare.com",
    "style-src 'self'",
    "img-src 'self' data: blob:",
    "font-src 'self' data:",
    "connect-src 'self' https://identitytoolkit.googleapis.com https://securetoken.googleapis.com https://firestore.googleapis.com https://fcmregistrations.googleapis.com https://firebaseinstallations.googleapis.com https://lh3.googleusercontent.com",
    `frame-src https://${env.FIREBASE_AUTH_DOMAIN} https://challenges.cloudflare.com ${REPRODUCTORES}`,
    "object-src 'none'",
    "base-uri 'self'",
    "form-action 'self'",
    "frame-ancestors 'none'",
  ];
  const cabeceras = {
    'content-security-policy': csp.join('; '),
    'strict-transport-security': 'max-age=31536000; includeSubDomains',
    'x-content-type-options': 'nosniff',
    'referrer-policy': 'strict-origin-when-cross-origin',
    // El inicio con Google abre una ventana que debe poder contestar.
    'cross-origin-opener-policy': 'same-origin-allow-popups',
    'permissions-policy': 'camera=(), microphone=(), geolocation=()',
  };
  for (const [nombre, valor] of Object.entries(cabeceras)) salida.headers.set(nombre, valor);
  return salida;
}

/**
 * La web es una sola página: a una dirección que no existe le toca el 404 (spec 26).
 * `no-transform` evita que Cloudflare inyecte su analítica, que la política no menciona.
 */
function pagina(respuesta: Response, { pathname }: URL) {
  if (!respuesta.headers.get('content-type')?.includes('text/html')) return respuesta;
  const status = respuesta.status === 200 && !existe(pathname) ? 404 : respuesta.status;
  const salida = new Response(respuesta.body, { status, headers: respuesta.headers });
  salida.headers.append('cache-control', 'no-transform');
  return salida;
}

export default {
  async fetch(peticion: Request, env: Env) {
    const url = new URL(peticion.url);
    const respuesta = url.pathname.startsWith('/v1/')
      ? await reenviar(peticion, url, env)
      : pagina(await vistaPrevia(peticion, await env.ASSETS.fetch(peticion), env), url);
    return asegurar(respuesta, env);
  },
};
