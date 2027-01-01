/** Lo que manda Chrome cuando deja instalar; no está en los tipos del navegador. */
interface Permiso extends Event {
  prompt(): Promise<unknown>;
}

export type Modo = 'cuadro' | 'iphone' | 'android' | 'dentro' | null;

let permiso: Permiso | null = null;
let instalada = false;
const oyentes = new Set<() => void>();
const avisar = () => oyentes.forEach((oyente) => oyente());

function guardar(evento: Event) {
  // Sin el aviso del navegador: la app lo ofrece con su propio botón.
  evento.preventDefault();
  permiso = evento as Permiso;
  instalada = false;
  avisar();
}

/** Dónde abre el icono de la app instalada desde una barbería o una cita. */
export const INICIO = 'instalar:inicio';
export const vuelveA = (ruta: string) => /^\/(b\/|c#)/.test(ruta);

export function esIPhone() {
  const agente = navigator.userAgent;
  // El iPad se presenta como un Mac con pantalla táctil.
  return /iPhone|iPad|iPod/.test(agente) || (/Macintosh/.test(agente) && navigator.maxTouchPoints > 1);
}

function yaInstalada() {
  const ruta = window.location.pathname + window.location.hash;
  if (vuelveA(ruta)) localStorage.setItem(INICIO, ruta);
  else localStorage.removeItem(INICIO);
  permiso = null;
  instalada = true;
  avisar();
}

/** Se llama al arrancar: el permiso llega una vez y antes de que haya botones. */
export function escucharInstalacion() {
  window.addEventListener('beforeinstallprompt', guardar);
  window.addEventListener('appinstalled', yaInstalada);
}

export function olvidarInstalacion() {
  window.removeEventListener('beforeinstallprompt', guardar);
  window.removeEventListener('appinstalled', yaInstalada);
  permiso = null;
  instalada = false;
}

export function suscribir(oyente: () => void) {
  oyentes.add(oyente);
  return () => void oyentes.delete(oyente);
}

/** Qué se le puede ofrecer a este navegador; `null`, nada. */
export function modo(): Modo {
  const abiertaComoApp =
    window.matchMedia?.('(display-mode: standalone)').matches ||
    (navigator as { standalone?: boolean }).standalone === true;
  if (instalada || abiertaComoApp) return null;
  const agente = navigator.userAgent;
  // Los navegadores de dentro de otra app no instalan.
  if (/FBAN|FBAV|Instagram|WhatsApp|TikTok|musical_ly|Line\/|; wv\)/.test(agente)) return 'dentro';
  if (permiso) return 'cuadro';
  if (esIPhone()) return 'iphone';
  return /Android/.test(agente) ? 'android' : null;
}

/** Abre el cuadro del navegador. El permiso sirve una sola vez. */
export async function pedirInstalacion() {
  const actual = permiso;
  permiso = null;
  try {
    await actual?.prompt();
  } finally {
    avisar();
  }
}
