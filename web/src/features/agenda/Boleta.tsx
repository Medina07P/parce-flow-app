import { Check, CircleAlert, Clock } from 'lucide-react';
import type { ErrorApi } from '../../api/cliente';
import { Mensaje } from '../../componentes/Mensaje';
import { hora12 } from '../horario/horas';
import type { Problema } from './agendar';
import { textoHora } from './textos';

interface Props {
  /** El del barbero; sin él todavía no hay banca de color. */
  color?: string;
  minuto: number | null;
  nombre: string;
  detalle: string;
  cuando: string;
  problema: Problema;
  boton: string;
  enviando: boolean;
  error: ErrorApi | null;
  /** El formulario va en dos columnas en pantallas anchas. */
  ancha: boolean;
}

/** El pie del formulario: la cita como va a quedar en la agenda, y el botón que la guarda. */
export function Boleta(props: Props) {
  const { minuto, problema, enviando } = props;
  const [hora, ...franja] =
    minuto === null ? ['--:--', 'hora'] : hora12(textoHora(minuto)).split(' ');
  const grave = problema && 'grave' in problema;
  const Icono = grave ? CircleAlert : Clock;

  return (
    <div
      aria-live="polite"
      className={`sticky bottom-0 z-10 -mx-4 -mb-8 grid gap-2.5 border-t border-borde shadow-[0_-2px_10px_rgb(20_20_20/0.08)] bg-superficie px-4 pt-3 pb-[calc(0.75rem+env(safe-area-inset-bottom))] [@media(max-height:500px)]:static ${props.ancha ? 'min-[900px]:col-span-2 min-[900px]:grid-cols-[minmax(0,1fr)_20rem] min-[900px]:items-center' : ''}`}
    >
      <div className="flex min-h-14 items-stretch gap-3">
        <span
          className={`grid w-17 shrink-0 place-content-center justify-items-center rounded-[11px] tabular-nums transition-colors ${props.color ? 'text-[#16213a]' : 'bg-borde text-texto'}`}
          style={props.color ? { background: props.color } : undefined}
        >
          <b className="font-titulo text-xl leading-none font-extrabold">{hora}</b>
          <span className="text-xs font-bold whitespace-nowrap">{franja.join(' ')}</span>
        </span>
        <span className="flex min-w-0 flex-col justify-center">
          <b className="font-titulo text-[1.05rem] leading-tight font-extrabold break-words">
            {props.nombre}
          </b>
          <span className="text-sm break-words text-suave">{props.detalle}</span>
          <span className="text-sm break-words text-suave">{props.cuando}</span>
        </span>
      </div>
      {problema && (
        <p
          className={`flex gap-1.5 text-sm leading-snug font-bold ${props.ancha ? 'min-[900px]:row-start-2' : ''} ${grave ? 'text-peligro' : 'text-alerta'}`}
        >
          <Icono aria-hidden size={16} className="mt-0.5 shrink-0" />
          {'grave' in problema ? problema.grave : problema.aviso}
        </p>
      )}
      <div
        className={`space-y-2 ${props.ancha ? 'min-[900px]:col-start-2 min-[900px]:row-span-2 min-[900px]:row-start-1' : ''}`}
      >
        <Mensaje error={props.error} />
        <button
          type="submit"
          className="boton-principal h-auto w-full py-2 whitespace-normal"
          disabled={enviando}
        >
          <Check aria-hidden size={18} className="shrink-0" />
          {enviando ? 'Guardando…' : props.boton}
        </button>
      </div>
    </div>
  );
}
