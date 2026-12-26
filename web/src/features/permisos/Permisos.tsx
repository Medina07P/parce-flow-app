import { CalendarDays, Plus } from 'lucide-react';
import { Link, useLocation } from 'react-router';
import type { Barbero, PanelBarberia, Permiso } from '../../api/tipos';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Hecho } from '../../componentes/Hecho';
import { Renglon, Titulo } from '../../componentes/Renglon';
import { Volver } from '../../componentes/Volver';
import { ConBarberia } from '../panel/ConBarberia';
import { EstadoPermiso } from './EstadoPermiso';
import { QuienFalta } from './QuienFalta';
import { agrupar, cuando, fechaDeHoy } from './textos';
import { usePermisos } from './usePermisos';

export function Permisos() {
  return <ConBarberia>{(barberia) => <Lista barberia={barberia} />}</ConBarberia>;
}

function Lista({ barberia: { id, slug, nombre, rol } }: { barberia: PanelBarberia }) {
  const { state } = useLocation() as { state: { aviso?: string } | null };
  const { datos, error, reintentar } = usePermisos(id);
  if (error) return <AvisoError codigo={error} reintentar={reintentar} />;
  if (!datos) return <Cargando />;
  const dueno = rol === 'dueno';
  const vacia = datos.permisos.length === 0;
  const boton = (
    <Link to={`/b/${slug}/permisos/nuevo`} className="boton-principal w-full">
      <Plus aria-hidden size={20} />
      {dueno ? 'Registrar permiso' : 'Pedir permiso'}
    </Link>
  );
  return (
    <section className="space-y-4">
      <Volver a={`/b/${slug}/panel`}>{nombre}</Volver>
      <h1 className="text-3xl">{dueno ? 'Permisos' : 'Mis permisos'}</h1>
      <Hecho aviso={state?.aviso} />
      {vacia && (
        <p>
          {dueno
            ? 'No hay permisos. Anota aquí los festivos, las vacaciones o una salida de unas horas.'
            : 'Aún no has pedido permisos. El dueño te responde aquí.'}
        </p>
      )}
      {boton}
      {!vacia &&
        (dueno ? (
          <DelLocal slug={slug} permisos={datos.permisos} barberos={datos.barberos} />
        ) : (
          <Propios slug={slug} permisos={datos.permisos} />
        ))}
    </section>
  );
}

function DelLocal({
  slug,
  permisos,
  barberos,
}: {
  slug: string;
  permisos: Permiso[];
  barberos: Barbero[];
}) {
  const { porResponder, proximos, anteriores } = agrupar(permisos, fechaDeHoy());
  const grupos = [
    ['Por responder', porResponder],
    ['Próximos', proximos],
    ['Anteriores', anteriores],
  ] as const;
  return grupos.map(
    ([titulo, lista]) =>
      lista.length > 0 && (
        <section key={titulo} className="space-y-1">
          <h2 className="text-xl">{titulo}</h2>
          <ul className="border-t-2 border-borde">
            {lista.map((p) => (
              <Renglon
                key={p.id}
                a={`/b/${slug}/permisos/${p.id}`}
                inicio={<QuienFalta barbero={barberos.find((b) => b.id === p.barbero_id)} />}
              >
                <Titulo>{p.barbero ?? 'Toda la barbería'}</Titulo>
                <span className="block text-sm text-suave">{cuando(p)}</span>
                <EstadoPermiso estado={p.estado} />
              </Renglon>
            ))}
          </ul>
        </section>
      ),
  );
}

/** Qué le pasó a un permiso, dicho al barbero en una línea. */
function detalle(p: Permiso) {
  if (!p.barbero) return 'Toda la barbería';
  if (p.estado === 'pendiente') return 'Sin responder todavía';
  if (p.estado === 'anulado' && !p.respondido_en) return 'Lo retiraste';
  return p.respuesta && `Respuesta: «${p.respuesta}»`;
}

function Propios({ slug, permisos }: { slug: string; permisos: Permiso[] }) {
  return (
    <ul className="border-t-2 border-borde">
      {[...permisos]
        .sort((a, b) => b.desde.localeCompare(a.desde))
        .map((p) => (
          <Renglon
            key={p.id}
            a={p.estado === 'pendiente' && p.es_mio ? `/b/${slug}/permisos/${p.id}` : undefined}
            inicio={<CalendarDays aria-hidden className="shrink-0" />}
          >
            <Titulo>{cuando(p)}</Titulo>
            <span className="block text-sm text-suave">{detalle(p)}</span>
            <EstadoPermiso estado={p.estado} />
          </Renglon>
        ))}
    </ul>
  );
}
