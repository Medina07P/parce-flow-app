import type { CitaCreada } from '../../api/tipos';

const CORTOS = ['Dom', 'Lun', 'Mar', 'Mié', 'Jue', 'Vie', 'Sáb'];
const LARGOS = ['domingo', 'lunes', 'martes', 'miércoles', 'jueves', 'viernes', 'sábado'];
const MESES = [
  'enero',
  'febrero',
  'marzo',
  'abril',
  'mayo',
  'junio',
  'julio',
  'agosto',
  'septiembre',
  'octubre',
  'noviembre',
  'diciembre',
];
const DIAS_ADELANTE = 45;

export interface DiaReservable {
  fecha: string;
  corto: string;
  numero: number;
  largo: string;
  mes: string;
}

const conMayuscula = (texto: string) => texto[0].toUpperCase() + texto.slice(1);

/** Se cuenta en UTC para que la zona del celular no corra los días. */
function leer(fecha: string) {
  return new Date(`${fecha}T00:00:00Z`);
}

export function fechaLarga(fecha: string) {
  const d = leer(fecha);
  return conMayuscula(`${LARGOS[d.getUTCDay()]} ${d.getUTCDate()} de ${MESES[d.getUTCMonth()]}`);
}

export function diaCorto(fecha: string) {
  const d = leer(fecha);
  return `${CORTOS[d.getUTCDay()].toLowerCase()} ${d.getUTCDate()}`;
}

/** Hoy (en la zona de la barbería) y los 45 días siguientes. */
export function diasDesde(hoy: string): DiaReservable[] {
  return Array.from({ length: DIAS_ADELANTE + 1 }, (_, i) => {
    const d = leer(hoy);
    d.setUTCDate(d.getUTCDate() + i);
    const fecha = d.toISOString().slice(0, 10);
    return {
      fecha,
      corto: i === 0 ? 'Hoy' : CORTOS[d.getUTCDay()],
      numero: d.getUTCDate(),
      largo: fechaLarga(fecha),
      mes: MESES[d.getUTCMonth()],
    };
  });
}

/** «Diciembre, enero y febrero». */
export function meses(dias: DiaReservable[]) {
  const unicos = [...new Set(dias.map((d) => d.mes))];
  const lista =
    unicos.length > 1 ? `${unicos.slice(0, -1).join(', ')} y ${unicos.at(-1)}` : unicos[0];
  return conMayuscula(lista);
}

export function porJornada(horas: string[]) {
  const grupos = [
    { titulo: 'Mañana', horas: horas.filter((h) => h < '12:00') },
    { titulo: 'Tarde', horas: horas.filter((h) => h >= '12:00') },
  ] as const;
  return grupos.filter((g) => g.horas.length > 0);
}

export function pesos(valor: number, moneda: string) {
  return new Intl.NumberFormat('es-CO', {
    style: 'currency',
    currency: moneda,
    maximumFractionDigits: 0,
  }).format(valor);
}

/** Un evento `.ics` para el calendario del celular. */
export function calendario(
  cita: Pick<CitaCreada, 'inicio_utc' | 'duracion_min' | 'servicio' | 'barbero'>,
  barberia: string,
  enlace: string,
) {
  const marca = (d: Date) => d.toISOString().replace(/[-:]|\.\d{3}/g, '');
  const escapar = (texto: string) => texto.replace(/[\\;,]/g, '\\$&').replace(/\n/g, '\\n');
  const inicio = new Date(cita.inicio_utc);
  const fin = new Date(inicio.getTime() + cita.duracion_min * 60_000);
  return [
    'BEGIN:VCALENDAR',
    'VERSION:2.0',
    'PRODID:-//parce-flow//ES',
    'BEGIN:VEVENT',
    `UID:${marca(inicio)}-${Math.round(inicio.getTime() / 1000)}@parce-flow`,
    `DTSTAMP:${marca(inicio)}`,
    `DTSTART:${marca(inicio)}`,
    `DTEND:${marca(fin)}`,
    `SUMMARY:${escapar(`${cita.servicio} en ${barberia}`)}`,
    `DESCRIPTION:${escapar(`Con ${cita.barbero}\nConfirma o cancela: ${enlace}`)}`,
    'END:VEVENT',
    'END:VCALENDAR',
    '',
  ].join('\r\n');
}

/** Los mismos topes del servidor. */
export const MAX_SERVICIOS = 4;
const MAX_MINUTOS = 480;

/** Lo que dura y cuesta lo elegido. */
export function totales(elegidos: { duracion_min: number; precio: number }[]) {
  return elegidos.reduce(
    (t, s) => ({ duracion_min: t.duracion_min + s.duracion_min, precio: t.precio + s.precio }),
    { duracion_min: 0, precio: 0 },
  );
}

/** ¿Ya no se puede marcar otro así? */
export function noCabe(elegidos: { duracion_min: number }[], otro: { duracion_min: number }) {
  const minutos = elegidos.reduce((t, s) => t + s.duracion_min, otro.duracion_min);
  return elegidos.length >= MAX_SERVICIOS || minutos > MAX_MINUTOS;
}
