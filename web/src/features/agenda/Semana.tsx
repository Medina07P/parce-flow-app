import { diaCorto } from '../reserva/textos';
import { otroDia } from './textos';

/** Los siete días, de lunes a domingo, de la semana de `fecha`. */
export function Semana({ fecha, ir }: { fecha: string; ir: (fecha: string) => void }) {
  const lunes = otroDia(fecha, -((new Date(`${fecha}T00:00:00Z`).getUTCDay() + 6) % 7));
  // En los celulares angostos la semana usa parte del margen: cada día necesita 44 px.
  return (
    <div
      role="group"
      aria-label="Semana"
      className="grid grid-cols-7 gap-px max-[359px]:-mx-3.5 min-[375px]:gap-1"
    >
      {Array.from({ length: 7 }, (_, i) => otroDia(lunes, i)).map((dia) => {
        const [nombre, numero] = diaCorto(dia).split(' ');
        return (
          <button
            key={dia}
            type="button"
            aria-label={diaCorto(dia)}
            aria-pressed={dia === fecha}
            onClick={() => ir(dia)}
            className="flex min-h-16 min-w-0 cursor-pointer flex-col items-center justify-center rounded-full bg-superficie text-xs font-bold shadow-[0_1px_3px_rgb(20_20_20/0.1)] aria-pressed:bg-relleno aria-pressed:text-sobre-relleno"
          >
            <span>{nombre}</span>
            <span className="font-titulo text-lg leading-tight tabular-nums">{numero}</span>
          </button>
        );
      })}
    </div>
  );
}
