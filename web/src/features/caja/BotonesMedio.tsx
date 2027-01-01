import { Check } from 'lucide-react';
import type { Medio } from '../../api/tipos';
import { MEDIOS } from './medios';

export function BotonesMedio({
  elegido,
  ocupado,
  elegir,
}: {
  elegido?: Medio | null;
  ocupado: boolean;
  elegir: (medio: Medio) => void;
}) {
  return (
    <div role="group" aria-label="Medio de pago" className="grid grid-cols-2 gap-2">
      {MEDIOS.map(([medio, nombre]) => (
        <button
          key={medio}
          type="button"
          className="boton aria-pressed:border-texto aria-pressed:bg-texto aria-pressed:text-fondo"
          aria-pressed={elegido === medio}
          disabled={ocupado}
          onClick={() => elegir(medio)}
        >
          {elegido === medio && <Check aria-hidden size={16} />}
          {nombre}
        </button>
      ))}
    </div>
  );
}
