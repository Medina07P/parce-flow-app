import type { Permiso } from '../../api/tipos';
import { otroDia } from '../agenda/textos';
import { DIAS, hora12 } from '../horario/horas';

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

/** «2027-01-08» es un día del calendario, sin zona horaria. */
function partes(fecha: string) {
  const [ano, mes, dia] = fecha.split('-').map(Number);
  const semana = (new Date(ano, mes - 1, dia).getDay() + 6) % 7;
  return { dia, mes: MESES[mes - 1], semana: DIAS[semana] };
}

/** «Sábado 10 de enero». */
export function diaLargo(fecha: string) {
  const { semana, dia, mes } = partes(fecha);
  return `${semana} ${dia} de ${mes}`;
}

/** «hoy», «mañana» o «sábado 10 de enero», visto desde `hoy`. */
export function diaCerca(fecha: string, hoy: string) {
  if (fecha === hoy) return 'hoy';
  return fecha === otroDia(hoy, 1) ? 'mañana' : diaLargo(fecha).toLowerCase();
}

export function cuando({ desde, hasta, hora_desde, hora_hasta }: Permiso) {
  const a = partes(desde);
  const b = partes(hasta);
  let fecha = diaLargo(desde);
  if (desde !== hasta) {
    const inicio = desde.slice(0, 7) === hasta.slice(0, 7) ? a.dia : `${a.dia} de ${a.mes}`;
    fecha = `Del ${inicio} al ${b.dia} de ${b.mes}`;
  }
  return hora_desde && hora_hasta
    ? `${fecha}, ${hora12(hora_desde)} a ${hora12(hora_hasta)}`
    : fecha;
}

const dos = (n: number) => String(n).padStart(2, '0');

/** Cuándo pasó algo, en la hora del celular: «26 de diciembre, 10:12 a. m.». */
export function momento(instante: string) {
  const d = new Date(instante);
  return `${d.getDate()} de ${MESES[d.getMonth()]}, ${hora12(`${d.getHours()}:${dos(d.getMinutes())}`)}`;
}

export function fechaDeHoy() {
  const d = new Date();
  return `${d.getFullYear()}-${dos(d.getMonth() + 1)}-${dos(d.getDate())}`;
}

/** Lo que espera respuesta, lo aprobado que no ha terminado y lo demás, de lo reciente a lo viejo. */
export function agrupar(permisos: Permiso[], hoy: string) {
  const porResponder = permisos.filter((p) => p.estado === 'pendiente');
  const proximos = permisos.filter((p) => p.estado === 'aprobado' && p.hasta >= hoy);
  const anteriores = permisos
    .filter((p) => !porResponder.includes(p) && !proximos.includes(p))
    .sort((a, b) => b.desde.localeCompare(a.desde));
  return { porResponder, proximos, anteriores };
}
