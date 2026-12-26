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

/** Diez dígitos que empiezan por 3 son de Colombia y les falta el indicativo. */
export function enlaceWhatsapp(numero: string, texto: string) {
  const completo = numero.length === 10 && numero.startsWith('3') ? `57${numero}` : numero;
  return `https://wa.me/${completo}?text=${encodeURIComponent(texto)}`;
}

/** Un evento `.ics` para el calendario del celular. */
export function calendario(cita: CitaCreada, barberia: string) {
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
    `DESCRIPTION:${escapar(`Con ${cita.barbero}`)}`,
    'END:VEVENT',
    'END:VCALENDAR',
    '',
  ].join('\r\n');
}

/** UUID v4. `randomUUID` solo existe en contextos seguros (https o localhost). */
export function claveNueva() {
  if (crypto.randomUUID) return crypto.randomUUID();
  const b = crypto.getRandomValues(new Uint8Array(16));
  b[6] = (b[6] & 0x0f) | 0x40;
  b[8] = (b[8] & 0x3f) | 0x80;
  const h = [...b].map((x) => x.toString(16).padStart(2, '0')).join('');
  return `${h.slice(0, 8)}-${h.slice(8, 12)}-${h.slice(12, 16)}-${h.slice(16, 20)}-${h.slice(20)}`;
}
