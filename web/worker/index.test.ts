// @vitest-environment node
import { readFileSync } from 'node:fs';
import { afterEach, describe, expect, test, vi } from 'vitest';
import worker from './index';

const env = {
  API_URL: 'https://api.ejemplo.run.app',
  PROXY_SECRETO: 'secreto',
  FIREBASE_AUTH_DOMAIN: 'proyecto.firebaseapp.com',
  ASSETS: { fetch: async () => new Response('<html>', { headers: { etag: '"1"' } }) },
};

afterEach(() => vi.unstubAllGlobals());

function api() {
  const llamada = vi.fn<(peticion: Request, opciones?: RequestInit) => Promise<Response>>(
    async () => new Response('{}'),
  );
  vi.stubGlobal('fetch', llamada);
  return llamada;
}

describe('Worker', () => {
  test('reenvía /v1 con el secreto y la IP real, sin creer lo que llega', async () => {
    const llamada = api();
    await worker.fetch(
      new Request('https://parceflow.com/v1/publico/cita/asistencia?x=1', {
        method: 'POST',
        body: '{"a":1}',
        headers: {
          'cf-connecting-ip': '181.1.2.3',
          'cf-ray': '8f1c-BOG',
          'x-cliente-ip': '1.1.1.1',
          'x-proxy-secreto': 'inventado',
          'x-codigo-cita': 'codigo',
          cookie: 'a=1',
        },
      }),
      env,
    );
    const [peticion, opciones] = llamada.mock.calls[0];
    expect(peticion.url).toBe('https://api.ejemplo.run.app/v1/publico/cita/asistencia?x=1');
    expect(peticion.method).toBe('POST');
    expect(await peticion.text()).toBe('{"a":1}');
    expect(peticion.headers.get('x-proxy-secreto')).toBe('secreto');
    expect(peticion.headers.get('x-cliente-ip')).toBe('181.1.2.3');
    expect(peticion.headers.get('x-peticion-id')).toBe('8f1c-BOG');
    expect(peticion.headers.get('x-codigo-cita')).toBe('codigo');
    expect(peticion.headers.get('cookie')).toBeNull();
    expect(opciones?.redirect).toBe('manual');
  });

  test('lo demás es la web', async () => {
    const llamada = api();
    const respuesta = await worker.fetch(new Request('https://parceflow.com/v1x'), env);
    expect(await respuesta.text()).toBe('<html>');
    expect(respuesta.headers.get('etag')).toBe('"1"');
    expect(llamada).not.toHaveBeenCalled();
  });

  test('pone las cabeceras de seguridad en todo', async () => {
    api();
    for (const ruta of ['/', '/v1/salud']) {
      const { headers } = await worker.fetch(new Request(`https://parceflow.com${ruta}`), env);
      const csp = headers.get('content-security-policy') ?? '';
      expect(csp).toContain("default-src 'self'");
      expect(csp).toContain("frame-ancestors 'none'");
      expect(csp).toContain('https://proyecto.firebaseapp.com');
      // Registrar un celular para los avisos.
      expect(csp).toContain('https://fcmregistrations.googleapis.com');
      expect(csp).toContain('https://firebaseinstallations.googleapis.com');
      expect(csp).not.toContain('unsafe');
      expect(headers.get('strict-transport-security')).toContain('max-age=31536000');
      expect(headers.get('x-content-type-options')).toBe('nosniff');
      expect(headers.get('referrer-policy')).toBe('strict-origin-when-cross-origin');
      expect(headers.get('cross-origin-opener-policy')).toBe('same-origin-allow-popups');
    }
  });

  const pagina = {
    ...env,
    ASSETS: {
      fetch: async () => new Response('<html>', { headers: { 'content-type': 'text/html' } }),
    },
  };
  const pedir = (ruta: string) =>
    worker.fetch(new Request(`https://parceflow.com${ruta}`), pagina);

  test('cada ruta de la web responde 200', async () => {
    const app = readFileSync('src/App.tsx', 'utf8');
    const rutas = [...app.matchAll(/path="(\/[^"]*)"/g)].map((m) => m[1]);
    expect(rutas.length).toBeGreaterThan(40);
    for (const ruta of rutas) {
      const real = ruta.replace(/\/:[a-z]+\?/gi, '').replace(/:[a-z]+/gi, 'abc-1');
      expect((await pedir(real)).status, ruta).toBe(200);
    }
    expect((await pedir('/ayuda/caja')).status).toBe(200);
    expect((await pedir('/b/montero/')).status).toBe(200);
  });

  test('una dirección que no existe responde 404 con la misma página', async () => {
    for (const ruta of ['/no-existe', '/b', '/b/montero/otra', '/admin/nada']) {
      const respuesta = await pedir(ruta);
      expect(respuesta.status, ruta).toBe(404);
      expect(await respuesta.text()).toBe('<html>');
    }
  });

  test('solo deja incrustar los reproductores del portafolio', async () => {
    const csp = (await pedir('/')).headers.get('content-security-policy')!;
    expect(csp.split('; ').find((d) => d.startsWith('frame-src'))).toBe(
      'frame-src https://proyecto.firebaseapp.com https://challenges.cloudflare.com https://www.youtube-nocookie.com https://www.tiktok.com https://www.instagram.com https://www.facebook.com https://drive.google.com',
    );
  });

  test('el HTML pide no transformarse, para que Cloudflare no inyecte su analítica', async () => {
    expect((await pedir('/')).headers.get('cache-control')).toContain('no-transform');
  });
});
