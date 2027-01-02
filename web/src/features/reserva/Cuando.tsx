import { CircleAlert } from 'lucide-react';
import type { ReactNode } from 'react';
import type { HorasLibres } from '../../api/tipos';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { hora12 } from '../horario/horas';
import { Paso } from './Paso';
import { diasDesde, meses, porJornada } from './textos';
import type { Publico } from './usePublico';

const CASILLA =
  'relative grid cursor-pointer place-items-center rounded-2xl border-2 border-borde bg-superficie has-checked:border-texto has-checked:bg-texto has-checked:text-fondo has-focus-visible:outline-3 has-focus-visible:outline-acento';

export function PasoCuando({
  hoy,
  dia,
  elegirDia,
  horas,
  recargar,
  hora,
  elegirHora,
  aviso,
  numero = 3,
  salta,
  espera,
}: {
  numero?: number;
  salta?: boolean;
  hoy: string;
  dia: string | null;
  elegirDia: (fecha: string) => void;
  horas: Publico<HorasLibres>;
  recargar: () => void;
  hora: string | null;
  elegirHora: (hora: string) => void;
  aviso: string;
  /** Se muestra con el día lleno. */
  espera?: ReactNode;
}) {
  const dias = diasDesde(hoy);
  return (
    <Paso numero={numero} titulo="Día y hora" salta={salta}>
      <p className="mb-1.5 font-bold text-suave">{meses(dias)}</p>
      <div className="flex snap-x gap-2 overflow-x-auto p-0.5 pb-2.5">
        {dias.map((d) => (
          <label key={d.fecha} className={`${CASILLA} min-h-16 w-14 shrink-0 snap-start`}>
            <input
              type="radio"
              name="dia"
              className="absolute opacity-0"
              aria-label={d.largo}
              checked={dia === d.fecha}
              onChange={() => elegirDia(d.fecha)}
            />
            <span aria-hidden="true" className="text-xs">
              {d.corto}
            </span>
            <span aria-hidden="true" className="font-titulo text-xl font-extrabold">
              {d.numero}
            </span>
          </label>
        ))}
      </div>
      {aviso && (
        <p role="alert" className="mb-2 flex gap-2 font-medium text-peligro">
          <CircleAlert aria-hidden size={18} className="mt-1 shrink-0" />
          {aviso}
        </p>
      )}
      {dia === null ? (
        <p className="text-suave">Elige el día para ver las horas libres.</p>
      ) : horas.estado === 'cargando' ? (
        <Cargando />
      ) : horas.estado === 'error' ? (
        <AvisoError codigo={horas.codigo} reintentar={recargar} />
      ) : horas.datos.horas.length === 0 ? (
        <>
          <p>No quedan horas ese día. Elige otro.</p>
          {horas.datos.espera && espera}
        </>
      ) : (
        porJornada(horas.datos.horas).map((grupo) => (
          <div key={grupo.titulo}>
            <p className="mt-3 mb-2 font-bold text-suave">{grupo.titulo}</p>
            <div className="grid grid-cols-3 gap-2">
              {grupo.horas.map((h) => (
                <label
                  key={h}
                  className={`${CASILLA} min-h-12 font-bold whitespace-nowrap tabular-nums`}
                >
                  <input
                    type="radio"
                    name="hora"
                    className="absolute opacity-0"
                    checked={hora === h}
                    onChange={() => elegirHora(h)}
                  />
                  {hora12(h)}
                </label>
              ))}
            </div>
          </div>
        ))
      )}
    </Paso>
  );
}
