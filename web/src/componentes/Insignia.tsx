import { CircleCheck, Clock, Lock, TriangleAlert } from 'lucide-react';
import type { Estado } from '../api/tipos';

const ESTADOS = {
  al_dia: { texto: 'Al día', Icono: CircleCheck, color: 'text-bien' },
  en_gracia: { texto: 'En gracia', Icono: Clock, color: 'insignia-aviso' },
  vencida: { texto: 'Vencida', Icono: TriangleAlert, color: 'text-peligro' },
  suspendida: { texto: 'Suspendida', Icono: Lock, color: 'text-peligro' },
};

export function Insignia({ estado }: { estado: Estado }) {
  const { texto, Icono, color } = ESTADOS[estado];
  return (
    <span
      className={`inline-flex items-center gap-1 rounded-full border-2 border-current px-3 py-1 text-sm font-bold whitespace-nowrap ${color}`}
    >
      <Icono aria-hidden size={16} />
      {texto}
    </span>
  );
}
