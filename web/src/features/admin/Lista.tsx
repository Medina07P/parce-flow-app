import { ChevronRight, Plus } from 'lucide-react';
import { useState } from 'react';
import { Link } from 'react-router';
import type { BarberiaFila } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Iniciales } from '../../componentes/Iniciales';
import { Insignia } from '../../componentes/Insignia';
import { AvisosDelEquipo } from '../panel/AvisosDelEquipo';
import { corta } from './formato';
import { PASOS } from './pasos';

const FILTROS = [
  ['todas', 'Todas'],
  ['prueba', 'En prueba'],
  ['premium', 'Pidió premium'],
] as const;

const PASA = {
  todas: () => true,
  prueba: (b: BarberiaFila) => b.en_prueba,
  premium: (b: BarberiaFila) => b.pidio_premium,
};

export function Lista() {
  const [lista, reintentar] = useRecurso<BarberiaFila[]>('/admin/barberias');
  const [filtro, setFiltro] = useState<keyof typeof PASA>('todas');
  if (lista.estado === 'cargando') return <Cargando />;
  if (lista.estado === 'error') {
    return <AvisoError codigo={lista.codigo} reintentar={reintentar} />;
  }
  const visibles = lista.datos.filter(PASA[filtro]);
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
      <Link to="/admin/errores" className="boton w-full">
        Errores
      </Link>
      <AvisosDelEquipo barberia="admin" llamado="Avisarme de registros y solicitudes" />
      {lista.datos.length > 0 && (
        <>
          <div role="group" aria-label="Filtrar" className="grid grid-cols-3 gap-2">
            {FILTROS.map(([clave, texto]) => (
              <button
                key={clave}
                type="button"
                aria-pressed={filtro === clave}
                className="boton px-1 text-sm whitespace-normal aria-pressed:border-texto aria-pressed:bg-texto aria-pressed:text-fondo"
                onClick={() => setFiltro(clave)}
              >
                {texto}
              </button>
            ))}
          </div>
          {visibles.length === 0 && <p className="text-suave">Ninguna por ahora.</p>}
          <ul className="space-y-2">
            {visibles.map((b) => (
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
                    {b.paso && <span className="block text-sm font-bold">{PASOS[b.paso]}</span>}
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
