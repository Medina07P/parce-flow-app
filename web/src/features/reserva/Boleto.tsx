import { CalendarPlus } from 'lucide-react';
import { hora12 } from '../horario/horas';
import { calendario, fechaLarga } from './textos';

// El borde del corte: dos muescas y una línea punteada, como en un tiquete.
const MUESCA =
  'before:absolute before:-top-3 before:-left-3.5 before:size-5.5 before:rounded-full before:border-2 before:border-texto before:bg-fondo after:absolute after:-top-3 after:-right-3.5 after:size-5.5 after:rounded-full after:border-2 after:border-texto after:bg-fondo';

export function Boleto({
  fecha,
  hora,
  filas,
  tachado = false,
}: {
  fecha: string;
  hora: string;
  filas: string[][];
  /** La cita ya no está en pie. */
  tachado?: boolean;
}) {
  return (
    <div className="overflow-hidden rounded-3xl border-2 border-texto bg-superficie">
      <div className={`p-4 text-center ${tachado ? 'text-suave line-through' : ''}`}>
        <p className="font-bold">{fechaLarga(fecha)}</p>
        <p className="font-titulo text-4xl font-extrabold tabular-nums">{hora12(hora)}</p>
      </div>
      <div className={`relative border-t-2 border-dashed border-texto ${MUESCA}`} />
      <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 p-4">
        {filas.map(([nombre, valor]) => (
          <div key={nombre} className="contents">
            <dt className="text-suave">{nombre}</dt>
            <dd className="text-right font-bold break-words">{valor}</dd>
          </div>
        ))}
      </dl>
    </div>
  );
}

export function BotonCalendario(props: {
  cita: Parameters<typeof calendario>[0];
  barberia: string;
  enlace: string;
}) {
  function agregar() {
    const archivo = new Blob([calendario(props.cita, props.barberia, props.enlace)], {
      type: 'text/calendar',
    });
    const enlace = document.createElement('a');
    enlace.href = URL.createObjectURL(archivo);
    enlace.download = 'cita.ics';
    enlace.click();
    URL.revokeObjectURL(enlace.href);
  }

  return (
    <button type="button" className="boton w-full" onClick={agregar}>
      <CalendarPlus aria-hidden size={18} />
      Agregar al calendario
    </button>
  );
}
