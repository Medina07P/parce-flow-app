/** Las etiquetas que leen WhatsApp y compañía al pegar un enlace (spec 12a, §2). */
interface Env {
  API_URL: string;
  PROXY_SECRETO: string;
}

interface Portada {
  nombre: string;
  recibe_reservas: boolean;
  descripcion?: string;
  logo?: string | null;
  portada?: string | null;
  barberos: { nombre: string; identificador: string; foto: string | null }[];
}

const ROBOTS =
  /WhatsApp|facebookexternalhit|Twitterbot|TelegramBot|Slackbot|Discordbot|LinkedInBot/i;
const RUTA = /^\/b\/([a-z0-9-]+)(?:\/con\/([a-z0-9-]+))?\/?$/;

const escapar = (texto: string) =>
  texto.replace(
    /[&<>"']/g,
    (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!,
  );

export async function vistaPrevia(peticion: Request, respuesta: Response, env: Env) {
  const url = new URL(peticion.url);
  const [, slug, identificador] = RUTA.exec(url.pathname) ?? [];
  const esPagina = respuesta.ok && respuesta.headers.get('content-type')?.includes('text/html');
  if (!slug || !esPagina || !ROBOTS.test(peticion.headers.get('user-agent') ?? '')) {
    return respuesta;
  }
  const portada = await leer(slug, peticion, env);
  if (!portada?.recibe_reservas) return respuesta;
  const barbero = portada.barberos.find((b) => b.identificador === identificador);
  if (identificador && !barbero) return respuesta;

  const etiquetas: [string, string][] = [
    ['og:title', barbero ? `${barbero.nombre} · ${portada.nombre}` : portada.nombre],
    [
      'og:description',
      barbero ? 'Mira su perfil y reserva.' : portada.descripcion || 'Reserva tu cita en línea.',
    ],
    ['og:url', `${url.origin}${url.pathname}`],
    ['og:type', 'website'],
  ];
  const imagen = barbero?.foto ?? portada.portada ?? portada.logo;
  if (imagen) etiquetas.push(['og:image', `${url.origin}/v1/fotos/${imagen}`]);
  const meta = etiquetas.map(([p, v]) => `<meta property="${p}" content="${escapar(v)}">`).join('');

  const cabeceras = new Headers(respuesta.headers);
  cabeceras.delete('etag');
  cabeceras.delete('content-length');
  const html = (await respuesta.text()).replace('</head>', () => `${meta}</head>`);
  return new Response(html, { status: respuesta.status, headers: cabeceras });
}

async function leer(slug: string, peticion: Request, env: Env): Promise<Portada | null> {
  try {
    const r = await fetch(new URL(`/v1/publico/barberias/${slug}`, env.API_URL), {
      headers: {
        'x-proxy-secreto': env.PROXY_SECRETO,
        'x-cliente-ip': peticion.headers.get('cf-connecting-ip') ?? '',
      },
      // Alcanza para que Cloud Run despierte; el robot puede esperar.
      signal: AbortSignal.timeout(5000),
    });
    return r.ok ? ((await r.json()) as Portada) : null;
  } catch {
    return null;
  }
}
