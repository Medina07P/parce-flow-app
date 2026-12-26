import { Plus, User } from 'lucide-react';
import { Link, Navigate, useLocation } from 'react-router';
import type { Barbero, PanelBarberia } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Hecho } from '../../componentes/Hecho';
import { Renglon, Titulo } from '../../componentes/Renglon';
import { Volver } from '../../componentes/Volver';
import { ConBarberia } from '../panel/ConBarberia';
import { Avatar } from './Avatar';
import { EstadoBarbero } from './Insignias';

export function Barberos() {
  return <ConBarberia>{(barberia) => <Lista barberia={barberia} />}</ConBarberia>;
}

function Lista({ barberia: { id, slug, nombre, rol } }: { barberia: PanelBarberia }) {
  const { state } = useLocation() as { state: { aviso?: string } | null };
  const [lista, reintentar] = useRecurso<Barbero[]>(`/barberias/${id}/barberos`);
  if (rol !== 'dueno') return <Navigate to={`/b/${slug}/panel`} replace />;
  if (lista.estado === 'cargando') return <Cargando />;
  if (lista.estado === 'error') {
    return <AvisoError codigo={lista.codigo} reintentar={reintentar} />;
  }
  const vacia = lista.datos.length === 0;
  const nueva = `/b/${slug}/barberos/nuevo`;
  return (
    <section className="space-y-4">
      <Volver a={`/b/${slug}/panel`}>{nombre}</Volver>
      <h1 className="text-3xl">Barberos</h1>
      <Hecho aviso={state?.aviso} />
      {vacia && <p>Aún no hay barberos. No necesitan cuenta para recibir reservas.</p>}
      {!lista.datos.some((b) => b.es_mio) && (
        <Link to={`${nueva}?yo`} className={`${vacia ? 'boton-principal' : 'boton'} w-full`}>
          <User aria-hidden size={20} />
          Yo también corto
        </Link>
      )}
      <Link to={nueva} className={`${vacia ? 'boton' : 'boton-principal'} w-full`}>
        <Plus aria-hidden size={20} />
        {vacia ? 'Agregar a otra persona' : 'Nuevo barbero'}
      </Link>
      {!vacia && (
        <ul className="border-t-2 border-borde">
          {lista.datos.map((b) => (
            <Renglon key={b.id} a={`/b/${slug}/barberos/${b.id}`} inicio={<Avatar barbero={b} />}>
              <Titulo>{b.nombre}</Titulo>
              <span className="block text-sm text-suave">
                {b.servicios.length} {b.servicios.length === 1 ? 'servicio' : 'servicios'}
              </span>
              <EstadoBarbero barbero={b} />
            </Renglon>
          ))}
        </ul>
      )}
    </section>
  );
}
