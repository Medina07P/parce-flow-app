import type { CitaAgenda, DiaAgenda, EstadoCita } from '../../api/tipos';

/** «14:30» son 870 minutos desde la medianoche. */
export function minutos(hora: string) {
  const [h, m] = hora.split(':').map(Number);
  return h * 60 + m;
}

export const textoHora = (m: number) =>
  `${String(Math.floor(m / 60)).padStart(2, '0')}:${String(m % 60).padStart(2, '0')}`;

/** Menos que esto no alcanza para atender a nadie. */
const HUECO_MINIMO = 20;

/** Lo que salió de terminar antes se muestra aunque sea corto. */
const HUECO_LIBERADO = 10;

/** Lo que la cita ocupa de verdad; una copia guardada antes del dato trae solo la duración. */
export const ocupa = (c: Pick<CitaAgenda, 'duracion_min' | 'ocupa_min'>) =>
  c.ocupa_min ?? c.duracion_min;

export interface Hueco {
  desde: number;
  hasta: number;
}

/** Los tramos libres de cada turno. Una cancelada no ocupa, pero parte el tramo en su hora. */
export function huecos(
  turnos: { desde: string; hasta: string }[],
  citas: Pick<CitaAgenda, 'hora' | 'duracion_min' | 'ocupa_min' | 'estado'>[],
): Hueco[] {
  const ordenadas = [...citas].sort((a, b) => a.hora.localeCompare(b.hora));
  return turnos.flatMap((turno) => {
    const fin = minutos(turno.hasta);
    let desde = minutos(turno.desde);
    const libres: Hueco[] = [];
    let minimo = HUECO_MINIMO;
    const cortar = (hasta: number) => {
      if (hasta - desde >= minimo) libres.push({ desde, hasta });
    };
    for (const cita of ordenadas) {
      const inicio = minutos(cita.hora);
      const dura = cita.estado === 'cancelada' ? 0 : ocupa(cita);
      if (inicio >= fin || inicio + dura < desde) continue;
      cortar(inicio);
      if (inicio + dura >= desde) {
        const liberada = cita.estado !== 'cancelada' && dura < cita.duracion_min;
        minimo = liberada ? HUECO_LIBERADO : HUECO_MINIMO;
      }
      desde = Math.max(desde, inicio + dura);
    }
    cortar(fin);
    return libres;
  });
}

export interface Accion {
  hacia: EstadoCita;
  texto: string;
}

/** El día y la hora en la barbería. */
export type Reloj = Pick<DiaAgenda, 'hoy' | 'ahora'>;

/** Si ya llegó la hora de inicio, en el reloj de la barbería. */
export const yaEmpezo = (cita: CitaAgenda, dia: Reloj) =>
  `${cita.fecha} ${cita.hora}` <= `${dia.hoy} ${dia.ahora}`;

export const puedeConfirmar = (dia: DiaAgenda) => dia.rol === 'dueno' || dia.permisos.confirmar;

/** Los botones de una cita según su estado y quién la mira (spec 07d, §3 y §4). */
export function acciones(cita: CitaAgenda, dia: DiaAgenda): Accion[] {
  const manda = puedeConfirmar(dia);
  const lista: Accion[] = [];
  const poner = (hacia: EstadoCita, texto: string) => lista.push({ hacia, texto });
  switch (cita.estado) {
    case 'reservada':
    case 'confirmada':
      if (cita.estado === 'reservada' && manda) poner('confirmada', 'Confirmar');
      if (yaEmpezo(cita, dia)) {
        poner('completada', 'Atendida');
        poner('no_asistio', 'No asistió');
      }
      if (manda) poner('cancelada', 'Cancelar la cita');
      break;
    case 'cancelada':
      if (manda) poner('confirmada', 'Reactivar');
      break;
    default:
      if (cita.fecha === dia.hoy) poner('confirmada', 'Deshacer');
  }
  return lista;
}

const SEMANA = ['Dom', 'Lun', 'Mar', 'Mié', 'Jue', 'Vie', 'Sáb'];
const MESES = ['ene', 'feb', 'mar', 'abr', 'may', 'jun', 'jul', 'ago', 'sep', 'oct', 'nov', 'dic'];

export const veces = (n: number) => `${n} ${n === 1 ? 'vez' : 'veces'}`;

/** El mismo criterio del servidor: diez dígitos de Colombia, o `+` y el número completo. */
export const celularValido = (texto: string) =>
  /^(3\d{9}|\+[1-9]\d{7,14})$/.test(texto.replace(/[\s()-]/g, ''));

/** Se cuenta en UTC para que la zona del celular no corra los días. */
const leer = (fecha: string) => new Date(`${fecha}T00:00:00Z`);

export function otroDia(fecha: string, n: number) {
  const d = leer(fecha);
  d.setUTCDate(d.getUTCDate() + n);
  return d.toISOString().slice(0, 10);
}

/** «3 ene». */
export const diaMes = (fecha: string) => {
  const d = leer(fecha);
  return `${d.getUTCDate()} ${MESES[d.getUTCMonth()]}`;
};

/** «Hoy, 26 dic». */
export function tituloDia(fecha: string, hoy: string) {
  const d = leer(fecha);
  const cerca = [
    [hoy, 'Hoy'],
    [otroDia(hoy, -1), 'Ayer'],
    [otroDia(hoy, 1), 'Mañana'],
  ].find(([f]) => f === fecha);
  return `${cerca?.[1] ?? SEMANA[d.getUTCDay()]}, ${d.getUTCDate()} ${MESES[d.getUTCMonth()]}`;
}

/** El celular llega como «+573001234567»; se lee mejor sin el indicativo. */
export const celularLegible = (celular: string) => {
  const numero = celular.replace(/\D/g, '');
  return numero.length === 12 && numero.startsWith('57')
    ? `${numero.slice(2, 5)} ${numero.slice(5, 8)} ${numero.slice(8)}`
    : `+${numero}`;
};

/** Los servicios de la cita; una copia guardada antes de la lista solo trae el primero. */
export function serviciosDe(c: CitaAgenda) {
  const { servicio_id: id, servicio: nombre, duracion_min, precio } = c;
  return c.servicios?.length ? c.servicios : [{ id, nombre, duracion_min, precio }];
}

/** «Corte + 1 más», para la tarjeta. */
export function serviciosBreves(c: CitaAgenda) {
  const [primero, ...otros] = serviciosDe(c);
  return otros.length ? `${primero.nombre} + ${otros.length} más` : c.servicio;
}
