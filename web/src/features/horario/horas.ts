import type { Jornada } from '../../api/tipos';

export const DIAS = ['Lunes', 'Martes', 'Miércoles', 'Jueves', 'Viernes', 'Sábado', 'Domingo'];

/** «19:00» se lee «7:00 p. m.». */
export function hora12(texto: string) {
  const [horas, minutos] = texto.split(':');
  const h = Number(horas);
  return `${h % 12 || 12}:${minutos} ${h < 12 ? 'a. m.' : 'p. m.'}`;
}

export const turno = (j: Jornada) => `${hora12(j.entrada)} a ${hora12(j.salida)}`;

/** Los días que trabaja, como se dirían: «Lunes a sábado» o «Lunes, miércoles y viernes». */
export function resumenSemana(jornadas: Jornada[]) {
  const dias = jornadas.map((j) => j.dia).sort((a, b) => a - b);
  const nombres = dias.map((d, i) => (i ? DIAS[d].toLowerCase() : DIAS[d]));
  if (dias.length > 2 && dias.at(-1)! - dias[0] === dias.length - 1) {
    return `${nombres[0]} a ${nombres.at(-1)}`;
  }
  return nombres.length > 1
    ? `${nombres.slice(0, -1).join(', ')} y ${nombres.at(-1)}`
    : (nombres[0] ?? '');
}

/** El día de hoy según el celular, contado desde el lunes. */
export const hoy = () => (new Date().getDay() + 6) % 7;
