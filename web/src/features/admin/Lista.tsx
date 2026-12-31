import { ChevronRight, Plus } from 'lucide-react';
import { Link } from 'react-router';
import type { BarberiaFila } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Iniciales } from '../../componentes/Iniciales';
import { Insignia } from '../../componentes/Insignia';
import { corta } from './formato';

export function Lista() {
  const [lista, reintentar] = useRecurso<BarberiaFila[]>('/admin/barberias');
  if (lista.estado === 'cargando') return <Cargando />;
  if (lista.estado === 'error') {
    return <AvisoError codigo={lista.codigo} reintentar={reintentar} />;
  }
  return (
    <section className="space-y-4">
      <h1 className="text-3xl">Barberías</h1>
      {lista.datos.length === 0 && (
        <p>Aún no hay barberías. Crea la primera y comparte con su dueño el enlace de invitación.</p>
      )}
      <Link to="/admin/barberias/nueva" className="boton-principal w-full">
        <Plus aria-hidden size={20} />
        Nueva barbería
      </Link>
      {lista.datos.length > 0 && (
        <>
          <ul className="space-y-2">
            {lista.datos.map((b) => (
              <li key={b.id} className="tarjeta">
                <Link
                  to={`/admin/barberias/${b.id}`}
                  className="flex min-h-20 items-center gap-3 rounded-[inherit] px-4 py-3"
                >
                  <Iniciales nombre={b.nombre} />
                  <span className="min-w-0 flex-1">
                    <b className="font-titulo block text-lg">{b.nombre}</b>
                    <Insignia estado={b.estado} />{' '}
                    {b.estado !== 'suspendida' && (
                      <span className="text-suave">{corta(b.paga_hasta)}</span>
                    )}
                  </span>
                  <ChevronRight aria-hidden className="shrink-0" />
                </Link>
              </li>
            ))}
          </ul>
          <p className="text-suave">Primero las vencidas. La fecha es hasta cuándo está paga.</p>
        </>
      )}
    </section>
  );
}
