import type { CitaAgenda, DiaAgenda } from '../api/tipos';
import { otroDia } from '../features/agenda/textos';
import { claves, guardar, leer, quitar } from './almacen';

const AGENDA = /^(\/barberias\/[^/]+\/agenda)(?:\?fecha=(\d{4}-\d\d-\d\d))?$/;
const OTRAS = /^\/yo$|^\/barberias\/[^/?]+(\/servicios|\/barberos)?$/;

const dos = (n: number) => String(n).padStart(2, '0');

/** El día y la hora del celular, que está donde la barbería. */
export function hoyLocal(ahora = new Date()) {
  return `${ahora.getFullYear()}-${dos(ahora.getMonth() + 1)}-${dos(ahora.getDate())}`;
}

const ahoraLocal = (d = new Date()) => `${dos(d.getHours())}:${dos(d.getMinutes())}`;

const claveDia = (base: string, fecha: string) => `copia:${base}?fecha=${fecha}`;

/** `undefined` si esa respuesta no se guarda. */
function clave(ruta: string) {
  const [, base, fecha] = AGENDA.exec(ruta) ?? [];
  if (base) return claveDia(base, fecha ?? hoyLocal());
  return OTRAS.test(ruta) ? `copia:${ruta}` : undefined;
}

export function guardarCopia(ruta: string, datos: unknown) {
  const [, base] = AGENDA.exec(ruta) ?? [];
  if (!base) {
    const otra = clave(ruta);
    if (otra) guardar(otra, datos);
    return;
  }
  guardar(claveDia(base, (datos as DiaAgenda).fecha), datos);
  const limite = otroDia(hoyLocal(), -1);
  claves()
    .filter((c) => c.startsWith(`copia:${base}?fecha=`) && c.slice(-10) < limite)
    .forEach(quitar);
}

export function leerCopia<T>(ruta: string): T | undefined {
  const c = clave(ruta);
  const datos = c === undefined ? undefined : leer<T>(c);
  if (datos === undefined || !AGENDA.test(ruta)) return datos;
  // «Hoy» y «ahora» son de cuando se guardó: se ponen al día.
  return { ...datos, hoy: hoyLocal(), ahora: ahoraLocal() };
}

export function olvidarCopia(ruta: string) {
  const c = clave(ruta);
  if (c) quitar(c);
}

/** Lo que acaba de subir no debe desaparecer si la señal se va antes de volver a leer. */
export function ponerEnCopia(barberia: string, cita: CitaAgenda) {
  const c = claveDia(`/barberias/${barberia}/agenda`, cita.fecha);
  const dia = leer<DiaAgenda>(c);
  if (!dia) return;
  const citas = [...dia.citas.filter((x) => x.id !== cita.id), cita];
  citas.sort((a, b) => a.hora.localeCompare(b.hora));
  guardar(c, { ...dia, citas });
}
