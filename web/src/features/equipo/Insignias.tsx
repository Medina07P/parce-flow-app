import { CirclePause, Clock, KeyRound, User } from 'lucide-react';
import type { Barbero } from '../../api/tipos';

/** En qué está el acceso de un barbero, o que está desactivado. */
export function EstadoBarbero({ barbero: { activo, acceso } }: { barbero: Barbero }) {
  const [Icono, texto, color] = !activo
    ? [CirclePause, 'Desactivado', 'text-suave']
    : !acceso
      ? [User, 'Sin acceso', 'text-suave']
      : acceso.activo
        ? [KeyRound, 'Con acceso', 'text-bien']
        : [Clock, 'Invitado', 'text-alerta'];
  return (
    <span
      className={`inline-flex items-center gap-1 rounded-full border-2 border-current px-2 text-xs font-bold ${color}`}
    >
      <Icono aria-hidden size={12} />
      {texto}
    </span>
  );
}
