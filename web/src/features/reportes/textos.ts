import { diaMes } from '../agenda/textos';

export type Periodo = 'semana' | 'mes';

export function tituloPeriodo(periodo: Periodo, desde: string, hasta: string) {
  if (periodo === 'semana') return `${diaMes(desde)} – ${diaMes(hasta)}`;
  return `${diaMes(desde).split(' ')[1]} ${desde.slice(0, 4)}`;
}

/** «12 % más que la semana pasada»; sin ingresos antes, nada. */
export function comparado(variacion: number | null | undefined, periodo: Periodo, enCurso: boolean) {
  if (variacion === null || variacion === undefined) return '';
  const antes = `${periodo === 'semana' ? 'la semana' : 'el mes'} ${
    !enCurso ? 'anterior' : periodo === 'semana' ? 'pasada' : 'pasado'
  }`;
  if (variacion === 0) return `Igual que ${antes}`;
  return `${Math.abs(variacion)} % ${variacion > 0 ? 'más' : 'menos'} que ${antes}`;
}
