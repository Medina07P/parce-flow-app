import { MessageCircle, Plus } from 'lucide-react';
import { Link } from 'react-router';
import type { CitaAgenda, ColumnaAgenda } from '../../api/tipos';
import { COLORES } from '../equipo/colores';
import { hora12 } from '../horario/horas';
import { pesos } from '../reserva/textos';
import { InsigniaAsiste, InsigniaCita, InsigniaPermiso } from './InsigniaCita';
import { mensaje } from './mensajes';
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
  moneda?: string;
  /** Su nombre va en el mensaje de WhatsApp. */
  barberia?: string;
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
export function Columna({
  barbero,
  citas,
  ahora,
  abrir,
  agendar,
  moneda,
  barberia,
}: Props) {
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
            'flex items-center gap-3 rounded-[1.375rem] border-2 border-dashed border-borde p-1.5 text-sm text-suave';
          return agendar && hasta > agendar.desde ? (
            <li key={`libre-${desde}`}>
              <Link
                to={agendar.a(Math.max(desde, agendar.desde))}
                aria-label={`Agendar, libre de ${rango}`}
                className={`${marco} min-h-12 hover:border-texto hover:text-texto`}
              >
                {dentro}
                <span className="mr-2 flex shrink-0 items-center gap-1 font-bold">
                  <Plus aria-hidden size={18} />
                  Agendar
                </span>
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
            <Renglon
              cita={fila.cita}
              abrir={abrir}
              ahora={ahora}
              moneda={moneda}
              barberia={barberia}
            />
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
  abrir,
  ahora,
  moneda,
  barberia,
}: {
  cita: CitaAgenda;
  abrir: (cita: CitaAgenda) => void;
  ahora?: string;
  moneda?: string;
  barberia?: string;
}) {
  const cancelada = cita.estado === 'cancelada';
  const inicio = minutos(cita.hora);
  const fin = inicio + cita.duracion_min;
  const enCurso =
    !!ahora &&
    (cita.estado === 'reservada' || cita.estado === 'confirmada') &&
    inicio <= minutos(ahora) &&
    minutos(ahora) < fin;
  const whatsapp = barberia ? mensaje(cita, barberia) : null;
  return (
    <div className="relative">
      <button
        type="button"
        onClick={() => abrir(cita)}
        className="tarjeta flex w-full cursor-pointer flex-col gap-2 p-4 text-left"
      >
        <span className="flex flex-wrap items-center gap-2">
          <span
            className={`inline-flex flex-wrap items-center gap-x-1.5 rounded-full px-3 py-1 text-sm font-bold tabular-nums ${enCurso ? 'bg-relleno text-sobre-relleno' : 'bg-superficie-2'} ${cancelada ? 'line-through' : ''}`}
          >
            <span className="whitespace-nowrap">{hora12(cita.hora)}</span>
            <span aria-hidden="true">→</span>
            <span className="sr-only">a</span>
            <span className="whitespace-nowrap">{hora12(textoHora(fin))}</span>
          </span>
          {enCurso && <span className="sr-only">En curso</span>}
          <InsigniaCita estado={cita.estado} />
          <InsigniaAsiste cita={cita} />
          {cita.en_permiso && <InsigniaPermiso />}
        </span>
        <span className={`flex flex-col ${whatsapp ? 'pr-14' : ''}`}>
          <b
            className={`font-titulo text-lg leading-tight font-extrabold break-words ${cancelada ? 'line-through' : ''}`}
          >
            {cita.nombre} {cita.apellido}
          </b>
          <span className="text-sm break-words text-suave">
            {cita.servicio}
            {moneda && ` · ${pesos(cita.precio, moneda)}`}
          </span>
          {cancelada && cita.cancelada_por && (
            <span className="text-sm text-suave">Canceló {QUIEN[cita.cancelada_por]}</span>
          )}
        </span>
      </button>
      {whatsapp && (
        <a
          href={whatsapp.enlace}
          target="_blank"
          rel="noopener noreferrer"
          aria-label={`${whatsapp.etiqueta} a ${cita.nombre}`}
          className="absolute right-3 bottom-3 grid size-11 place-items-center rounded-full bg-superficie-2"
        >
          <MessageCircle aria-hidden size={20} />
        </a>
      )}
    </div>
  );
}
