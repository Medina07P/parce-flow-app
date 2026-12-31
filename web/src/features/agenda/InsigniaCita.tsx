import { Check, Clock, CloudUpload, EyeOff, UserCheck, X } from 'lucide-react';
import type { EstadoCita } from '../../api/tipos';
import { veces } from './textos';

const ESTADOS = {
  reservada: { texto: 'Por confirmar', Icono: Clock, color: 'insignia-aviso' },
  confirmada: { texto: 'Confirmada', Icono: Check, color: 'text-suave' },
  completada: { texto: 'Atendida', Icono: Check, color: 'text-bien' },
  no_asistio: { texto: 'No asistió', Icono: EyeOff, color: 'text-peligro' },
  cancelada: { texto: 'Cancelada', Icono: X, color: 'text-suave' },
};

/** Una insignia: icono y texto. Con `larga`, el texto puede pasar de línea. */
export function Marca({
  texto,
  Icono,
  color,
  larga,
}: (typeof ESTADOS)[EstadoCita] & { larga?: boolean }) {
  return (
    <span
      className={`inline-flex items-center gap-1 self-start border-2 border-current px-2 text-xs leading-5 font-bold ${larga ? 'rounded-xl break-words' : 'rounded-full whitespace-nowrap'} ${color}`}
    >
      <Icono aria-hidden size={12} className="shrink-0" />
      {texto}
    </span>
  );
}

export function InsigniaCita({ estado }: { estado: EstadoCita }) {
  return <Marca {...ESTADOS[estado]} />;
}

/** La cita quedó dentro de un permiso y nadie la ha resuelto. */
export function InsigniaPermiso() {
  return <Marca texto="En permiso" Icono={Clock} color="insignia-aviso" />;
}

/** Hecho sin conexión: el servidor todavía no lo ha aceptado. */
export function InsigniaPorSubir() {
  return <Marca texto="Por subir" Icono={CloudUpload} color="insignia-aviso" />;
}

/** El cliente lo dijo desde su enlace. Solo cuenta mientras la cita sigue en pie. */
export function InsigniaAsiste({ cita }: { cita: { asiste: boolean; estado: EstadoCita } }) {
  if (!cita.asiste || (cita.estado !== 'reservada' && cita.estado !== 'confirmada')) return null;
  return <Marca texto="Confirmó que asiste" Icono={UserCheck} color="text-bien" />;
}

/** Faltas anteriores del cliente. Solo importa mientras la cita sigue en pie. */
export function InsigniaFaltas({
  cita,
  larga,
}: {
  cita: { inasistencias: number; estado: EstadoCita };
  larga?: boolean;
}) {
  // Una copia guardada antes de este dato no lo trae.
  if (!cita.inasistencias || (cita.estado !== 'reservada' && cita.estado !== 'confirmada')) {
    return null;
  }
  const cuantas = larga ? veces(cita.inasistencias) : cita.inasistencias;
  return <Marca texto={`No asistió ${cuantas}`} Icono={EyeOff} color="text-peligro" />;
}
