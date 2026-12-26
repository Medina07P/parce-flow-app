import { CalendarPlus, Check, Clock } from 'lucide-react';
import type { CitaCreada } from '../../api/tipos';
import { hora12 } from '../horario/horas';
import { enlaceWhatsapp } from '../../api/whatsapp';
import { calendario, fechaLarga, pesos } from './textos';

export function Tiquete({
  cita,
  barberia,
  whatsapp,
  moneda,
  aNombreDe,
  otra,
}: {
  cita: CitaCreada;
  barberia: string;
  whatsapp: string | null | undefined;
  moneda: string;
  aNombreDe: string;
  otra: () => void;
}) {
  const cuando = fechaLarga(cita.fecha);
  const mensaje = `Hola, reservé ${cita.servicio} el ${cuando.toLowerCase()} a las ${hora12(cita.hora)}. Soy ${aNombreDe}.`;

  function agregar() {
    const archivo = new Blob([calendario(cita, barberia)], { type: 'text/calendar' });
    const enlace = document.createElement('a');
    enlace.href = URL.createObjectURL(archivo);
    enlace.download = 'cita.ics';
    enlace.click();
    URL.revokeObjectURL(enlace.href);
  }

  const filas = [
    ['Servicio', `${cita.servicio}, ${cita.duracion_min} min`],
    ['Barbero', cita.barbero],
    ['Valor', pesos(cita.precio, moneda)],
    ['A nombre de', aNombreDe],
  ];
  // El borde del corte: dos muescas y una línea punteada, como en un tiquete.
  const muesca =
    'before:absolute before:-top-3 before:-left-3.5 before:size-5.5 before:rounded-full before:border-2 before:border-texto before:bg-fondo after:absolute after:-top-3 after:-right-3.5 after:size-5.5 after:rounded-full after:border-2 after:border-texto after:bg-fondo';

  return (
    <div className="space-y-4">
      <div className="space-y-2 text-center">
        <h1 className="text-3xl">
          {cita.confirmada ? 'Tu cita quedó lista' : 'Solicitud enviada'}
        </h1>
        <p
          className={`inline-flex items-center gap-1 rounded-full border-2 border-current px-3 py-0.5 text-sm font-bold ${cita.confirmada ? 'text-bien' : 'text-alerta'}`}
        >
          {cita.confirmada ? <Check aria-hidden size={14} /> : <Clock aria-hidden size={14} />}
          {cita.confirmada ? 'Confirmada' : 'Pendiente'}
        </p>
        {!cita.confirmada && (
          <p className="text-suave">
            La barbería la revisa y te escribe para confirmarla. La hora ya queda apartada.
          </p>
        )}
      </div>
      <div className="overflow-hidden rounded-3xl border-2 border-texto bg-superficie">
        <div className="p-4 text-center">
          <p className="font-bold">{cuando}</p>
          <p className="font-titulo text-4xl font-extrabold tabular-nums">{hora12(cita.hora)}</p>
        </div>
        <div className={`relative border-t-2 border-dashed border-texto ${muesca}`} />
        <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 p-4">
          {filas.map(([nombre, valor]) => (
            <div key={nombre} className="contents">
              <dt className="text-suave">{nombre}</dt>
              <dd className="text-right font-bold break-words">{valor}</dd>
            </div>
          ))}
        </dl>
      </div>
      <button type="button" className="boton-principal w-full" onClick={agregar}>
        <CalendarPlus aria-hidden size={18} />
        Agregar al calendario
      </button>
      {whatsapp && (
        <a className="boton w-full" href={enlaceWhatsapp(whatsapp, mensaje)}>
          Escribir por WhatsApp
        </a>
      )}
      <p className="text-center text-sm text-suave">
        Toma una captura para tener los datos a mano.
      </p>
      <button
        type="button"
        className="min-h-11 cursor-pointer font-bold text-acento"
        onClick={otra}
      >
        Hacer otra reserva
      </button>
    </div>
  );
}
