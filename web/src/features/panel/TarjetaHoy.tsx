import type { DiaAgenda } from '../../api/tipos';
import type { Recurso } from '../../api/useRecurso';
import { hora12 } from '../horario/horas';
import { pesos } from '../reserva/textos';
import { proximaCita } from './resumen';

/** El día de un vistazo. El dueño ve sus ingresos; el barbero, su turno. */
export function TarjetaHoy({
  dia,
  moneda,
  turnoPropio,
}: {
  dia: Recurso<DiaAgenda>;
  moneda: string;
  turnoPropio?: string;
}) {
  const datos = dia.estado === 'listo' ? dia.datos : undefined;
  const proxima = datos && proximaCita(datos);
  const ingresos = datos?.resumen.ingresos;
  const esBarbero = turnoPropio !== undefined;
  const citas = datos?.resumen.citas ?? 0;
  const atendidas = datos?.resumen.atendidas ?? 0;
  const vuelta = 2 * Math.PI * 40;
  const monto = ingresos == null ? '—' : pesos(ingresos, moneda);
  // Cada hora va entera: el turno solo parte de renglón entre una y otra.
  const horas = turnoPropio?.replace(/ ([ap])\. m\./g, '\u00a0$1.\u00a0m.');

  return (
    <div className="tarjeta flex flex-wrap items-center gap-4 p-5">
      <div className="min-w-40 flex-1">
        <p className="text-sm text-suave">{esBarbero ? 'Tu turno de hoy' : 'Ingresos de hoy'}</p>
        <p
          className={`font-titulo font-extrabold text-acento tabular-nums ${esBarbero ? 'text-xl' : monto.length > 11 ? 'text-2xl whitespace-nowrap' : 'text-3xl whitespace-nowrap'}`}
        >
          {esBarbero ? horas : monto}
        </p>
        <p className="mt-1 text-sm text-suave">
          {!datos
            ? ''
            : proxima
              ? `Próxima: ${hora12(proxima.cita.hora)}, ${proxima.cita.nombre}`
              : citas
                ? 'No quedan citas por atender'
                : 'Sin citas hoy'}
        </p>
      </div>
      {datos && (
        <svg
          role="img"
          aria-label={`${atendidas} de ${citas} citas atendidas`}
          width="88"
          height="88"
          viewBox="0 0 96 96"
          className="mx-auto shrink-0"
        >
          <circle cx="48" cy="48" r="40" fill="none" stroke="var(--superficie-2)" strokeWidth="10" />
          {atendidas > 0 && (
            <circle
              cx="48"
              cy="48"
              r="40"
              fill="none"
              stroke="var(--relleno)"
              strokeWidth="10"
              strokeLinecap="round"
              strokeDasharray={`${(vuelta * atendidas) / citas} ${vuelta}`}
              transform="rotate(-90 48 48)"
            />
          )}
          <text x="48" y="51" textAnchor="middle" fontSize="22" fontWeight="700" fill="var(--texto)">
            {atendidas}/{citas}
          </text>
          <text x="48" y="67" textAnchor="middle" fontSize="11" fill="var(--suave)">
            citas
          </text>
        </svg>
      )}
    </div>
  );
}
