import { Check, Clock, EyeOff, X } from 'lucide-react';
import type { EstadoCita } from '../../api/tipos';

const ESTADOS = {
  reservada: { texto: 'Por confirmar', Icono: Clock, color: 'text-alerta' },
  confirmada: { texto: 'Confirmada', Icono: Check, color: 'text-suave' },
  completada: { texto: 'Atendida', Icono: Check, color: 'text-bien' },
  no_asistio: { texto: 'No asistió', Icono: EyeOff, color: 'text-peligro' },
  cancelada: { texto: 'Cancelada', Icono: X, color: 'text-suave' },
};

function Marca({ texto, Icono, color }: (typeof ESTADOS)[EstadoCita]) {
  return (
    <span
      className={`inline-flex items-center gap-1 self-start rounded-full border-2 border-current px-2 text-xs leading-5 font-bold whitespace-nowrap ${color}`}
    >
      <Icono aria-hidden size={12} />
      {texto}
    </span>
  );
}

export function InsigniaCita({ estado }: { estado: EstadoCita }) {
  return <Marca {...ESTADOS[estado]} />;
}

/** La cita quedó dentro de un permiso y nadie la ha resuelto. */
export function InsigniaPermiso() {
  return <Marca texto="En permiso" Icono={Clock} color="text-alerta" />;
}
