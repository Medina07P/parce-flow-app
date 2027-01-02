import { ErrorApi } from '../api/cliente';

/** Los mismos topes y tachados que el servidor (spec 28). */
const MAXIMO = 10;
const SIN_RED = /failed to fetch|load failed|networkerror|network-request-failed/i;
const enviados = new Set<string>();
let patron: (ruta: string) => string = () => '*';

export function tachar(texto: string): string {
  return texto
    .replace(/(\/[^\s)?#]*)[?#][^\s)]*/g, '$1')
    .replace(/[\w.%+-]+@[\w-]+(\.[\w-]+)+/g, '[correo]')
    .replace(/\+?\d(?:[ .-]?\d){6,}/g, '[número]');
}

function equipo(agente = navigator.userAgent): string {
  const sistema =
    ['Android', 'iPhone', 'iPad', 'Windows', 'Mac', 'Linux'].find((s) => agente.includes(s)) ??
    'Otro';
  const navegador =
    (
      [
        [/Edg/, 'Edge'],
        [/SamsungBrowser/, 'Samsung'],
        [/Firefox|FxiOS/, 'Firefox'],
        [/Chrome|CriOS/, 'Chrome'],
        [/Safari/, 'Safari'],
      ] as const
    ).find(([marca]) => marca.test(agente))?.[1] ?? 'Otro';
  return `${sistema}, ${navegador}`;
}

/** Solo para las pruebas. */
export function reiniciar(): void {
  enviados.clear();
  patron = () => '*';
}

export function anotarError(error: unknown): void {
  try {
    if (error instanceof ErrorApi || !navigator.onLine) return;
    const { name = '', message = '', stack = '' } = (error ?? {}) as Partial<Error>;
    const texto = message || String(error);
    if (name === 'AbortError' || name === 'TimeoutError' || SIN_RED.test(texto)) return;
    if (texto === 'Script error.' || stack.includes('extension://')) return;
    const mensaje = tachar(name ? `${name}: ${texto}` : texto).slice(0, 300);
    const pantalla = patron(window.location.pathname);
    const huella = `${pantalla} ${mensaje}`;
    if (enviados.has(huella) || enviados.size >= MAXIMO) return;
    enviados.add(huella);
    const version = String(import.meta.env.VITE_VERSION || 'local').slice(0, 12);
    // Si no llega, se descarta: ni se reintenta ni se encola.
    void fetch('/v1/publico/errores', {
      method: 'POST',
      keepalive: true,
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        mensaje,
        traza: tachar(stack).slice(0, 2000),
        pantalla,
        version,
        equipo: equipo(),
      }),
    }).catch(() => {});
  } catch {
    // Anotar un fallo nunca puede provocar otro.
  }
}

export function escucharErrores(de: (ruta: string) => string): void {
  patron = de;
  window.addEventListener('error', (e) => anotarError(e.error ?? new Error(e.message)));
  window.addEventListener('unhandledrejection', (e) => anotarError(e.reason));
}
