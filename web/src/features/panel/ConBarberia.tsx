import type { ReactNode } from 'react';
import { useParams } from 'react-router';
import type { PanelBarberia, Yo } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { MenuPanel } from '../../componentes/MenuPanel';

type Pintar = (barberia: PanelBarberia) => ReactNode;

/** Encuentra la barbería de la dirección y comprueba que se pueda entrar. */
export function ConBarberia({ children, sinMenu }: { children: Pintar; sinMenu?: boolean }) {
  const { slug } = useParams();
  const [yo, reintentar] = useRecurso<Yo>('/yo');
  if (yo.estado === 'cargando') return <Cargando />;
  if (yo.estado === 'error') return <AvisoError codigo={yo.codigo} reintentar={reintentar} />;
  const barberia = yo.datos.barberias.find((b) => b.slug === slug);
  if (!barberia) return <AvisoError codigo="no_encontrada" reintentar={reintentar} />;
  return (
    <Cargada key={barberia.id} id={barberia.id} sinMenu={sinMenu}>
      {children}
    </Cargada>
  );
}

function Cargada({ id, children, sinMenu }: { id: string; children: Pintar; sinMenu?: boolean }) {
  const [panel, reintentar] = useRecurso<PanelBarberia>(`/barberias/${id}`);
  if (panel.estado === 'cargando') return <Cargando />;
  if (panel.estado === 'error') return <AvisoError codigo={panel.codigo} reintentar={reintentar} />;
  return (
    <>
      {children(panel.datos)}
      {!sinMenu && <MenuPanel barberia={panel.datos} />}
    </>
  );
}
