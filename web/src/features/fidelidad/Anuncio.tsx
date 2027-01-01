import { Gift } from 'lucide-react';
import { premioEnPalabras } from './textos';

/** El programa de la barbería, antes de reservar. */
export function Anuncio({ cortes, descuento }: { cortes: number; descuento: number }) {
  return (
    <p className="flex gap-3 rounded-2xl border-2 border-borde bg-superficie px-4 py-3">
      <Gift aria-hidden size={20} className="mt-0.5 shrink-0" />
      <span>
        <b>
          Junta {cortes} visitas y gana {premioEnPalabras(descuento)}.
        </b>
        <span className="block text-sm text-suave">Aplica para algunos servicios.</span>
      </span>
    </p>
  );
}
