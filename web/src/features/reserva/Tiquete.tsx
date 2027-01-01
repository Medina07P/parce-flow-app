import { Check, Clock } from 'lucide-react';
import { Link } from 'react-router';
import { enlaceCita } from '../../api/enlace';
import type { CitaCreada } from '../../api/tipos';
import { hora12 } from '../horario/horas';
import { enlaceWhatsapp } from '../../api/whatsapp';
import { CopiarEnlace } from '../../componentes/CopiarEnlace';
import { AvisarCita } from '../cita/AvisarCita';
import { RecordarVolver } from '../cita/RecordarVolver';
import { BotonGuardar } from '../mi/BotonGuardar';
import { Boleto, BotonCalendario } from './Boleto';
import { fechaLarga, pesos } from './textos';

export function Tiquete({
  cita,
  barberia,
  whatsapp,
  moneda,
  aNombreDe,
  otra,
  premios,
}: {
  cita: CitaCreada;
  barberia: string;
  whatsapp: string | null | undefined;
  moneda: string;
  aNombreDe: string;
  otra: () => void;
  premios?: boolean;
}) {
  const cuando = fechaLarga(cita.fecha);
  const mensaje = `Hola, reservé ${cita.servicio} el ${cuando.toLowerCase()} a las ${hora12(cita.hora)}. Soy ${aNombreDe}.`;

  const filas = [
    ['Servicio', `${cita.servicio}, ${cita.duracion_min} min`],
    ['Barbero', cita.barbero],
    ['Valor', pesos(cita.precio, moneda)],
    ['A nombre de', aNombreDe],
  ];
  return (
    <div className="space-y-4">
      <div className="space-y-2 text-center">
        <h1 className="text-3xl">
          {cita.confirmada ? 'Tu cita quedó lista' : 'Solicitud enviada'}
        </h1>
        <p
          className={`inline-flex items-center gap-1 rounded-full border-2 border-current px-3 py-0.5 text-sm font-bold ${cita.confirmada ? 'text-bien' : 'insignia-aviso'}`}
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
      <Boleto fecha={cita.fecha} hora={cita.hora} filas={filas} />
      <div className="space-y-3 rounded-2xl border-2 border-borde bg-superficie p-4">
        <p>
          <b>Guarda el enlace de tu cita.</b> Desde ahí confirmas que asistes o la cancelas.
        </p>
        <CopiarEnlace texto="Copiar enlace" principal ruta={`/c#${cita.codigo}`} />
        <Link className="flex min-h-11 items-center font-bold text-acento" to={`/c#${cita.codigo}`}>
          Ver mi cita
        </Link>
      </div>
      <BotonGuardar codigo={cita.codigo} alReservar />
      <AvisarCita codigo={cita.codigo} premios={premios} />
      <RecordarVolver codigo={cita.codigo} />
      <BotonCalendario cita={cita} barberia={barberia} enlace={enlaceCita(cita.codigo)} />
      <p className="text-center text-sm text-suave">
        El evento del calendario también lleva el enlace.
      </p>
      {whatsapp && (
        <a className="boton w-full" href={enlaceWhatsapp(whatsapp, mensaje)}>
          Escribir por WhatsApp
        </a>
      )}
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
