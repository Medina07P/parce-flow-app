import type { ReactNode } from 'react';
import { Navigate, useParams } from 'react-router';
import type { Barbero, PanelBarberia } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { Aviso, AvisoError, Cargando } from '../../componentes/Estados';

export interface Ficha {
  barbero: Barbero;
  /** Se llegó con el barbero en la dirección, no a la ficha propia. */
  delDueno: boolean;
}

/** El dueño llega con el barbero en la dirección; el barbero, a su propia ficha. */
export function ConFicha({
  barberia,
  children,
}: {
  barberia: PanelBarberia;
  children: (ficha: Ficha) => ReactNode;
}) {
  const { bid } = useParams();
  const [lista, reintentar] = useRecurso<Barbero[]>(`/barberias/${barberia.id}/barberos`);
  if (lista.estado === 'cargando') return <Cargando />;
  if (lista.estado === 'error') {
    return <AvisoError codigo={lista.codigo} reintentar={reintentar} />;
  }
  const barbero = lista.datos.find((b) => (bid ? b.id === bid : b.es_mio));
  if (!barbero) {
    if (bid) return <Navigate to={`/b/${barberia.slug}/panel`} replace />;
    return (
      <Aviso titulo="Aún no tienes ficha">
        <p>Pide al dueño que cree tu ficha de barbero.</p>
      </Aviso>
    );
  }
  return children({ barbero, delDueno: !!bid });
}
