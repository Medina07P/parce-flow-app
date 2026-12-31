/** Las fechas de la API son días (`AAAA-MM-DD`): se muestran en UTC para que no se corran. */
function fecha(iso: string, opciones: Intl.DateTimeFormatOptions) {
  return new Intl.DateTimeFormat('es-CO', { ...opciones, timeZone: 'UTC' }).format(new Date(iso));
}

export const larga = (iso: string) =>
  fecha(iso, { day: 'numeric', month: 'long', year: 'numeric' });

export const corta = (iso: string) => fecha(iso, { day: 'numeric', month: 'short' });

export function masDias(iso: string, dias: number) {
  const d = new Date(iso);
  d.setUTCDate(d.getUTCDate() + dias);
  return d.toISOString().slice(0, 10);
}

/** Hoy según el dispositivo. */
export const hoy = () => new Date().toLocaleDateString('en-CA');

export function dinero(valor: number, moneda: string) {
  return new Intl.NumberFormat('es-CO', {
    style: 'currency',
    currency: moneda,
    maximumFractionDigits: 0,
  }).format(valor);
}

export function enlaceDesde(nombre: string) {
  return nombre
    .normalize('NFD')
    .replace(/\p{Diacritic}/gu, '')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 40)
    .replace(/-+$/, '');
}
