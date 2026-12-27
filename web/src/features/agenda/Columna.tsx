import { Plus } from 'lucide-react';
import { Link } from 'react-router';
import type { CitaAgenda, ColumnaAgenda } from '../../api/tipos';
import { COLORES } from '../equipo/colores';
import { hora12 } from '../horario/horas';
import { InsigniaAsiste, InsigniaCita, InsigniaPermiso } from './InsigniaCita';
import { huecos, minutos, textoHora, type Hueco } from './textos';

export const colorDe = (color: number) => (COLORES[color] ?? COLORES[0])[1];

/** La marca del color de un barbero. */
export function Punto({ color }: { color: number }) {
  return (
    <span
      aria-hidden="true"
      className="size-3.5 shrink-0 rounded-[5px]"
      style={{ background: colorDe(color) }}
    />
  );
}

interface Props {
  barbero: ColumnaAgenda;
  citas: CitaAgenda[];
  /** La hora de la barbería, solo si se mira el día de hoy. */
  ahora?: string;
  abrir: (cita: CitaAgenda) => void;
  /** Los huecos que terminan después de `desde` llevan a agendar. */
  agendar?: { desde: number; a: (inicio: number) => string };
}

type Fila = { inicio: number } & ({ cita: CitaAgenda } | { hueco: Hueco } | { ahora: string });

function filas(barbero: ColumnaAgenda, citas: CitaAgenda[], ahora?: string) {
  const lista: Fila[] = [
    // Las citas primero: a la misma hora, una cancelada va antes del hueco que deja.
    ...citas.map((cita) => ({ inicio: minutos(cita.hora), cita })),
    ...huecos(barbero.turnos, citas).map((hueco) => ({ inicio: hueco.desde, hueco })),
  ].sort((a, b) => a.inicio - b.inicio);
  if (ahora) {
    const despues = lista.findIndex((f) => f.inicio > minutos(ahora));
    const fila = { inicio: minutos(ahora), ahora };
    lista.splice(despues < 0 ? lista.length : despues, 0, fila);
  }
  return lista;
}

/** El día de un barbero: sus citas en orden, con los huecos libres marcados. */
export function Columna({ barbero, citas, ahora, abrir, agendar }: Props) {
  if (!citas.length && !barbero.turnos.length) {
    return <p className="text-suave">No trabaja este día.</p>;
  }
  return (
    <ul className="space-y-2">
      {filas(barbero, citas, ahora).map((fila) => {
        if ('ahora' in fila) {
          return (
            <li
              key="ahora"
              className="flex items-center gap-2 text-sm font-bold text-peligro after:flex-1 after:border-t-2 after:border-current"
            >
              <span className="sr-only">Ahora:</span>
              {hora12(fila.ahora)}
            </li>
          );
        }
        if ('hueco' in fila) {
          const { desde, hasta } = fila.hueco;
          const rango = `${hora12(textoHora(desde))} a ${hora12(textoHora(hasta))}`;
          const dentro = (
            <>
              <span className="w-17 shrink-0 text-center font-bold">Libre</span>
              <span className="min-w-0 flex-1">{rango}</span>
            </>
          );
          const marco =
            'flex items-center gap-3 rounded-2xl border-2 border-dashed border-borde p-1.5 text-sm text-suave';
          return agendar && hasta > agendar.desde ? (
            <li key={`libre-${desde}`}>
              <Link
                to={agendar.a(Math.max(desde, agendar.desde))}
                aria-label={`Agendar, libre de ${rango}`}
                className={`${marco} min-h-12 hover:border-texto hover:text-texto`}
              >
                {dentro}
                <Plus aria-hidden size={18} className="mr-1 shrink-0" />
              </Link>
            </li>
          ) : (
            <li key={`libre-${desde}`} className={`${marco} min-h-11`}>
              {dentro}
            </li>
          );
        }
        return (
          <li key={fila.cita.id}>
            <Renglon cita={fila.cita} color={barbero.color} abrir={abrir} />
          </li>
        );
      })}
    </ul>
  );
}

/** La hora es la banca de la chiva: su color dice de quién es la cita. */
export function Banca({
  hora,
  color,
  cancelada = false,
}: {
  hora: string;
  color: number;
  cancelada?: boolean;
}) {
  const [reloj, ...franja] = hora12(hora).split(' ');
  return (
    <span
      className={`grid w-17 shrink-0 place-content-center justify-items-center rounded-[11px] tabular-nums ${cancelada ? 'bg-borde text-texto' : 'text-[#16213a]'}`}
      style={cancelada ? undefined : { background: colorDe(color) }}
    >
      <b
        className={`font-titulo text-xl leading-none font-extrabold ${cancelada ? 'line-through' : ''}`}
      >
        {reloj}
      </b>
      <span className="text-xs font-bold whitespace-nowrap">{franja.join(' ')}</span>
    </span>
  );
}

const QUIEN = { dueno: 'el dueño', barbero: 'el barbero', cliente: 'el cliente' };

function Renglon({
  cita,
  color,
  abrir,
}: {
  cita: CitaAgenda;
  color: number;
  abrir: (cita: CitaAgenda) => void;
}) {
  const cancelada = cita.estado === 'cancelada';
  return (
    <button
      type="button"
      onClick={() => abrir(cita)}
      className="flex min-h-18 w-full cursor-pointer items-stretch gap-3 rounded-2xl border-2 border-borde bg-superficie p-1.5 text-left hover:border-texto"
    >
      <Banca hora={cita.hora} color={color} cancelada={cancelada} />
      <span className="flex min-w-0 flex-1 flex-col justify-center gap-0.5">
        <b
          className={`font-titulo text-[1.05rem] leading-tight font-extrabold break-words ${cancelada ? 'line-through' : ''}`}
        >
          {cita.nombre} {cita.apellido}
        </b>
        <span className="text-sm break-words text-suave">
          {cita.servicio} · {cita.duracion_min} min
        </span>
        <span className="flex flex-wrap gap-1">
          <InsigniaCita estado={cita.estado} />
          <InsigniaAsiste cita={cita} />
          {cita.en_permiso && <InsigniaPermiso />}
        </span>
        {cancelada && cita.cancelada_por && (
          <span className="text-sm text-suave">Canceló {QUIEN[cita.cancelada_por]}</span>
        )}
      </span>
    </button>
  );
}
