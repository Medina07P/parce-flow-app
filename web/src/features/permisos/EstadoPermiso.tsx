import { Check, CirclePause, Clock, X } from 'lucide-react';
import type { Permiso } from '../../api/tipos';

const ESTADOS = {
  pendiente: [Clock, 'Pendiente', 'insignia-aviso'],
  aprobado: [Check, 'Aprobado', 'text-bien'],
  rechazado: [X, 'Rechazado', 'text-peligro'],
  anulado: [CirclePause, 'Anulado', 'text-suave'],
} as const;

export function EstadoPermiso({ estado }: { estado: Permiso['estado'] }) {
  const [Icono, texto, color] = ESTADOS[estado];
  return (
    <span
      className={`inline-flex items-center gap-1 rounded-full border-2 border-current px-2 text-xs font-bold ${color}`}
    >
      <Icono aria-hidden size={12} />
      {texto}
    </span>
  );
}
