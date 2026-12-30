import { CalendarDays, CirclePause, Clock, KeyRound, User } from 'lucide-react';
import type { Barbero } from '../../api/tipos';

/** Lo que más urge saber de un barbero: desactivado, sin horario o en qué va su acceso. */
export function EstadoBarbero({ barbero: { activo, acceso, horario } }: { barbero: Barbero }) {
  const [Icono, texto, color] = !activo
    ? [CirclePause, 'Desactivado', 'text-suave']
    : horario.length === 0
      ? [CalendarDays, 'Sin horario', 'insignia-aviso']
      : !acceso
        ? [User, 'Sin acceso', 'text-suave']
        : acceso.activo
          ? [KeyRound, 'Con acceso', 'text-bien']
          : [Clock, 'Invitado', 'insignia-aviso'];
  return (
    <span
      className={`inline-flex items-center gap-1 rounded-full border-2 border-current px-2 text-xs font-bold ${color}`}
    >
      <Icono aria-hidden size={12} />
      {texto}
    </span>
  );
}
