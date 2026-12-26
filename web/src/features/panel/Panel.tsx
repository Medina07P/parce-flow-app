import { CircleCheck, CircleX, Clock, TriangleAlert } from 'lucide-react';
import { useParams } from 'react-router';
import type { Estado, PanelBarberia, Yo } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Iniciales } from '../../componentes/Iniciales';

const ESTADOS = {
  al_dia: { texto: 'Al día', Icono: CircleCheck, color: 'text-bien' },
  en_gracia: { texto: 'En gracia', Icono: Clock, color: 'text-alerta' },
  vencida: { texto: 'Vencida', Icono: TriangleAlert, color: 'text-peligro' },
  suspendida: { texto: 'Suspendida', Icono: CircleX, color: 'text-peligro' },
};

function Insignia({ estado }: { estado: Estado }) {
  const { texto, Icono, color } = ESTADOS[estado];
  return (
    <span
      className={`inline-flex items-center gap-1 rounded-full border-2 border-current px-3 py-1 text-sm font-bold ${color}`}
    >
      <Icono aria-hidden size={16} />
      {texto}
    </span>
  );
}

export function Panel() {
  const { slug } = useParams();
  const [yo, reintentar] = useRecurso<Yo>('/yo');
  if (yo.estado === 'cargando') return <Cargando />;
  if (yo.estado === 'error') return <AvisoError codigo={yo.codigo} reintentar={reintentar} />;
  const barberia = yo.datos.barberias.find((b) => b.slug === slug);
  if (!barberia) return <AvisoError codigo="no_encontrada" reintentar={reintentar} />;
  return <Detalle key={barberia.id} id={barberia.id} />;
}

function Detalle({ id }: { id: string }) {
  const [panel, reintentar] = useRecurso<PanelBarberia>(`/barberias/${id}`);
  if (panel.estado === 'cargando') return <Cargando />;
  if (panel.estado === 'error') {
    return <AvisoError codigo={panel.codigo} reintentar={reintentar} />;
  }
  const { nombre, rol, estado } = panel.datos;
  return (
    <section className="space-y-4">
      <div className="flex items-center gap-4 rounded-2xl border-2 border-texto bg-superficie p-4">
        <Iniciales nombre={nombre} />
        <div>
          <h1 className="text-2xl">{nombre}</h1>
          <p className="text-suave">{rol === 'dueno' ? 'Dueño' : 'Barbero'}</p>
        </div>
      </div>
      <Insignia estado={estado} />
      <h2 className="text-xl">La agenda llega pronto.</h2>
      <ul aria-hidden="true" className="border-t-2 border-borde">
        {['9:00', '9:30', '10:00', '10:30'].map((hora) => (
          <li key={hora} className="flex min-h-13 items-center gap-3 border-b-2 border-borde">
            <span className="w-14 font-bold tabular-nums">{hora}</span>
            <span className="h-7 flex-1 rounded-lg border-2 border-dashed border-borde" />
          </li>
        ))}
      </ul>
    </section>
  );
}
