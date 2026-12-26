import { CirclePause, EyeOff, Plus } from 'lucide-react';
import { Link, useLocation } from 'react-router';
import type { PanelBarberia, Servicio } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Hecho } from '../../componentes/Hecho';
import { Renglon, Titulo } from '../../componentes/Renglon';
import { Volver } from '../../componentes/Volver';
import { dinero } from '../admin/formato';
import { ConBarberia } from '../panel/ConBarberia';

export function Servicios() {
  return <ConBarberia>{(barberia) => <Lista barberia={barberia} />}</ConBarberia>;
}

const MARCA =
  'inline-flex items-center gap-1 rounded-full border-2 border-current px-2 text-xs font-bold text-suave';

function Lista({ barberia: { id, slug, nombre, rol, moneda } }: { barberia: PanelBarberia }) {
  const { state } = useLocation() as { state: { aviso?: string } | null };
  const [lista, reintentar] = useRecurso<Servicio[]>(`/barberias/${id}/servicios`);
  if (lista.estado === 'cargando') return <Cargando />;
  if (lista.estado === 'error') {
    return <AvisoError codigo={lista.codigo} reintentar={reintentar} />;
  }
  const edita = rol === 'dueno';
  return (
    <section className="space-y-4">
      <Volver a={`/b/${slug}/panel`}>{nombre}</Volver>
      <h1 className="text-3xl">Servicios</h1>
      <Hecho aviso={state?.aviso} />
      {lista.datos.length === 0 && (
        <p>Aún no hay servicios. Empieza por el que más haces: casi siempre es el corte.</p>
      )}
      {edita && (
        <Link to={`/b/${slug}/servicios/nuevo`} className="boton-principal w-full">
          <Plus aria-hidden size={20} />
          Nuevo servicio
        </Link>
      )}
      {lista.datos.length > 0 && (
        <ul className="border-t-2 border-borde">
          {lista.datos.map((s) => (
            <Renglon key={s.id} a={edita ? `/b/${slug}/servicios/${s.id}` : undefined}>
              <span className={`flex items-center gap-3 ${s.activo ? '' : 'text-suave'}`}>
                <span className="min-w-0 flex-1">
                  <Titulo>{s.nombre}</Titulo>
                  <span className="block text-sm text-suave">{s.duracion_min} min</span>
                  {!s.activo ? (
                    <span className={MARCA}>
                      <CirclePause aria-hidden size={12} />
                      Desactivado
                    </span>
                  ) : (
                    !s.visible && (
                      <span className={MARCA}>
                        <EyeOff aria-hidden size={12} />
                        No se ve al reservar
                      </span>
                    )
                  )}
                </span>
                <b className="font-titulo text-lg whitespace-nowrap tabular-nums">
                  {dinero(s.precio, moneda)}
                </b>
              </span>
            </Renglon>
          ))}
        </ul>
      )}
      {!edita && <p className="text-sm text-suave">Los cambia el dueño.</p>}
    </section>
  );
}
