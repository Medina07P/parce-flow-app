import { hora12 } from '../horario/horas';

/** La hora en píldora; el punto dice de qué barbero es. */
export function HoraPildora({ hora, color }: { hora: string | null; color?: string }) {
  return (
    <span className="inline-flex items-center gap-2 self-start rounded-full bg-superficie-2 px-3 py-1 text-sm font-bold whitespace-nowrap tabular-nums">
      {color && (
        <span
          aria-hidden="true"
          className="size-3 shrink-0 rounded-full"
          style={{ background: color }}
        />
      )}
      {hora ? hora12(hora) : 'Sin hora'}
    </span>
  );
}
