import type { CitaAgenda, ColumnaAgenda, DiaAgenda, Permiso } from '../../api/tipos';
import { minutos, textoHora } from '../agenda/textos';
import { hora12 } from '../horario/horas';

type Tramo = [number, number];

/** Los turnos de hoy sin los ratos de permiso. */
function libres({ turnos, permisos }: ColumnaAgenda): Tramo[] {
  return permisos.reduce<Tramo[]>(
    (tramos, p) => {
      const desde = minutos(p.desde);
      const hasta = minutos(p.hasta);
      return tramos.flatMap(([a, b]): Tramo[] =>
        (
          [
            [a, Math.min(b, desde)],
            [Math.max(a, hasta), b],
          ] as Tramo[]
        ).filter(([i, f]) => f - i > 1),
      );
    },
    turnos.map((t): Tramo => [minutos(t.desde), minutos(t.hasta)]),
  );
}

const hora = (m: number) => hora12(textoHora(m));

export function estadoDelDia(dia: DiaAgenda): string {
  const tramos = dia.barberos.flatMap(libres);
  if (!tramos.length) return 'Cerrado hoy';
  const ahora = minutos(dia.ahora);
  if (tramos.some(([a, b]) => a <= ahora && ahora < b)) {
    // La pausa del almuerzo no cuenta como cierre: se dice a qué hora termina el día.
    return `Abierto · cierra ${hora(Math.max(...tramos.map(([, b]) => b)))}`;
  }
  const despues = tramos.map(([a]) => a).filter((a) => a > ahora);
  return despues.length ? `Abre a las ${hora(Math.min(...despues))}` : 'Cerrado por hoy';
}

export function disponibles(dia: DiaAgenda) {
  return {
    hoy: dia.barberos.filter((b) => libres(b).length > 0).length,
    total: dia.barberos.length,
  };
}

export function proximaCita(dia: DiaAgenda): { cita: CitaAgenda; barbero: string } | undefined {
  const ahora = minutos(dia.ahora);
  const cita = dia.citas
    .filter((c) => c.estado === 'reservada' || c.estado === 'confirmada')
    .filter((c) => minutos(c.hora) >= ahora)
    .sort((a, b) => a.hora.localeCompare(b.hora))[0];
  if (!cita) return undefined;
  return { cita, barbero: dia.barberos.find((b) => b.id === cita.barbero_id)?.nombre ?? '' };
}

export function proximaAusencia(permisos: Permiso[], hoy: string): Permiso | undefined {
  return permisos
    .filter((p) => p.estado === 'aprobado' && !p.anulado_en && p.hasta >= hoy)
    .sort((a, b) => a.desde.localeCompare(b.desde))[0];
}
