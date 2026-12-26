import type { CitaAgenda, ColumnaAgenda } from '../../api/tipos';
import { hora12 } from '../horario/horas';
import { minutos, textoHora } from './textos';

/** Cada cuánto se sugiere una hora. */
const SEPARACION = 30;

interface Tramo {
  desde: string;
  hasta: string;
}

const pisa = (inicio: number, fin: number, t: Tramo) =>
  inicio < minutos(t.hasta) && fin > minutos(t.desde);

const reloj = (m: number) => hora12(textoHora(m));

const rango = (t: Tramo) => `${hora12(t.desde)} a ${hora12(t.hasta)}`;

/** «p. m.» ya trae el punto que cierra la frase. */
export const frase = (texto: string) => (texto.endsWith('.') ? texto : `${texto}.`);

export type Problema = { grave: string } | { aviso: string } | null;

/** Lo que impide (`grave`) o conviene revisar (`aviso`) de una hora. `sin` es la cita que se mueve. */
export function problema(
  barbero: ColumnaAgenda,
  citas: CitaAgenda[],
  inicio: number,
  duracion: number,
  sin?: string,
): Problema {
  if (inicio % 5) return { grave: 'La hora va de 5 en 5 minutos.' };
  const fin = inicio + duracion;
  const cruce = citas.find(
    (c) =>
      c.id !== sin &&
      c.barbero_id === barbero.id &&
      c.estado !== 'cancelada' &&
      inicio < minutos(c.hora) + c.duracion_min &&
      fin > minutos(c.hora),
  );
  if (cruce) {
    const desde = minutos(cruce.hora);
    return {
      grave: `Se cruza con ${cruce.nombre}, ${reloj(desde)} a ${reloj(desde + cruce.duracion_min)}`,
    };
  }
  const permiso = barbero.permisos.find((p) => pisa(inicio, fin, p));
  if (permiso) {
    const todoElDia = permiso.desde === '00:00' && permiso.hasta === '24:00';
    return {
      aviso: todoElDia
        ? `${barbero.nombre} tiene permiso ese día.`
        : frase(`${barbero.nombre} tiene permiso de ${rango(permiso)}`),
    };
  }
  const { descanso, turnos } = barbero;
  if (descanso && pisa(inicio, fin, descanso)) {
    return { aviso: frase(`Cae en el descanso de ${barbero.nombre}, ${rango(descanso)}`) };
  }
  if (turnos.some((t) => inicio >= minutos(t.desde) && fin <= minutos(t.hasta))) return null;
  if (!turnos.length) return { aviso: `${barbero.nombre} no trabaja este día.` };
  const jornada = { desde: turnos[0].desde, hasta: turnos[turnos.length - 1].hasta };
  return { aviso: frase(`Queda fuera del horario de ${barbero.nombre}, ${rango(jornada)}`) };
}

/** Inicios libres donde cabe el servicio, desde `desde` y separados al menos media hora. */
export function horasSugeridas(
  barbero: ColumnaAgenda,
  citas: CitaAgenda[],
  duracion: number,
  desde: number,
  sin?: string,
): number[] {
  const libres: number[] = [];
  for (let m = Math.ceil(desde / 5) * 5; m + duracion <= 1440; m += 5) {
    const separada = !libres.length || m - libres[libres.length - 1] >= SEPARACION;
    if (separada && !problema(barbero, citas, m, duracion, sin)) libres.push(m);
  }
  return libres;
}
