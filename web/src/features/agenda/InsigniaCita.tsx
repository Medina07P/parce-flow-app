import { Check, Clock, EyeOff, X } from 'lucide-react';
import type { EstadoCita } from '../../api/tipos';

const ESTADOS = {
  reservada: { texto: 'Por confirmar', Icono: Clock, color: 'text-alerta' },
  confirmada: { texto: 'Confirmada', Icono: Check, color: 'text-suave' },
  completada: { texto: 'Atendida', Icono: Check, color: 'text-bien' },
  no_asistio: { texto: 'No asistió', Icono: EyeOff, color: 'text-peligro' },
  cancelada: { texto: 'Cancelada', Icono: X, color: 'text-suave' },
};

export function InsigniaCita({ estado }: { estado: EstadoCita }) {
  const { texto, Icono, color } = ESTADOS[estado];
  return (
    <span
      className={`inline-flex items-center gap-1 self-start rounded-full border-2 border-current px-2 text-xs leading-5 font-bold whitespace-nowrap ${color}`}
    >
      <Icono aria-hidden size={12} />
      {texto}
    </span>
  );
}
