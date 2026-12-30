// @vitest-environment node
import { afterEach, describe, expect, test, vi } from 'vitest';
import worker from './index';

const env = {
  API_URL: 'https://api.ejemplo.run.app',
  PROXY_SECRETO: 'secreto',
  FIREBASE_AUTH_DOMAIN: 'proyecto.firebaseapp.com',
  ASSETS: {
    fetch: async () =>
      new Response('<html><head><title>parce-flow</title></head></html>', {
        headers: { 'content-type': 'text/html; charset=utf-8', etag: '"1"' },
      }),
  },
};

const PORTADA = {
  nombre: 'El "Corte" <b>',
  recibe_reservas: true,
  barberos: [{ nombre: 'Juan', identificador: 'juan', foto: 'abc.jpg' }],
};

afterEach(() => vi.unstubAllGlobals());

function api(cuerpo: unknown = PORTADA, status = 200) {
  const llamada = vi.fn<typeof fetch>(async () => new Response(JSON.stringify(cuerpo), { status }));
  vi.stubGlobal('fetch', llamada);
  return llamada;
}

const pedir = (ruta: string, agente = 'WhatsApp/2.23') =>
  worker.fetch(
    new Request(`https://parceflow.com${ruta}`, { headers: { 'user-agent': agente } }),
    env,
  );

describe('vista previa', () => {
  test('la del barbero lleva su nombre y su foto, escapados', async () => {
    api();
    const html = await (await pedir('/b/el-corte/con/juan')).text();
    expect(html).toContain('property="og:title" content="Juan · El &quot;Corte&quot; &lt;b&gt;"');
    expect(html).toContain('content="https://parceflow.com/v1/fotos/abc.jpg"');
    expect(html).not.toContain('<b>');
  });

  test('la de reservas lleva el nombre de la barbería', async () => {
    api();
    const html = await (await pedir('/b/el-corte')).text();
    expect(html).toContain('content="Reserva tu cita en línea."');
  });

  test('lleva la portada y la descripción de la barbería, escapadas', async () => {
    api({ ...PORTADA, portada: 'p.jpg', logo: 'l.jpg', descripcion: 'Sin "afán" <i>' });
    const html = await (await pedir('/b/el-corte')).text();
    expect(html).toContain('content="https://parceflow.com/v1/fotos/p.jpg"');
    expect(html).toContain('content="Sin &quot;afán&quot; &lt;i&gt;"');
  });

  test('sin portada va el logo', async () => {
    api({ ...PORTADA, portada: null, logo: 'l.jpg', descripcion: '' });
    const html = await (await pedir('/b/el-corte')).text();
    expect(html).toContain('content="https://parceflow.com/v1/fotos/l.jpg"');
    expect(html).toContain('content="Reserva tu cita en línea."');
  });

  test('el barbero conserva su foto; sin ella, la de la barbería', async () => {
    api({ ...PORTADA, portada: 'p.jpg' });
    expect(await (await pedir('/b/el-corte/con/juan')).text()).toContain('/v1/fotos/abc.jpg');
    api({ ...PORTADA, portada: 'p.jpg', barberos: [{ ...PORTADA.barberos[0], foto: null }] });
    const html = await (await pedir('/b/el-corte/con/juan')).text();
    expect(html).toContain('/v1/fotos/p.jpg');
    expect(html).toContain('content="Mira su perfil y reserva."');
  });

  test('a una persona no se le hace esperar', async () => {
    const llamada = api();
    await pedir('/b/el-corte', 'Mozilla/5.0 (Linux; Android 14) Chrome/140');
    expect(llamada).not.toHaveBeenCalled();
  });

  test.each(['/b/el-corte/panel', '/entrar', '/'])('no toca %s', async (ruta) => {
    const llamada = api();
    await pedir(ruta);
    expect(llamada).not.toHaveBeenCalled();
  });

  test('si la API falla o el barbero no está, la página va sin ella', async () => {
    api({}, 500);
    expect(await (await pedir('/b/el-corte')).text()).not.toContain('og:');
    api();
    expect(await (await pedir('/b/el-corte/con/nadie')).text()).not.toContain('og:');
  });
});
